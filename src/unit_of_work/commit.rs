//! Writes the changes to the PHPCR session.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::mem;
use std::sync::Arc;

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, object};
use php2rs_doctrine_persistence::event::ManagerEventArgs;
use php2rs_phpcr_phpcr::node_type::NoSuchNodeTypeException;
use php2rs_phpcr_phpcr::repository_interface::{
    OPTION_SIMPLE_VERSIONING_SUPPORTED, OPTION_VERSIONING_SUPPORTED,
};
use php2rs_phpcr_phpcr::transaction::UserTransactionInterface;
use php2rs_phpcr_phpcr::{
    ExceptionClass, NodeInterface, PathNotFoundException, PropertyType,
    UnsupportedRepositoryOperationException,
};
use php2rs_phpcr_phpcr_utils::PathHelper;

use super::{
    Hints, ScheduledReorder, UnitOfWork, elements, field, is_uninitialized, mapping_of, object_of,
    oid, persistent, reference_type, text_of,
};
use crate::change_set::{ChangeSet, change, change_part};
use crate::class_utils::get_class;
use crate::collection_object::{CollectionRef, collection};
use crate::event::{self, MoveEventArgs, PreUpdateEventArgs};
use crate::mapping::class_metadata::{MANY_TO_MANY, MANY_TO_ONE};
use crate::mapping::{ClassMetadataInfo, Mapping, MappingException};
use crate::object::{as_proxy, key_text};
use crate::phpcr_exception::PHPCRException;
use crate::phpcr_exception_interface::is_exception;
use crate::reference_many_collection::ReferenceManyCollection;

/// Whether an update calls the listeners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Events {
    Dispatch,
    Skip,
}

type Node = Arc<dyn NodeInterface>;

/// A document whose changes are written.
struct Update<'a> {
    document: &'a Object,
    class: &'a ClassMetadataInfo,
    node: &'a Node,
}

fn contains(names: &[String], name: &str) -> bool {
    names.iter().any(|known| known == name)
}

fn strategy_type(mapping: &Mapping) -> i64 {
    match mapping.text("strategy").as_deref() {
        Some("hard") => PropertyType::REFERENCE,
        Some("path") => PropertyType::PATH,
        _ => PropertyType::WEAKREFERENCE,
    }
}

impl UnitOfWork {
    /// `commit()`: writes the changes of all documents, or only of
    /// `documents`.
    ///
    /// An error closes the document manager.
    pub fn commit(&self, documents: Option<&[Object]>) -> Result<(), Thrown> {
        self.manager_event(event::PRE_FLUSH)?;
        match documents {
            None => self.compute_change_sets()?,
            Some(documents) => {
                for document in documents {
                    self.compute_single_document_change_set(document)?;
                }
            }
        }
        self.manager_event(event::ON_FLUSH)?;

        let is_unchanged = self.with(|state| {
            state.scheduled_inserts.is_empty()
                && state.scheduled_updates.is_empty()
                && state.scheduled_removals.is_empty()
                && state.scheduled_reorders.is_empty()
                && state.document_translations.is_empty()
                && state.scheduled_moves.is_empty()
        });
        if is_unchanged {
            self.manager_event(event::POST_FLUSH)?;
            self.with(|state| state.changeset_computed.clear());
            return Ok(());
        }

        let transaction = self.begin()?;
        if let Err(error) = self.execute(transaction.as_ref()) {
            if is_exception(&error) {
                let close = || {
                    self.dm()?.close()?;
                    transaction.as_ref().map_or(Ok(()), |utx| utx.rollback())
                };
                match close() {
                    // Upstream drops an exception here.
                    Err(inner) if !is_exception(&inner) => return Err(inner),
                    _ => {}
                }
            }
            return Err(error);
        }

        let collections: Vec<_> =
            self.with(|state| state.visited_collections.values().cloned().collect());
        for collection in collections {
            collection.take_snapshot()?;
        }
        self.manager_event(event::POST_FLUSH)?;

        let _old = self.with(|state| {
            match documents {
                None => {
                    for locales in state.document_locales.values_mut() {
                        locales.original.clone_from(&locales.current);
                    }
                }
                Some(documents) => {
                    for document in documents {
                        if let Some(locales) = state.document_locales.get_mut(&oid(document)) {
                            locales.original.clone_from(&locales.current);
                        }
                    }
                }
            }
            state.changeset_computed.clear();
            (
                mem::take(&mut state.scheduled_updates),
                mem::take(&mut state.scheduled_removals),
                mem::take(&mut state.scheduled_moves),
                mem::take(&mut state.scheduled_reorders),
                mem::take(&mut state.scheduled_inserts),
                mem::take(&mut state.visited_collections),
                mem::take(&mut state.document_changesets),
            )
        });
        self.manager_event(event::END_FLUSH)
    }

