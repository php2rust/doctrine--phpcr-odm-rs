//! Makes documents and proxies of nodes.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::slice;
use std::sync::Arc;

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, object};
use php2rs_phpcr_phpcr::{
    ExceptionClass, ItemNotFoundException, NodeInterface, RepositoryException, node_value,
};

use super::{Hints, UnitOfWork, fetch_depth_of, field, filter_of, mapping_of, oid, reference_type};
use crate::children_collection::ChildrenCollection;
use crate::class_utils::get_class;
use crate::document_manager_interface::Documents;
use crate::event;
use crate::exception::{ClassMismatchException, InvalidArgumentException};
use crate::immutable_referrers_collection::ImmutableReferrersCollection;
use crate::mapping::class_metadata::{MANY_TO_MANY, MANY_TO_ONE};
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::phpcr_exception::PHPCRException;
use crate::reference_many_collection::ReferenceManyCollection;
use crate::referrers_collection::ReferrersCollection;

impl UnitOfWork {
    /// `getOrCreateDocument()`: the document of a node, `None` when the
    /// node is one of another class than `class_name`.
    pub fn get_or_create_document(
        &self,
        class_name: Option<&str>,
        node: &Arc<dyn NodeInterface>,
        hints: &Hints,
    ) -> Result<Option<Object>, Thrown> {
        let documents = self.get_or_create_documents(class_name, slice::from_ref(node), hints)?;
        Ok(documents.into_values().next())
    }

    /// `getOrCreateDocuments()`: the documents of the nodes by path,
    /// without those of another class than `class_name`.
    pub fn get_or_create_documents(
        &self,
        class_name: Option<&str>,
        nodes: &[Arc<dyn NodeInterface>],
        hints: &Hints,
    ) -> Result<Documents, Thrown> {
        let dm = self.dm()?;
        let mut documents = Documents::new();
        // `None` for a new document, which is registered after its proxies.
        let mut override_local_values: IndexMap<String, Option<i64>> = IndexMap::new();
        let mut nodes_by_class: IndexMap<String, (String, Vec<Arc<dyn NodeInterface>>)> =
            IndexMap::new();
        let mut all_locales: Vec<String> = Vec::new();

        let mut existing_documents = 0;
        for node in nodes {
            let actual_class_name = match self
                .document_class_mapper
                .get_class_name(&dm, node, class_name)
            {
                Ok(name) => name,
                // A node of another class is left out.
                Err(error) if ClassMismatchException::is_class_of(&error) => continue,
                Err(error) => return Err(error),
            };
            let id = node.get_path()?;
            let class = self.metadata(&actual_class_name)?;
            let document = if let Some(document) = self.get_document_by_id(&id) {
                if hints.refresh {
                    override_local_values.insert(id.clone(), Some(oid(&document)));
                } else {
                    existing_documents += 1;
                    documents.insert(id.clone(), Arc::clone(&document));
                }
                match self.validate_class_name(&document, class_name) {
                    Ok(()) => {}
                    Err(error) if ClassMismatchException::is_class_of(&error) => continue,
                    Err(error) => return Err(error),
                }
                document
            } else {
                override_local_values.insert(id.clone(), None);
                class.new_instance()?
            };
            documents.insert(id, Arc::clone(&document));

            if self.is_document_translatable(&class) {
                let translator = class.translator.clone().unwrap_or_default();
                dm.get_translation_strategy(&translator)?;
                let locales = dm.get_locale_chooser_strategy()?.get_fallback_locales(
                    Some(&document),
                    &class,
                    hints.locale.as_deref(),
                )?;
                for locale in locales {
                    if !all_locales.contains(&locale) {
                        all_locales.push(locale);
                    }
                }
                nodes_by_class
                    .entry(class.name.clone())
                    .or_insert_with(|| (translator, Vec::new()))
                    .1
                    .push(Arc::clone(node));
            }
        }

        for (translator, nodes) in nodes_by_class.values() {
            let strategy = dm.get_translation_strategy(translator)?;
            if let Some(warmer) = strategy.as_nodes_warmer() {
                drop(warmer.get_translations_for_nodes(nodes, &all_locales, &*self.session)?);
            }
        }

        if documents.len() == existing_documents {
            return Ok(documents);
        }

        for node in nodes {
            let id = node.get_path()?;
            let Some(document) = self
                .get_document_by_id(&id)
                .or_else(|| documents.get(&id).cloned())
            else {
                continue;
            };
            documents.insert(id.clone(), Arc::clone(&document));
            let class = self.metadata_of(&document)?;
            let document_state = self.document_state_of(node, &document, &class, hints)?;

            // Without an entry there is nothing to set.
            let Some(known) = override_local_values.get(&id).copied() else {
                continue;
            };
            let object_id = oid(&document);
            if known.is_none() {
                self.register_document(&document, &id)?;
                override_local_values.insert(id, Some(object_id));
            }
            for (field_name, property) in &class.refl_fields {
                let value = field(&document_state, field_name);
                property.set_value(&*document, value.clone())?;
                self.set_original(object_id, field_name, value);
            }

            let locale = hints.locale.as_deref();
            self.do_load_translation(
                &document,
                &class,
                locale,
                hints.fallback.unwrap_or_else(|| locale.is_some()),
                hints.refresh,
            )?;
            self.fire(&class, event::POST_LOAD, &document)?;
        }
        Ok(documents)
    }

