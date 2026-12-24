//! Refreshes, merges and detaches documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::iter;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::ReflectionProperty;
use php2rs_phpcr_phpcr::ExceptionClass;

use super::{
    DocumentState, Hints, UnitOfWork, Visited, association_fields, elements, fetch_depth_of,
    filter_of, is_collection, is_uninitialized, loaded_elements, mapping_of, object_of, oid,
    persistent, reference_type,
};
use crate::children_collection::ChildrenCollection;
use crate::class_utils::get_class;
use crate::collection_object::collection;
use crate::exception::InvalidArgumentException;
use crate::immutable_referrers_collection::ImmutableReferrersCollection;
use crate::mapping::class_metadata::{
    CASCADE_DETACH, CASCADE_MERGE, CASCADE_REFRESH, GENERATOR_TYPE_ASSIGNED, MANY_TO_MANY,
    MANY_TO_ONE,
};
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::persistent_collection::PersistentCollection;
use crate::reference_many_collection::ReferenceManyCollection;
use crate::referrers_collection::ReferrersCollection;

/// The managed copy and the field that a merged document goes into.
type Target<'a> = Option<(&'a Object, &'a Mapping)>;

impl UnitOfWork {
    /// `refresh()`: loads the values of a managed document again, and of
    /// those that its mapping cascades to.
    pub fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        self.session.refresh(true)?;
        self.do_refresh(document, &mut Visited::new())
    }

    fn do_refresh(&self, document: &Object, visited: &mut Visited) -> Result<(), Thrown> {
        if !visited.insert(oid(document)) {
            return Ok(());
        }
        if self.get_document_state(document)? != DocumentState::Managed {
            return Err(InvalidArgumentException::thrown(format!(
                "Document has to be managed to be refreshed {}",
                self.describe(document)?
            )));
        }
        let node = self
            .session
            .get_node(&self.get_document_id(document)?, -1)?;
        let class = self.metadata_of(document)?;
        self.cascade(
            &class,
            document,
            association_fields(&class),
            CASCADE_REFRESH,
            loaded_elements,
            &mut |document| self.do_refresh(document, visited),
        )?;
        let hints = Hints {
            refresh: true,
            ..Hints::default()
        };
        self.get_or_create_document(Some(&get_class(document)), &node, &hints)
            .map(drop)
    }

    /// Calls `work` for the related documents of the fields with the
    /// cascade.
    #[expect(clippy::unused_self, reason = "the cascades of PHP are methods")]
    fn cascade<'a>(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
        fields: impl Iterator<Item = &'a String>,
        cascade: i64,
        elements_of: fn(&Value) -> Result<PhpArray, Thrown>,
        work: &mut dyn FnMut(&Object) -> Result<(), Thrown>,
    ) -> Result<(), Thrown> {
        let argument = match cascade {
            CASCADE_REFRESH => "doRefresh(): Argument #1 ($document)",
            CASCADE_DETACH => "doDetach(): Argument #1 ($document)",
            _ => "doMerge(): Argument #1 ($document)",
        };
        for field_name in fields {
            if !mapping_of(metadata, field_name)?.cascades(cascade) {
                continue;
            }
            let related = metadata.get_field_value(document, field_name)?;
            if is_collection(&related) {
                for document in elements_of(&related)?.values() {
                    work(object_of(document, argument)?)?;
                }
            } else if !related.is_null() {
                work(object_of(&related, argument)?)?;
            }
        }
        Ok(())
    }

    /// `merge()`: copies the values of a detached document into the managed
    /// one, which is the result.
    pub fn merge(&self, document: &Object) -> Result<Object, Thrown> {
        self.do_merge(document, &mut Visited::new(), None)
    }

    fn do_merge_single_document_property(
        &self,
        managed_copy: &Object,
        document: &Value,
        property: &ReflectionProperty,
        mapping: &Mapping,
    ) -> Result<(), Thrown> {
        if document.is_null() {
            return property.set_value(&**managed_copy, Value::Null);
        }
        if mapping.cascades(CASCADE_MERGE) {
            return Ok(());
        }
        let document = object_of(document, "getDocumentState(): Argument #1 ($document)")?;
        if self.get_document_state(document)? == DocumentState::Managed {
            return property.set_value(&**managed_copy, Value::Object(Arc::clone(document)));
        }
        let target_class = self.metadata_of(document)?;
        let id = self
            .determine_document_id(document, Some(&target_class))?
            .unwrap_or_default();
        let proxy = self.get_or_create_proxy(&id, &target_class.name, None)?;
        property.set_value(&**managed_copy, Value::Object(Arc::clone(&proxy)))?;
        self.register_document(&proxy, &id)
    }

    /// The managed document for a document that is not managed, and whether
    /// it is a new one.
    fn managed_copy(
        &self,
        document: &Object,
        class: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<(Object, bool), Thrown> {
        let Some(id) = self.determine_document_id(document, Some(class))? else {
            return Ok((class.new_instance()?, true));
        };
        if let Some(managed) = self.get_document_by_id(&id) {
            if self.get_document_state(&managed)? == DocumentState::Removed {
                return Err(InvalidArgumentException::thrown(format!(
                    "Removed document detected during merge at '{id}'. Cannot merge with a removed document."
                )));
            }
            if get_class(&managed) != get_class(document) {
                return Err(InvalidArgumentException::thrown(
                    "Can not merge documents of different classes.",
                ));
            }
            if self.get_current_locale(&managed, Some(class))?.as_deref() != locale {
                self.do_load_translation(document, class, locale, true, false)?;
            }
            return Ok((managed, false));
        }
        let dm = self.dm()?;
        let managed = match locale.filter(|locale| !locale.is_empty()) {
            Some(locale) => dm.find_translation(Some(&class.name), &id, locale, true)?,
            None => dm.find_document(Some(&class.name), &id)?,
        };
        if let Some(managed) = managed {
            return Ok((managed, false));
        }
        if class.id_generator != GENERATOR_TYPE_ASSIGNED {
            return Err(InvalidArgumentException::thrown(format!(
                "Document not found in merge operation: {id}"
            )));
        }
        let managed = class.new_instance()?;
        class.set_identifier_value(&managed, &id)?;
        Ok((managed, true))
    }

    fn do_merge(
        &self,
        document: &Object,
        visited: &mut Visited,
        previous: Target<'_>,
    ) -> Result<Object, Thrown> {
        if !visited.insert(oid(document)) {
            return Ok(Arc::clone(document));
        }
        let class = self.metadata_of(document)?;
        let locale = self.get_current_locale(document, Some(&class))?;

        let managed_copy = if self.get_document_state(document)? == DocumentState::Managed {
            Arc::clone(document)
        } else {
            let (managed_copy, is_new) = self.managed_copy(document, &class, locale.as_deref())?;
            for (field_name, property) in &class.refl_fields {
                let other = if property.is_initialized(&**document) {
                    property.get_value(&**document)?
                } else {
                    Value::Null
                };
                // What is not loaded has no changes.
                let is_lazy = persistent(&other)
                    .is_some_and(|collection| !collection.is_initialized())
                    || other.as_object().is_some_and(is_uninitialized);
                if !is_lazy {
                    let mapping = mapping_of(&class, field_name)?;
                    let source = Source {
                        document,
                        value: other,
                        locale: locale.as_deref(),
                    };
                    self.merge_field(&class, &managed_copy, property, mapping, &source)?;
                }
            }
            if is_new {
                self.persist_new(&class, &managed_copy, None, None)?;
            }
            visited.insert(oid(&managed_copy));
            managed_copy
        };

        if let Some((previous_copy, mapping)) = previous {
            let previous_class = self.metadata_of(previous_copy)?;
            let property = previous_class.get_reflection_property(&mapping.field_name())?;
            let value = Value::Object(Arc::clone(&managed_copy));
            if mapping.is_association(MANY_TO_ONE) {
                property.set_value(&**previous_copy, value)?;
            } else {
                collection(&property.get_value(&**previous_copy)?)?.add(value)?;
            }
        }

        for field_name in association_fields(&class) {
            let mapping = mapping_of(&class, field_name)?;
            self.cascade(
                &class,
                document,
                iter::once(field_name),
                CASCADE_MERGE,
                loaded_elements,
                &mut |related| {
                    self.do_merge(related, visited, Some((&managed_copy, mapping)))
                        .map(drop)
                },
            )?;
        }
        Ok(managed_copy)
    }

    fn merge_field(
        &self,
        class: &ClassMetadataInfo,
        managed_copy: &Object,
        property: &ReflectionProperty,
        mapping: &Mapping,
        source: &Source<'_>,
    ) -> Result<(), Thrown> {
        let other = &source.value;
        let is_one = mapping.is_association(MANY_TO_ONE) || mapping.is_type("parent");
        if is_one || mapping.is_type("child") {
            if is_one || !other.is_null() {
                self.do_merge_single_document_property(managed_copy, other, property, mapping)?;
            }
            return Ok(());
        }
        if mapping.is_association(MANY_TO_MANY)
            || ["children", "referrers", "mixedreferrers"]
                .iter()
                .any(|r#type| mapping.is_type(r#type))
        {
            let mut managed = property.get_value(&**managed_copy)?;
            if !managed.is_truthy() {
                managed = Value::Object(self.empty_collection(managed_copy, mapping, source)?);
                property.set_value(&**managed_copy, managed.clone())?;
                self.set_original(oid(managed_copy), property.get_name(), managed.clone());
            }
            return cascade_merge_collection(&managed, mapping);
        }
        if [
            "locale",
            "versionname",
            "versioncreated",
            "node",
            "nodename",
        ]
        .iter()
        .any(|r#type| mapping.is_type(r#type))
        {
            if !other.is_null() {
                property.set_value(&**managed_copy, other.clone())?;
            }
        } else if !class.is_identifier(property.get_name()) {
            property.set_value(&**managed_copy, other.clone())?;
        }
        Ok(())
    }

    /// The collection for a field of the managed copy that has none.
    fn empty_collection(
        &self,
        managed_copy: &Object,
        mapping: &Mapping,
        source: &Source<'_>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        let dm = self.dm()?;
        let locale = source.locale;
        if mapping.is_association(MANY_TO_MANY) {
            // Upstream gives this collection the merged document.
            return Ok(ReferenceManyCollection::new(
                &dm,
                source.document,
                &mapping.property(),
                Vec::new(),
                mapping.text("targetDocument").as_deref(),
                locale,
                reference_type(mapping),
            ));
        }
        if mapping.is_type("children") {
            return Ok(ChildrenCollection::new(
                &dm,
                managed_copy,
                filter_of(&mapping.get("filter")),
                fetch_depth_of(mapping),
                locale,
            ));
        }
        if mapping.is_type("mixedreferrers") {
            return Ok(ImmutableReferrersCollection::new(
                &dm,
                managed_copy,
                mapping.text("referenceType").as_deref(),
                locale,
            ));
        }
        let referring = self.metadata(&mapping.string("referringDocument"))?;
        let referring_field = mapping_of(&referring, &mapping.string("referencedBy"))?;
        Ok(ReferrersCollection::new(
            &dm,
            managed_copy,
            referring_field.text("strategy").as_deref(),
            referring_field.text("property").as_deref(),
            locale,
            None,
        ))
    }

    /// `detach()`: forgets a document, and those that its mapping cascades
    /// to.
    pub fn detach(&self, document: &Object) -> Result<(), Thrown> {
        self.do_detach(document, &mut Visited::new())
    }

    fn do_detach(&self, document: &Object, visited: &mut Visited) -> Result<(), Thrown> {
        if !visited.insert(oid(document)) {
            return Ok(());
        }
        let class = self.metadata_of(document)?;
        // Mixed referrers have no cascade.
        self.cascade(
            &class,
            document,
            class
                .children_mappings
                .iter()
                .chain(association_fields(&class)),
            CASCADE_DETACH,
            elements,
            &mut |document| self.do_detach(document, visited),
        )?;
        if self.get_document_state(document)? == DocumentState::Managed {
            self.unregister_document(document);
        }
        Ok(())
    }
}

/// The document that is merged, with the value of one field.
struct Source<'a> {
    document: &'a Object,
    value: Value,
    locale: Option<&'a str>,
}

/// `cascadeMergeCollection()`: empties the collection, which the cascade
/// fills then.
fn cascade_merge_collection(managed: &Value, mapping: &Mapping) -> Result<(), Thrown> {
    let Some(managed) = persistent(managed) else {
        return collection(managed).map(drop);
    };
    if !mapping.cascades(CASCADE_MERGE) {
        return Ok(());
    }
    managed.initialize()?;
    if !managed.is_empty()? {
        managed.unwrap().clear()?;
        managed.set_dirty(true);
    }
    Ok(())
}