    fn manager_event(&self, event_name: &str) -> Result<(), Thrown> {
        self.invoke_global_event(event_name, &ManagerEventArgs::new(self.dm()?))
    }

    /// Starts a transaction, unless there is one or the repository has
    /// none.
    fn begin(&self) -> Result<Option<Arc<dyn UserTransactionInterface>>, Thrown> {
        let begin = || {
            let utx = self.session.get_workspace()?.get_transaction_manager()?;
            if utx.in_transaction()? {
                return Ok(None);
            }
            utx.begin()?;
            Ok(Some(utx))
        };
        match begin() {
            Err(error) if UnsupportedRepositoryOperationException::is_class_of(&error) => Ok(None),
            result => result,
        }
    }

    fn execute(&self, utx: Option<&Arc<dyn UserTransactionInterface>>) -> Result<(), Thrown> {
        self.execute_inserts(&self.with(|state| state.scheduled_inserts.clone()))?;
        self.execute_updates(
            &self.with(|state| state.scheduled_updates.clone()),
            Events::Dispatch,
        )?;
        self.execute_removals(&self.with(|state| state.scheduled_removals.clone()))?;
        self.execute_reorders(&self.with(|state| state.scheduled_reorders.clone()))?;
        self.execute_moves(&self.with(|state| state.scheduled_moves.clone()))?;
        self.session.save()?;
        utx.map_or(Ok(()), |utx| utx.commit())
    }

    fn execute_inserts(&self, documents: &IndexMap<i64, Object>) -> Result<(), Thrown> {
        // Parents first; the order of the children stays.
        let mut ids = Vec::new();
        for (id, document) in documents {
            if self.contains_oid(*id) {
                ids.push((self.get_document_id(document)?, document));
            }
        }
        ids.sort_by_key(|(id, _)| id.matches('/').count());

        let mut association_changesets = Vec::new();
        for (id, document) in ids {
            let changes = self.insert(&id, document)?;
            if !changes.is_empty() {
                association_changesets.push((document, changes));
            }
        }
        let mut updates = IndexMap::new();
        self.with(|state| {
            for (document, changes) in association_changesets {
                let id = oid(document);
                state
                    .document_changesets
                    .insert(id, ChangeSet::with_fields(changes));
                updates.insert(id, Arc::clone(document));
            }
        });
        self.execute_updates(&updates, Events::Skip)
    }