    /// `$this->originalData[$oid][$fieldName] = $value`.
    pub(super) fn set_original(&self, id: i64, field_name: &str, value: Value) {
        self.with(|state| {
            state
                .original_data
                .entry(id)
                .or_default()
                .insert(field_name, value);
        });
    }

    /// The values of the mapped fields for a node.
    fn document_state_of(
        &self,
        node: &Arc<dyn NodeInterface>,
        document: &Object,
        class: &ClassMetadataInfo,
        hints: &Hints,
    ) -> Result<PhpArray, Thrown> {
        let dm = self.dm()?;
        let locale = hints.locale.as_deref();
        let prefetch = hints.prefetch.unwrap_or(true);

        // References as UUIDs, not as nodes.
        let properties = node.get_properties_values(None, false)?;
        let mut state = field_state(class, &properties, self)?;
        if let Some(field_name) = &class.node {
            state.insert(field_name.as_str(), node_value(Arc::clone(node)));
        }
        if let Some(field_name) = &class.nodename {
            state.insert(field_name.as_str(), Value::from(node.get_name()?));
        }
        if let Some(field_name) = &class.identifier {
            state.insert(field_name.as_str(), Value::from(node.get_path()?));
        }

        if prefetch {
            self.get_prefetch_helper()
                .prefetch_references(class, node)?;
        }
        for field_name in &class.reference_mappings {
            let mapping = mapping_of(class, field_name)?;
            let value = if mapping.is_association(MANY_TO_ONE) {
                if !node.has_property(&mapping.property())? {
                    continue;
                }
                self.referenced_document(node, mapping, hints)?
            } else if mapping.is_association(MANY_TO_MANY) {
                self.referenced_documents(node, document, mapping, locale)?
            } else {
                continue;
            };
            state.insert(field_name.as_str(), value);
        }

        if prefetch {
            let prefetch_locale = self.prefetch_locale(class, locale)?;
            self.get_prefetch_helper().prefetch_hierarchy(
                class,
                node,
                prefetch_locale.as_deref(),
            )?;
        }
        if let Some(field_name) = &class.parent_mapping
            && node.get_depth()? > 0
        {
            // The root has no parent.
            let parent = self.get_or_create_proxy_from_node(&node.get_parent()?, locale)?;
            state.insert(field_name.as_str(), Value::Object(parent));
        }
        if let Some(field_name) = &class.depth_mapping {
            state.insert(field_name.as_str(), Value::Int(node.get_depth()?));
        }

        for field_name in &class.child_mappings {
            let name = mapping_of(class, field_name)?.string("nodeName");
            let child = if node.has_node(&name)? {
                Value::Object(self.get_or_create_proxy_from_node(&node.get_node(&name)?, locale)?)
            } else {
                Value::Null
            };
            state.insert(field_name.as_str(), child);
        }
        for field_name in &class.children_mappings {
            let mapping = mapping_of(class, field_name)?;
            let children = ChildrenCollection::new(
                &dm,
                document,
                filter_of(&mapping.get("filter")),
                fetch_depth_of(mapping),
                locale,
            );
            state.insert(field_name.as_str(), Value::Object(children));
        }
        for field_name in &class.referrers_mappings {
            let mapping = mapping_of(class, field_name)?;
            // Only here the metadata of the other class is available.
            let referring_document = mapping.string("referringDocument");
            let referring = self.metadata(&referring_document)?;
            let referring_field = mapping_of(&referring, &mapping.string("referencedBy"))?;
            let referrers = ReferrersCollection::new(
                &dm,
                document,
                referring_field.text("strategy").as_deref(),
                referring_field.text("property").as_deref(),
                locale,
                Some(&referring_document),
            );
            state.insert(field_name.as_str(), Value::Object(referrers));
        }
        for field_name in &class.mixed_referrers_mappings {
            let mapping = mapping_of(class, field_name)?;
            let referrers = ImmutableReferrersCollection::new(
                &dm,
                document,
                mapping.text("referenceType").as_deref(),
                locale,
            );
            state.insert(field_name.as_str(), Value::Object(referrers));
        }
        Ok(state)
    }

    /// The value of a reference-one field.
    fn referenced_document(
        &self,
        node: &Arc<dyn NodeInterface>,
        mapping: &Mapping,
        hints: &Hints,
    ) -> Result<Value, Thrown> {
        let load = || -> Result<Value, Thrown> {
            let referenced = node
                .get_property(&mapping.property())?
                .get_node()?
                .into_vec()
                .into_iter()
                .next()
                .ok_or_else(|| ItemNotFoundException::thrown("The property has no node"))?;
            let proxy = self.get_or_create_proxy_from_node(&referenced, hints.locale.as_deref())?;
            if let Some(target) = mapping.text("targetDocument")
                && !proxy.instance_of(&target)
            {
                return Err(PHPCRException::thrown(format!(
                    "Unexpected class for referenced document at '{}'. Expected '{target}' but got '{}'.",
                    referenced.get_path()?,
                    get_class(&proxy)
                )));
            }
            Ok(Value::Object(proxy))
        };
        match load() {
            // A weak reference or an old version can have lost references.
            Err(error)
                if ItemNotFoundException::is_class_of(&error)
                    || (hints.ignore_hard_reference_not_found
                        && RepositoryException::is_class_of(&error)) =>
            {
                Ok(Value::Null)
            }
            Err(error) if RepositoryException::is_class_of(&error) => Err(
                PHPCRException::thrown_from(error.message.clone(), 0, Some(error)),
            ),
            result => result,
        }
    }

    /// The value of a reference-many field.
    fn referenced_documents(
        &self,
        node: &Arc<dyn NodeInterface>,
        document: &Object,
        mapping: &Mapping,
        locale: Option<&str>,
    ) -> Result<Value, Thrown> {
        let property = mapping.property();
        let referenced = if node.has_property(&property)? {
            node.get_property(&property)?
                .get_string()?
                .into_vec()
                .iter()
                .map(|reference| reference.to_string_lossy().into_owned())
                .collect()
        } else {
            Vec::new()
        };
        Ok(Value::Object(ReferenceManyCollection::new(
            &self.dm()?,
            document,
            &property,
            referenced,
            mapping.text("targetDocument").as_deref(),
            locale,
            reference_type(mapping),
        )))
    }