    /// Writes a new document. The result has the changes of its references
    /// and referrers, which are written after all inserts.
    fn insert(&self, id: &str, document: &Object) -> Result<PhpArray, Thrown> {
        let object_id = oid(document);
        let class = self.metadata_of(document)?;
        let fields = self.changed_fields(object_id);
        // PHPCR does not know which fields can be null.
        for field_name in &class.field_mappings {
            if field(&fields, field_name).is_null() {
                self.check_nullable(&class, field_name)?;
            }
        }

        let parent_node = self
            .session
            .get_node(&PathHelper::get_parent_path(id)?, -1)?;
        self.validate_child_class(&parent_node, &class)?;
        let nodename = PathHelper::get_node_name(id)?;
        let node = parent_node.add_node(&nodename, Some(&class.node_type))?;
        if let Some(field_name) = &class.node {
            self.set_original(
                object_id,
                field_name,
                php2rs_phpcr_phpcr::node_value(Arc::clone(&node)),
            );
        }
        if let Some(field_name) = &class.nodename {
            self.set_original(object_id, field_name, Value::from(nodename.as_str()));
        }

        node.add_mixin("phpcr:managed").map_err(|error| {
            if NoSuchNodeTypeException::is_class_of(&error) {
                PHPCRException::thrown(
                    "Register phpcr:managed node type first. See https://github.com/doctrine/phpcr-odm/wiki/Custom-node-type-phpcr:managed",
                )
            } else {
                error
            }
        })?;
        for mixin in &class.mixins {
            node.add_mixin(mixin)?;
        }

        class.set_identifier_value(document, id)?;
        if let Some(field_name) = &class.node {
            class.set_field_value(
                document,
                field_name,
                php2rs_phpcr_phpcr::node_value(Arc::clone(&node)),
            )?;
        }
        if let Some(field_name) = &class.nodename {
            class.set_field_value(document, field_name, node.get_name()?)?;
        }
        if let Some(field_name) = &class.parent_mapping
            && !class.get_field_value(document, field_name)?.is_truthy()
        {
            let locale = self.get_current_locale(document, Some(&class))?;
            let parent = self.get_or_create_proxy_from_node(&parent_node, locale.as_deref())?;
            class.set_field_value(document, field_name, Value::Object(parent))?;
        }
        if self.write_metadata {
            self.document_class_mapper
                .write_metadata(&self.dm()?, &node, &class.name)?;
        }
        self.set_mixins(&class, &node, document)?;

        let mut association_changes = PhpArray::new();
        for (field_name, value) in self.changed_fields(object_id).iter() {
            let field_name = key_text(field_name);
            // The translation strategy writes the translated fields.
            if contains(&class.translatable_fields, &field_name) {
                continue;
            }
            if contains(&class.field_mappings, &field_name) {
                if !value.is_null() {
                    self.insert_field(&node, mapping_of(&class, &field_name)?, value)?;
                }
            } else if contains(&class.reference_mappings, &field_name)
                || contains(&class.referrers_mappings, &field_name)
            {
                association_changes.insert(field_name, change(Value::Null, value.clone()));
            }
        }
        self.do_save_translation(document, &node, &class)?;
        self.fire(&class, event::POST_PERSIST, document)?;
        Ok(association_changes)
    }