    fn prefetch_locale(
        &self,
        class: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<Option<String>, Thrown> {
        if class.translator.as_deref().is_none_or(str::is_empty) {
            return Ok(None);
        }
        if let Some(locale) = locale.filter(|locale| !locale.is_empty()) {
            return Ok(Some(locale.to_owned()));
        }
        match self.dm()?.get_locale_chooser_strategy() {
            Ok(chooser) => Ok(Some(chooser.get_locale())),
            Err(error) if InvalidArgumentException::is_class_of(&error) => {
                Err(InvalidArgumentException::thrown(format!(
                    "{} but document {} is mapped with translations.",
                    error.message.to_string_lossy(),
                    class.name
                )))
            }
            Err(error) => Err(error),
        }
    }

    /// `getOrCreateProxyFromNode()`: the managed document of the node, or a
    /// proxy for it.
    pub fn get_or_create_proxy_from_node(
        &self,
        node: &Arc<dyn NodeInterface>,
        locale: Option<&str>,
    ) -> Result<Object, Thrown> {
        let target_id = node.get_path()?;
        let class_name = self
            .document_class_mapper
            .get_class_name(&self.dm()?, node, None)?;
        self.get_or_create_proxy(&target_id, &class_name, locale)
    }

    /// `getOrCreateProxy()`: the managed document with the path, or a proxy
    /// of the class for it.
    pub fn get_or_create_proxy(
        &self,
        target_id: &str,
        class_name: &str,
        locale: Option<&str>,
    ) -> Result<Object, Thrown> {
        let locale = locale.filter(|locale| !locale.is_empty() && *locale != "0");
        if let Some(document) = self.get_document_by_id(target_id) {
            let metadata = self.metadata(class_name)?;
            if locale.is_some()
                && locale
                    != self
                        .get_current_locale(&document, Some(&metadata))?
                        .as_deref()
            {
                self.do_load_translation(&document, &metadata, locale, true, false)?;
            }
            return Ok(document);
        }
        let metadata = self.metadata(class_name)?;
        let mut identifier = PhpArray::new();
        identifier.insert(
            metadata.identifier.as_deref().unwrap_or_default(),
            Value::from(target_id),
        );
        let proxy = self
            .dm()?
            .get_proxy_factory()
            .get_proxy(class_name, &identifier)?;
        self.register_document(&proxy, target_id)?;
        if locale.is_some() {
            self.set_locale(&proxy, &metadata, locale)?;
        }
        Ok(proxy)
    }

    /// `refreshDocumentForProxy()`: loads the document of a proxy.
    pub fn refresh_document_for_proxy(
        &self,
        class_name: &str,
        document: &Object,
    ) -> Result<(), Thrown> {
        let id = self
            .determine_document_id(document, None)?
            .unwrap_or_default();
        let node = self.session.get_node(&id, -1)?;
        let locale = self.with(|state| {
            state
                .document_locales
                .get(&oid(document))
                .and_then(|locales| locales.current.clone())
        });
        let hints = Hints {
            refresh: true,
            fallback: Some(true),
            locale,
            ..Hints::default()
        };
        self.get_or_create_document(Some(class_name), &node, &hints)
            .map(drop)
    }
}

/// The values of the fields that are properties.
fn field_state(
    class: &ClassMetadataInfo,
    properties: &PhpArray,
    uow: &UnitOfWork,
) -> Result<PhpArray, Thrown> {
    let mut state = PhpArray::new();
    for field_name in &class.field_mappings {
        let mapping = mapping_of(class, field_name)?;
        let is_multivalue = mapping.get("multivalue").identical(&Value::Bool(true));
        let property = mapping.text("property");
        let value = property
            .as_deref()
            .and_then(|property| properties.get(&Key::from(property)));
        match value {
            Some(_) if is_multivalue && mapping.text("assoc").is_some() => {
                state.insert(
                    field_name.as_str(),
                    Value::Array(uow.create_assoc(properties, mapping)),
                );
            }
            Some(value) if is_multivalue => {
                state.insert(field_name.as_str(), Value::Array(object::to_array(value)));
            }
            Some(value) => {
                state.insert(field_name.as_str(), value.clone());
            }
            // Upstream uses the name of the property here.
            None if is_multivalue => {
                state.insert(
                    property.unwrap_or_default().as_str(),
                    Value::Array(PhpArray::new()),
                );
            }
            None => {}
        }
    }
    Ok(state)
}