    fn insert_field(&self, node: &Node, mapping: &Mapping, value: &Value) -> Result<(), Thrown> {
        let r#type = PropertyType::value_from_name(&mapping.string("type"))?;
        let mut value = value.clone();
        if mapping.is_truthy("multivalue") && value.is_truthy() {
            let mut values = object::to_array(&value);
            if mapping.text("assoc").is_some() {
                values = self.process_assoc(node, mapping, &values)?;
            }
            value = Value::Array(values);
        }
        node.set_property(&mapping.property(), &value, Some(r#type))
            .map(drop)
    }

    /// The error for a field that is `null` and must not be so.
    fn check_nullable(&self, class: &ClassMetadataInfo, field_name: &str) -> Result<(), Thrown> {
        if class.is_nullable(field_name)? || self.is_autocreated_property(class, field_name)? {
            return Ok(());
        }
        Err(PHPCRException::thrown(format!(
            "Field \"{field_name}\" of class \"{}\" is not nullable",
            class.name
        )))
    }

    fn is_autocreated_property(
        &self,
        metadata: &ClassMetadataInfo,
        field_name: &str,
    ) -> Result<bool, Thrown> {
        let property = metadata.get_field_mapping(field_name)?.property();
        // Jackrabbit does not say so for this one.
        if property == "jcr:uuid" {
            return Ok(true);
        }
        let manager = self.session.get_workspace()?.get_node_type_manager()?;
        let mut definitions = manager
            .get_node_type(metadata.get_node_type())?
            .get_property_definitions()?;
        for mixin in metadata.get_mixins() {
            definitions.extend(manager.get_node_type(mixin)?.get_property_definitions()?);
        }
        Ok(definitions.iter().any(|definition| {
            definition.is_auto_created() && definition.get_name().as_ref() == Some(&property)
        }))
    }

    fn execute_updates(
        &self,
        documents: &IndexMap<i64, Object>,
        events: Events,
    ) -> Result<(), Thrown> {
        for (id, document) in documents {
            if !self.contains_oid(*id) {
                continue;
            }
            let class = self.metadata_of(document)?;
            let node = self
                .session
                .get_node(&self.get_document_id(document)?, -1)?;
            if self.write_metadata {
                self.document_class_mapper
                    .write_metadata(&self.dm()?, &node, &class.name)?;
            }
            if events == Events::Dispatch {
                self.fire_pre_update(&class, document)?;
            }

            let update = Update {
                document,
                class: &class,
                node: &node,
            };
            for (field_name, data) in self.changed_fields(*id).iter() {
                self.update_field(&update, &key_text(field_name), &change_part(data, 1)?)?;
            }
            let reorderings = self
                .with(|state| state.document_changesets.get(id).cloned())
                .map_or_default(|changes| changes.reorderings());
            for (source, destination) in reorderings.iter().flatten() {
                node.order_before(source, destination.as_deref())?;
            }

            self.do_save_translation(document, &node, &class)?;
            if events == Events::Dispatch {
                self.fire(&class, event::POST_UPDATE, document)?;
            }
        }
        Ok(())
    }

    /// Calls the listeners, and finds their changes.
    fn fire_pre_update(&self, class: &ClassMetadataInfo, document: &Object) -> Result<(), Thrown> {
        let invoke = self
            .event_listeners_invoker
            .get_subscribed_systems(class, event::PRE_UPDATE);
        if invoke == event::INVOKE_NONE {
            return Ok(());
        }
        let id = oid(document);
        let changes = self.with(|state| state.document_changesets.entry(id).or_default().clone());
        let args = PreUpdateEventArgs::new(Arc::clone(document), self.dm()?, changes);
        self.event_listeners_invoker
            .invoke(class, event::PRE_UPDATE, document, &args, invoke)?;
        self.with(|state| state.changeset_computed.shift_remove(&id));
        self.compute_change_set(class, document)
    }

    fn update_field(
        &self,
        update: &Update<'_>,
        field_name: &str,
        value: &Value,
    ) -> Result<(), Thrown> {
        let Update { class, node, .. } = *update;
        let is_field = contains(&class.field_mappings, field_name);
        // After the listeners, which can give a value.
        if value.is_null() && is_field {
            self.check_nullable(class, field_name)?;
        }
        // The translation strategy writes the translated fields.
        if contains(&class.translatable_fields, field_name) {
            return Ok(());
        }
        let mapping = mapping_of(class, field_name)?;
        if is_field {
            return self.update_value(node, mapping, value);
        }
        let is_one = mapping.is_association(MANY_TO_ONE);
        if is_one || mapping.is_association(MANY_TO_MANY) {
            if !self.write_metadata {
                return Ok(());
            }
            let property = mapping.property();
            if value.is_null() {
                if node.has_property(&property)? {
                    node.get_property(&property)?.remove()?;
                    if mapping.text("assoc").is_some() {
                        self.remove_assoc(node, mapping)?;
                    }
                }
                return Ok(());
            }
            return if is_one {
                self.update_reference_one(
                    update,
                    field_name,
                    mapping,
                    object_of(value, "getDocumentId(): Argument #1 ($document)")?,
                )
            } else {
                self.update_reference_many(update, mapping, value)
            };
        }
        if mapping.is_type("referrers") {
            for referrer in elements(value)?.values().filter(|value| !value.is_null()) {
                self.update_referrer(
                    update,
                    mapping,
                    object_of(referrer, "getDocumentId(): Argument #1 ($document)")?,
                )?;
            }
        } else if mapping.is_type("child") && value.is_null() {
            let name = mapping.string("nodeName");
            if node.has_node(&name)? {
                let child = node.get_node(&name)?;
                if let Some(document) =
                    self.get_or_create_document(None, &child, &Hints::default())?
                {
                    self.purge_children(&document)?;
                }
                child.remove()?;
            }
        }
        Ok(())
    }

    fn update_value(&self, node: &Node, mapping: &Mapping, value: &Value) -> Result<(), Thrown> {
        let r#type = PropertyType::value_from_name(&mapping.string("type"))?;
        let value = if !mapping.is_truthy("multivalue") {
            value.clone()
        } else if !value.is_truthy() {
            Value::Null
        } else {
            let value = match CollectionRef::of(value) {
                Some(collection) => Value::Array(collection.to_array()?),
                None => value.clone(),
            };
            match value.as_array() {
                Some(values) if !values.is_empty() && mapping.text("assoc").is_some() => {
                    Value::Array(self.process_assoc(node, mapping, values)?)
                }
                _ => value,
            }
        };
        node.set_property(&mapping.property(), &value, Some(r#type))
            .map(drop)
    }

    fn node_of(&self, document: &Object) -> Result<Node, Thrown> {
        self.session.get_node(&self.get_document_id(document)?, -1)
    }

    /// The error for a reference to a document without a UUID.
    fn check_referenceable(
        &self,
        update: &Update<'_>,
        referenced: &Object,
        referenced_node: &Node,
    ) -> Result<(), Thrown> {
        if referenced_node.is_node_type("mix:referenceable")? {
            return Ok(());
        }
        Err(PHPCRException::thrown(format!(
            "Referenced document {} is not referenceable. Set referenceable to true in Document mapping: {}",
            get_class(referenced),
            self.describe(update.document)?
        )))
    }

    fn update_reference_one(
        &self,
        update: &Update<'_>,
        field_name: &str,
        mapping: &Mapping,
        referenced: &Object,
    ) -> Result<(), Thrown> {
        let referenced_node = self.node_of(referenced)?;
        let strategy = strategy_type(mapping);
        let (property, value) = if strategy == PropertyType::PATH {
            // Upstream uses the name of the field here.
            (field_name.to_owned(), referenced_node.get_path()?)
        } else {
            // Upstream gives this the document with the reference.
            let referenced_class = self.metadata_of(referenced)?;
            self.set_mixins(&referenced_class, &referenced_node, update.document)?;
            self.check_referenceable(update, referenced, &referenced_node)?;
            (mapping.property(), referenced_node.get_identifier()?)
        };
        update
            .node
            .set_property(&property, &Value::from(value), Some(strategy))
            .map(drop)
    }

    fn update_reference_many(
        &self,
        update: &Update<'_>,
        mapping: &Mapping,
        value: &Value,
    ) -> Result<(), Thrown> {
        let strategy = strategy_type(mapping);
        let mut ids = Vec::new();
        for referenced in elements(value)?.values().filter(|value| !value.is_null()) {
            let referenced = object_of(referenced, "getDocumentId(): Argument #1 ($document)")?;
            let referenced_node = self.node_of(referenced)?;
            if strategy == PropertyType::PATH {
                ids.push(Value::from(referenced_node.get_path()?));
                continue;
            }
            let referenced_class = self.metadata_of(referenced)?;
            self.set_mixins(&referenced_class, &referenced_node, referenced)?;
            self.check_referenceable(update, referenced, &referenced_node)?;
            ids.push(Value::from(referenced_node.get_identifier()?));
        }
        let ids = if ids.is_empty() {
            Value::Null
        } else {
            Value::Array(PhpArray::list(ids))
        };
        update
            .node
            .set_property(&mapping.property(), &ids, Some(strategy))
            .map(drop)
    }

    /// Makes a document in the referrers field refer to this document.
    fn update_referrer(
        &self,
        update: &Update<'_>,
        mapping: &Mapping,
        referrer: &Object,
    ) -> Result<(), Thrown> {
        let document = update.document;
        let referenced_by = mapping.string("referencedBy");
        let referring_document = mapping.string("referringDocument");
        if !referrer.instance_of(&referring_document) {
            return Err(PHPCRException::thrown(format!(
                "{} is not an instance of {referenced_by} for document {} field {}",
                self.describe(referrer)?,
                self.describe(document)?,
                mapping.field_name()
            )));
        }
        let referencing_node = self.node_of(referrer)?;
        let referencing_class = self.metadata(&referring_document)?;
        let referencing_field = referencing_class.get_association(&referenced_by)?;
        let field_name = referencing_field.field_name();
        let property = referencing_field.property();
        let uuid = update.node.get_identifier()?;
        let strategy = if referencing_field.text("strategy").as_deref() == Some("weak") {
            PropertyType::WEAKREFERENCE
        } else {
            PropertyType::REFERENCE
        };

        if referencing_field.is_association(MANY_TO_ONE) {
            let reference = referencing_class.get_field_value(referrer, &field_name)?;
            if let Some(reference) = reference.as_object()
                && !same_object(reference, document)
            {
                return Err(PHPCRException::thrown(format!(
                    "Conflicting settings for referrer and reference: Document {} field {field_name} points to {} but document {} has set first document as referrer on field {}",
                    self.describe(referrer)?,
                    self.describe(reference)?,
                    self.describe(document)?,
                    mapping.field_name()
                )));
            }
            referencing_class.set_field_value(
                referrer,
                &field_name,
                Value::Object(Arc::clone(document)),
            )?;
            self.unset_change(referrer, &field_name);
            referencing_node.set_property(&property, &Value::from(uuid), Some(strategy))?;
            return Ok(());
        }
        if !referencing_field.is_association(MANY_TO_MANY) {
            return Err(MappingException::thrown(format!(
                "Field \"{referenced_by}\" of document \"{}\" is not a reference field. Error in referrer mapping: {}",
                get_class(referrer),
                self.describe(document)?
            )));
        }

        let mut references = referencing_class.get_field_value(referrer, &field_name)?;
        let is_dirty = |references: &Value| {
            persistent(references).is_some_and(|collection| collection.is_dirty())
        };
        if is_dirty(&references) {
            return Err(PHPCRException::thrown(format!(
                "You may not modify the reference and referrer collections of interlinked documents as this is ambiguous. Reference {} on document {field_name} and referrers {} on document {} are both modified",
                self.describe(referrer)?,
                self.describe(document)?,
                mapping.field_name()
            )));
        }
        if references.is_truthy() {
            self.unset_change(referrer, &field_name);
        } else {
            references = Value::Object(ReferenceManyCollection::new(
                &self.dm()?,
                referrer,
                &property,
                vec![uuid.clone()],
                Some(&update.class.name),
                None,
                reference_type(mapping),
            ));
            referencing_class.set_field_value(referrer, &field_name, references.clone())?;
        }
        if referencing_node.has_property(&property)? {
            let references_property = referencing_node.get_property(&property)?;
            let is_known = references_property
                .get_string()?
                .into_vec()
                .iter()
                .any(|known| *known == *uuid.as_str());
            if !is_known {
                if !is_dirty(&references) {
                    collection(&references)?.add(Value::Object(Arc::clone(document)))?;
                }
                references_property.add_value(&Value::from(uuid))?;
            }
        } else {
            let uuids = Value::Array(PhpArray::list([Value::from(uuid)]));
            referencing_node.set_property(&property, &uuids, Some(strategy))?;
        }
        // This change is stored.
        persistent(&references)
            .ok_or_else(|| Thrown::new("Error", "Call to undefined method setDirty()", 0))?
            .set_dirty(false);
        Ok(())
    }

    /// Takes a field out of the changes of a document, so that they do not
    /// remove a reference.
    fn unset_change(&self, document: &Object, field_name: &str) {
        if let Some(changes) =
            self.with(|state| state.document_changesets.get(&oid(document)).cloned())
        {
            changes.unset_field(field_name);
        }
    }

    fn execute_moves(&self, documents: &IndexMap<i64, (Object, String)>) -> Result<(), Thrown> {
        for (id, (document, target_path)) in documents {
            if !self.contains_oid(*id) {
                continue;
            }
            let source_path = self.get_document_id(document)?;
            if source_path == *target_path {
                continue;
            }
            let class = self.metadata_of(document)?;
            self.fire_move(event::PRE_MOVE, &class, document, &source_path, target_path)?;

            let parent_node = self
                .session
                .get_node(&PathHelper::get_parent_path(target_path)?, -1)?;
            self.validate_child_class(&parent_node, &class)?;
            self.session.r#move(&source_path, target_path)?;

            let node = self.session.get_node(target_path, -1)?;
            if let Some(field_name) = &class.nodename {
                class.set_field_value(document, field_name, node.get_name()?)?;
            }
            if let Some(field_name) = &class.parent_mapping {
                let locale = self.get_current_locale(document, Some(&class))?;
                let parent =
                    self.get_or_create_proxy_from_node(&node.get_parent()?, locale.as_deref())?;
                class.set_field_value(document, field_name, Value::Object(parent))?;
            }
            if let Some(field_name) = &class.depth_mapping {
                class.set_field_value(document, field_name, node.get_depth()?)?;
            }
            self.move_descendants(&source_path, target_path)?;
            self.fire_move(
                event::POST_MOVE,
                &class,
                document,
                &source_path,
                target_path,
            )?;
        }
        Ok(())
    }

    /// Changes the paths of the managed documents below a moved one, and of
    /// itself.
    fn move_descendants(&self, source_path: &str, target_path: &str) -> Result<(), Thrown> {
        let ids: Vec<(i64, String)> = self.with(|state| {
            state
                .document_ids
                .iter()
                .map(|(id, path)| (*id, path.clone()))
                .collect()
        });
        for (id, path) in ids {
            let Some(rest) = path.strip_prefix(source_path) else {
                continue;
            };
            let new_path = format!("{target_path}{rest}");
            let child = self.with(|state| {
                state.document_ids.insert(id, new_path.clone());
                let child = state.identity_map.shift_remove(&path)?;
                state
                    .identity_map
                    .insert(new_path.clone(), Arc::clone(&child));
                Some(child)
            });
            let Some(child) = child else {
                continue;
            };
            let class = self.metadata_of(&child)?;
            if let Some(identifier) = &class.identifier {
                class.set_identifier_value(&child, &new_path)?;
                if !is_uninitialized(&child) {
                    self.set_original(id, identifier, Value::from(new_path));
                }
            }
        }
        Ok(())
    }

    fn fire_move(
        &self,
        event_name: &str,
        class: &ClassMetadataInfo,
        document: &Object,
        source_path: &str,
        target_path: &str,
    ) -> Result<(), Thrown> {
        let invoke = self
            .event_listeners_invoker
            .get_subscribed_systems(class, event_name);
        if invoke == event::INVOKE_NONE {
            return Ok(());
        }
        let args = MoveEventArgs::new(Arc::clone(document), self.dm()?, source_path, target_path);
        self.event_listeners_invoker
            .invoke(class, event_name, document, &args, invoke)
    }

    fn execute_reorders(
        &self,
        documents: &IndexMap<i64, Vec<ScheduledReorder>>,
    ) -> Result<(), Thrown> {
        for (id, reorders) in documents {
            if !self.contains_oid(*id) {
                continue;
            }
            for reorder in reorders {
                let parent = &reorder.document;
                let (source, target) = (&reorder.src_name, &reorder.target_name);
                let parent_node = self.node_of(parent)?;
                if !parent_node.has_node(source)? || !parent_node.has_node(target)? {
                    continue;
                }
                let destination = if reorder.before {
                    Some(target.clone())
                } else {
                    // PHPCR has no orderAfter(): the child after the target.
                    let names = parent_node
                        .get_nodes(None, None)?
                        .map(|node| node.map(|(name, _)| name))
                        .collect::<Result<Vec<_>, _>>()?;
                    names
                        .into_iter()
                        .skip_while(|name| name != target)
                        .find(|name| name != target)
                };
                parent_node.order_before(source, destination.as_deref())?;
                if as_proxy(parent).is_some_and(super::super::object::DocumentObject::is_loaded) {
                    let class = self.metadata_of(parent)?;
                    for field_name in &class.children_mappings {
                        let children = class.get_field_value(parent, field_name)?;
                        persistent(&children)
                            .ok_or_else(|| {
                                Thrown::new("Error", "Call to undefined method refresh()", 0)
                            })?
                            .refresh()?;
                    }
                }
            }
        }
        Ok(())
    }

    fn execute_removals(&self, documents: &IndexMap<i64, Object>) -> Result<(), Thrown> {
        for (object_id, document) in documents {
            let Some(id) = self.known_id(*object_id) else {
                continue;
            };
            let class = self.metadata_of(document)?;
            let remove = || {
                let node = self.session.get_node(&id, -1)?;
                self.do_remove_all_translations(document, &class)?;
                node.remove()
            };
            match remove() {
                Err(error) if !PathNotFoundException::is_class_of(&error) => return Err(error),
                _ => {}
            }
            self.unregister_document(document);
            self.purge_children(document)?;
            self.fire(&class, event::POST_REMOVE, document)?;
        }
        Ok(())
    }

    /// `setMixins()`: adds the mixins for versions and references to the
    /// node, and a UUID.
    fn set_mixins(
        &self,
        metadata: &ClassMetadataInfo,
        node: &Node,
        document: &Object,
    ) -> Result<(), Thrown> {
        let repository = self.session.get_repository()?;
        let supports = |option: &str| -> Result<bool, Thrown> {
            Ok(repository.get_descriptor(option)?.is_truthy())
        };
        match metadata.versionable.as_deref() {
            Some("full") if supports(OPTION_VERSIONING_SUPPORTED)? => {
                node.add_mixin("mix:versionable")?;
            }
            Some("full" | "simple") if supports(OPTION_SIMPLE_VERSIONING_SUPPORTED)? => {
                node.add_mixin("mix:simpleVersionable")?;
            }
            _ => {}
        }
        if metadata.referenceable && !node.is_node_type("mix:referenceable")? {
            node.add_mixin("mix:referenceable")?;
        }

        // A UUID now, so that documents can get it.
        if node.is_node_type("mix:referenceable")? && !node.has_property("jcr:uuid")? {
            let uuid_field = metadata.get_uuid_field_name();
            let assigned = match uuid_field {
                Some(field_name) => metadata.get_field_value(document, field_name)?,
                None => Value::Null,
            };
            let uuid = if assigned.is_truthy() {
                text_of(&assigned)?
            } else {
                self.generate_uuid()
            };
            node.set_property("jcr:uuid", &Value::from(uuid.as_str()), None)?;
            if let Some(field_name) = uuid_field
                && !assigned.is_truthy()
            {
                metadata.set_field_value(document, field_name, uuid)?;
            }
        }
        Ok(())
    }

    /// `processAssoc()`: stores the keys of an array in other properties.
    /// The result has the values that are not `null`.
    pub fn process_assoc(
        &self,
        node: &Node,
        mapping: &Mapping,
        assoc: &PhpArray,
    ) -> Result<PhpArray, Thrown> {
        if assoc.is_empty() {
            self.remove_assoc(node, mapping)?;
            return Ok(PhpArray::new());
        }
        let keys = PhpArray::list(assoc.keys().map(Key::to_value));
        let nulls = PhpArray::list(
            assoc
                .iter()
                .filter(|(_, value)| value.is_null())
                .map(|(key, _)| key.to_value()),
        );
        for (name, values) in [("assoc", keys), ("assocNulls", nulls)] {
            node.set_property(
                &mapping.string(name),
                &Value::Array(values),
                Some(PropertyType::STRING),
            )?;
        }
        Ok(PhpArray::list(
            assoc.values().filter(|value| !value.is_null()).cloned(),
        ))
    }

    /// `createAssoc()`: the array that [`process_assoc`](Self::process_assoc)
    /// stored.
    #[expect(clippy::unused_self, reason = "a method of upstream's class")]
    pub fn create_assoc(&self, properties: &PhpArray, mapping: &Mapping) -> PhpArray {
        let list = |name: Option<String>| {
            name.and_then(|name| properties.get(&Key::from(name.as_str())))
                .map(object::to_array)
        };
        let values = list(mapping.text("property")).unwrap_or_default();
        let Some(keys) = list(mapping.text("assoc")) else {
            return values;
        };
        let nulls = list(mapping.text("assocNulls")).unwrap_or_default();
        let mut values = values.values();
        let mut result = PhpArray::new();
        for key in keys.values() {
            let value = if nulls.values().any(|null| null.identical(key)) {
                Value::Null
            } else {
                // `current()` behind the end.
                values.next().cloned().unwrap_or(Value::Bool(false))
            };
            if let Some(key) = Key::from_value(key) {
                result.insert(key, value);
            }
        }
        result
    }

    /// `removeAssoc()`: removes the properties with the keys.
    #[expect(clippy::unused_self, reason = "a method of upstream's class")]
    pub fn remove_assoc(&self, node: &Node, mapping: &Mapping) -> Result<(), Thrown> {
        for name in ["assoc", "assocNulls"] {
            let property = mapping.string(name);
            if node.has_property(&property)? {
                node.get_property(&property)?.remove()?;
            }
        }
        Ok(())
    }
}
