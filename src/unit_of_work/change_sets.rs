//! Finds what the user changed in the managed documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::{ExceptionClass, node_of};
use php2rs_phpcr_phpcr_utils::{NodeHelper, PathHelper};

use super::{
    DocumentState, UnitOfWork, fetch_depth_of, field, filter_of, is_collection, is_uninitialized,
    mapping_of, object_of, oid, persistent, text_of,
};
use crate::change_set::{change, change_part};
use crate::children_collection::ChildrenCollection;
use crate::exception::{CascadeException, InvalidArgumentException, RuntimeException};
use crate::id::IdException;
use crate::mapping::class_metadata::{CASCADE_PERSIST, CASCADE_REMOVE, MANY_TO_MANY, MANY_TO_ONE};
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::object::key_text;
use crate::persistent_collection::PersistentCollection;
use crate::phpcr_exception::PHPCRException;
use crate::reference_many_collection::ReferenceManyCollection;
use crate::referrers_collection::ReferrersCollection;

/// `$assocType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Association {
    Reference,
    Referrer,
}

impl Association {
    /// The argument that PHP names in the `TypeError` for a value that is
    /// not an object.
    const fn argument(self) -> &'static str {
        match self {
            Self::Reference => "computeReferenceChanges(): Argument #2 ($reference)",
            Self::Referrer => "computeReferrerChanges(): Argument #2 ($referrer)",
        }
    }
}

/// A document whose changes are computed.
struct Subject<'a> {
    document: &'a Object,
    metadata: &'a ClassMetadataInfo,
    oid: i64,
    is_new: bool,
}

fn path_to(parent: &str, name: &str) -> String {
    format!("{parent}/{name}")
}

impl UnitOfWork {
    /// `computeSingleDocumentChangeSet()`: the changes of one document, and
    /// those of all new documents.
    pub fn compute_single_document_change_set(&self, document: &Object) -> Result<(), Thrown> {
        let state = self.get_document_state(document)?;
        if !matches!(state, DocumentState::Managed | DocumentState::Removed) {
            return Err(InvalidArgumentException::thrown(format!(
                "Document has to be managed for single computation {}",
                self.describe(document)?
            )));
        }
        for inserted in self.get_scheduled_inserts() {
            let class = self.metadata_of(&inserted)?;
            self.compute_change_set(&class, &inserted)?;
        }
        if is_uninitialized(document) || self.is_scheduled_for_insert(document) {
            return Ok(());
        }
        let class = self.metadata_of(document)?;
        self.compute_change_set(&class, document)
    }

    /// `computeChangeSets()`: the changes of all managed documents.
    pub fn compute_change_sets(&self) -> Result<(), Thrown> {
        let documents: Vec<Object> =
            self.with(|state| state.identity_map.values().cloned().collect());
        for document in documents {
            if self.get_document_state(&document)? == DocumentState::Managed {
                let class = self.metadata_of(&document)?;
                self.compute_change_set(&class, &document)?;
            }
        }
        Ok(())
    }

    fn get_child_nodename(
        &self,
        parent_id: &str,
        nodename: &str,
        child: &Object,
        parent: &Object,
    ) -> Result<String, Thrown> {
        let child_class = self.metadata_of(child)?;
        if let Some(nodename_field) = &child_class.nodename {
            let name = child_class.get_field_value(child, nodename_field)?;
            if name.is_truthy() {
                let name = text_of(&name)?;
                if let Some(error) = ClassMetadataInfo::is_valid_nodename(&name) {
                    return Err(IdException::illegal_name(
                        child,
                        nodename_field,
                        nodename,
                        Some(error),
                    ));
                }
                return Ok(name);
            }
        }
        let mut child_id = if child_class.identifier.is_some() {
            child_class.get_identifier_value(child)?
        } else {
            String::new()
        };
        if child_id.is_empty() || child_id == "0" {
            child_id = self.get_id_generator(child_class.id_generator)?.generate(
                child,
                &child_class,
                &self.dm()?,
                Some(parent),
            )?;
        }
        if child_id.is_empty() {
            return Ok(nodename.to_owned());
        }
        let name = PathHelper::get_node_name(&child_id)?;
        if child_id != path_to(parent_id, &name) {
            return Err(PHPCRException::cannot_move_by_assignment(
                &self.describe(child)?,
            ));
        }
        Ok(name)
    }

    /// `change_set` is a copy, as upstream: the caller goes on with the
    /// value that the user set.
    fn compute_association_changes(
        &self,
        subject: &Subject<'_>,
        change_set: &PhpArray,
        association: Association,
    ) -> Result<(), Thrown> {
        let Subject {
            document, metadata, ..
        } = *subject;
        let fields = match association {
            Association::Reference => &metadata.reference_mappings,
            Association::Referrer => &metadata.referrers_mappings,
        };
        for field_name in fields {
            let mapping = mapping_of(metadata, field_name)?;
            let value = field(change_set, field_name);
            let is_many = match association {
                Association::Reference => mapping.is_association(MANY_TO_MANY),
                Association::Referrer => mapping.is_type("referrers"),
            };
            if !is_many {
                if association == Association::Reference
                    && mapping.is_association(MANY_TO_ONE)
                    && value.is_truthy()
                {
                    self.compute_related_changes(
                        mapping,
                        object_of(&value, association.argument())?,
                        association,
                    )?;
                }
                continue;
            }
            let collection = match persistent(&value) {
                Some(collection) if !collection.is_initialized() => continue,
                Some(collection) => collection,
                None => {
                    let value = if value.is_null() {
                        Value::Array(PhpArray::new())
                    } else {
                        value
                    };
                    if !is_collection(&value) {
                        return Err(PHPCRException::association_field_no_array(
                            &self.describe(document)?,
                            field_name,
                        ));
                    }
                    let collection =
                        self.association_collection(subject, mapping, &value, association)?;
                    self.set_collection(subject, field_name, &collection)?;
                    collection
                }
            };
            self.visit_collection(&collection);
            for associated in collection.to_array()?.values() {
                if !associated.is_null() {
                    self.compute_related_changes(
                        mapping,
                        object_of(associated, association.argument())?,
                        association,
                    )?;
                }
            }
            if !subject.is_new && mapping.cascades(CASCADE_REMOVE) {
                self.remove_orphans(subject.oid, field_name)?;
            }
        }
        Ok(())
    }

    /// Makes a collection of the ODM of the value that the user set.
    fn association_collection(
        &self,
        subject: &Subject<'_>,
        mapping: &Mapping,
        value: &Value,
        association: Association,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        let dm = self.dm()?;
        match association {
            Association::Reference => Ok(ReferenceManyCollection::create_from_collection(
                &dm,
                subject.document,
                &mapping.property(),
                value,
                mapping.text("targetDocument").as_deref(),
                !subject.is_new,
            )),
            Association::Referrer => {
                let referring_document = mapping.string("referringDocument");
                let referring = self.metadata(&referring_document)?;
                let referring_field = mapping_of(&referring, &mapping.string("referencedBy"))?;
                Ok(ReferrersCollection::create_from_collection(
                    &dm,
                    subject.document,
                    value,
                    referring_field.text("strategy").as_deref(),
                    referring_field.text("property").as_deref(),
                    Some(&referring_document),
                    !subject.is_new,
                ))
            }
        }
    }

    /// Puts a collection of the ODM into the document.
    fn set_collection(
        &self,
        subject: &Subject<'_>,
        field_name: &str,
        collection: &Arc<PersistentCollection>,
    ) -> Result<(), Thrown> {
        let value = Value::Object(Arc::clone(collection) as Object);
        subject
            .metadata
            .set_field_value(subject.document, field_name, value.clone())?;
        self.set_original(subject.oid, field_name, value);
        Ok(())
    }

    fn visit_collection(&self, collection: &Arc<PersistentCollection>) {
        let object: Object = Arc::clone(collection) as _;
        self.with(|state| {
            state
                .visited_collections
                .insert(oid(&object), Arc::clone(collection))
        });
    }

    fn original(&self, id: i64, field_name: &str) -> Option<Value> {
        self.with(|state| {
            state
                .original_data
                .get(&id)?
                .get(&Key::from(field_name))
                .cloned()
        })
    }

    /// Schedules the removal of the documents that the user took out of a
    /// collection with a cascade for it.
    fn remove_orphans(&self, id: i64, field_name: &str) -> Result<(), Thrown> {
        let original = self
            .original(id, field_name)
            .as_ref()
            .and_then(persistent)
            .ok_or_else(|| {
                RuntimeException::thrown(
                    "OriginalData for a collection association contains something else than a PersistentCollection.",
                )
            })?;
        for path in original.get_original_paths()? {
            if let Some(document) = self.get_document_by_id(&path)
                && !original.contains(&Value::Object(Arc::clone(&document)))?
            {
                self.schedule_remove(&document)?;
            }
        }
        Ok(())
    }

    fn compute_children_changes(
        &self,
        subject: &Subject<'_>,
        change_set: &PhpArray,
    ) -> Result<(), Thrown> {
        let Subject {
            document,
            metadata,
            oid: object_id,
            is_new,
        } = *subject;
        let id = self.known_id(object_id).unwrap_or_default();
        // Upstream takes the filter and the depth from the mapping of the
        // field before this one.
        let mut previous: Option<&Mapping> = None;
        for field_name in &metadata.children_mappings {
            let value = field(change_set, field_name);
            let collection = match persistent(&value) {
                Some(collection) if !collection.is_initialized() => continue,
                Some(collection) => collection,
                None => {
                    let value = if value.is_null() {
                        Value::Array(PhpArray::new())
                    } else {
                        value
                    };
                    if !is_collection(&value) {
                        return Err(PHPCRException::children_field_no_array(
                            &self.describe(document)?,
                            field_name,
                        ));
                    }
                    let collection = ChildrenCollection::create_from_collection(
                        &self.dm()?,
                        document,
                        &value,
                        previous.and_then(|mapping| filter_of(&mapping.get("filter"))),
                        previous.map_or(-1, fetch_depth_of),
                        !is_new,
                    );
                    self.set_collection(subject, field_name, &collection)?;
                    collection
                }
            };
            let mapping = mapping_of(metadata, field_name)?;
            previous = Some(mapping);
            self.visit_collection(&collection);

            let mut child_names = Vec::new();
            let mut moved_child_names = Vec::new();
            for (key, child) in collection.to_array()?.iter() {
                let Some(child) = child.as_object() else {
                    return Err(PHPCRException::children_contains_non_object(
                        &self.describe(document)?,
                        field_name,
                        child.gettype(),
                    ));
                };
                let original_name = key_text(key);
                let nodename = self.get_child_nodename(&id, &original_name, child, document)?;
                let child =
                    self.compute_child_changes(mapping, child, &id, &nodename, Some(document))?;
                collection.set(nodename.as_str(), Value::Object(child))?;
                if original_name != nodename {
                    collection.remove(key.clone())?;
                    moved_child_names.push(original_name);
                }
                child_names.push(nodename);
            }
            if !is_new {
                self.compute_order(subject, field_name, &id, &child_names, &moved_child_names)?;
            }
        }
        Ok(())
    }

    /// Finds the removed children and the new order.
    fn compute_order(
        &self,
        subject: &Subject<'_>,
        field_name: &str,
        id: &str,
        child_names: &[String],
        moved_child_names: &[String],
    ) -> Result<(), Thrown> {
        let original = self
            .original(subject.oid, field_name)
            .as_ref()
            .and_then(persistent)
            .filter(|collection| collection.is_children())
            .ok_or_else(|| {
                RuntimeException::thrown(
                    "OriginalData for a children association contains something else than a ChildrenCollection.",
                )
            })?;
        original.initialize()?;
        let mut original_names = Vec::new();
        for child_name in original.get_original_node_names()?.values() {
            // An integer is not the same as a string with its digits.
            let is_known = matches!(child_name, Value::String(name) if child_names
                .iter()
                .chain(moved_child_names)
                .any(|known| *name == **known));
            if !is_known {
                let path = path_to(id, &text_of(child_name)?);
                let child = self.get_document_by_id(&path).ok_or_else(|| {
                    Thrown::new(
                        "TypeError",
                        "spl_object_hash(): Argument #1 ($object) must be of type object, null given",
                        0,
                    )
                })?;
                // A child that moved away stays.
                let is_moved = self.with(|state| state.scheduled_moves.contains_key(&oid(&child)));
                if !is_moved {
                    self.schedule_remove(&child)?;
                    continue;
                }
            }
            original_names.push(child_name.clone());
        }
        if child_names.is_empty() {
            return Ok(());
        }
        let known = original_names
            .iter()
            .map(text_of)
            .collect::<Result<Vec<_>, _>>()?;
        let mut names = known.clone();
        for name in child_names.iter().filter(|name| !known.contains(name)) {
            original_names.push(Value::from(name.as_str()));
            names.push(name.clone());
        }
        let is_same_order = original_names.len() == child_names.len()
            && original_names
                .iter()
                .zip(child_names)
                .all(|(old, new)| loose_equals(old, &Value::from(new.as_str())));
        let object_id = subject.oid;
        if !is_same_order {
            let reordering = NodeHelper::calculate_order_before(&names, child_names)?;
            self.with(|state| {
                state
                    .document_changesets
                    .entry(object_id)
                    .or_default()
                    .add_reordering(reordering);
                state
                    .scheduled_updates
                    .insert(object_id, Arc::clone(subject.document))
            });
        } else if self.changed_fields(object_id).is_empty() {
            self.forget_changes(object_id);
        } else {
            self.with(|state| {
                if let Some(changes) = state.document_changesets.get(&object_id) {
                    changes.clear_reorderings();
                }
            });
        }
        Ok(())
    }

    /// `$this->documentChangesets[$oid]['fields'] ?? []`.
    pub(super) fn changed_fields(&self, id: i64) -> PhpArray {
        self.with(|state| state.document_changesets.get(&id).cloned())
            .map_or_default(|changes| changes.field_values())
    }

    fn forget_changes(&self, id: i64) {
        let _old = self.with(|state| {
            (
                state.document_changesets.remove(&id),
                state.scheduled_updates.shift_remove(&id),
            )
        });
    }

    fn set_changed_fields(&self, id: i64, fields: PhpArray) {
        let changes = self.with(|state| state.document_changesets.entry(id).or_default().clone());
        changes.set_fields(fields);
    }

    /// The changes of the parent, when it is a managed document.
    fn compute_parent_changes(
        &self,
        metadata: &ClassMetadataInfo,
        change_set: &PhpArray,
    ) -> Result<(), Thrown> {
        let Some(parent_field) = &metadata.parent_mapping else {
            return Ok(());
        };
        let parent = field(change_set, parent_field);
        if parent.is_null() {
            return Ok(());
        }
        let parent = object_of(&parent, "getDocumentState(): Argument #1 ($document)")?;
        let parent_class = self.metadata_of(parent)?;
        if self.get_document_state(parent)? == DocumentState::Managed {
            self.compute_change_set(&parent_class, parent)?;
        }
        Ok(())
    }

    /// `computeChangeSet()`: the changes of a managed document, and those
    /// of the documents that it leads to. Schedules an insert or an update.
    pub fn compute_change_set(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
    ) -> Result<(), Thrown> {
        let object_id = oid(document);
        if is_uninitialized(document)
            || !self.with(|state| state.changeset_computed.insert(object_id))
        {
            return Ok(());
        }

        let actual_data = actual_data(metadata, document)?;
        let mut change_set = actual_data.clone();
        let id = self.known_id(object_id).unwrap_or_default();
        let is_new = !self.with(|state| state.original_data.contains_key(&object_id));
        if is_new {
            self.with(|state| state.original_data.insert(object_id, change_set.clone()));
        } else {
            for (field_name, data) in self.changed_fields(object_id).iter() {
                self.set_original(object_id, &key_text(field_name), change_part(data, 0)?);
            }
        }

        self.compute_parent_changes(metadata, &change_set)?;
        for field_name in &metadata.child_mappings {
            let child = field(&change_set, field_name);
            if child.is_truthy() {
                let mapping = mapping_of(metadata, field_name)?;
                let child = self.compute_child_field(document, mapping, field_name, &child, &id)?;
                change_set.insert(field_name.as_str(), Value::Object(child));
            }
        }

        let subject = Subject {
            document,
            metadata,
            oid: object_id,
            is_new,
        };
        self.compute_association_changes(&subject, &change_set, Association::Reference)?;
        self.compute_association_changes(&subject, &change_set, Association::Referrer)?;
        for field_name in &metadata.mixed_referrers_mappings {
            if persistent(&field(&change_set, field_name))
                .is_some_and(|collection| collection.is_dirty())
            {
                return Err(PHPCRException::thrown(format!(
                    "The immutable mixed referrer collection in field {field_name} is dirty"
                )));
            }
        }
        self.compute_children_changes(&subject, &change_set)?;
        if !is_new {
            self.compute_move(&subject, &change_set)?;
        }

        let mut fields: PhpArray = change_set
            .iter()
            .filter(|(name, _)| metadata.mappings.contains_key(&key_text(name)))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect();
        let is_translatable = self.is_document_translatable(metadata);
        if is_translatable {
            let locale = self
                .get_current_locale(document, Some(metadata))?
                .unwrap_or_default();
            // A removed translation stays so.
            if !self.is_translation_removed(object_id, &locale) {
                self.do_bind_translation(document, &locale, metadata)?;
            }
        }
        if is_new {
            self.set_changed_fields(object_id, fields);
            self.with(|state| {
                state
                    .scheduled_inserts
                    .insert(object_id, Arc::clone(document))
            });
            return Ok(());
        }

        let mut translation_changes = false;
        if is_translatable {
            translation_changes = self.has_translation_changes(object_id);
            // Another locale is not a change of the document.
            if let Some(locale_field) = &metadata.locale_mapping {
                fields.remove(&Key::from(locale_field.as_str()));
            }
        }
        let fields = self.changes_of(object_id, &fields);
        if !fields.is_empty() || translation_changes {
            self.set_changed_fields(object_id, fields);
            let _old = self.with(|state| {
                state
                    .scheduled_updates
                    .insert(object_id, Arc::clone(document));
                state.original_data.insert(object_id, actual_data)
            });
        } else {
            let has_reorderings = self.with(|state| {
                state
                    .document_changesets
                    .get(&object_id)
                    .is_some_and(|changes| !changes.reorderings().is_empty())
            });
            if has_reorderings {
                self.set_changed_fields(object_id, PhpArray::new());
            } else {
                self.forget_changes(object_id);
            }
        }
        Ok(())
    }

    /// The fields with another value than the original one, as
    /// `[$old, $new]`.
    fn changes_of(&self, id: i64, fields: &PhpArray) -> PhpArray {
        let mut changes = PhpArray::new();
        for (name, value) in fields.iter() {
            let original = self.original(id, &key_text(name)).unwrap_or(Value::Null);
            let is_changed = match persistent(value) {
                Some(collection) if !collection.is_children() => collection.changed(),
                _ => !is_same(&original, value),
            };
            if is_changed {
                changes.insert(name.clone(), change(original, value.clone()));
            }
        }
        changes
    }

    /// Whether a translation was added, changed or removed.
    fn has_translation_changes(&self, id: i64) -> bool {
        self.with(|state| {
            let originals = state.original_translated_data.get(&id);
            state
                .document_translations
                .get(&id)
                .into_iter()
                .flatten()
                .any(|(locale, data)| {
                    let Some(data) = data.as_ref().filter(|data| !data.is_empty()) else {
                        return true;
                    };
                    let Some(original) = originals
                        .and_then(|originals| originals.get(locale))
                        .filter(|original| !original.is_empty())
                    else {
                        return true;
                    };
                    data.iter().any(|(name, value)| {
                        !original.get(name).unwrap_or(&Value::Null).identical(value)
                    })
                })
        })
    }

    fn compute_child_field(
        &self,
        document: &Object,
        mapping: &Mapping,
        field_name: &str,
        child: &Value,
        id: &str,
    ) -> Result<Object, Thrown> {
        if is_collection(child) {
            return Err(PHPCRException::child_field_is_array(
                &self.describe(document)?,
                field_name,
            ));
        }
        let Some(child) = child.as_object() else {
            return Err(PHPCRException::child_field_no_object(
                &self.describe(document)?,
                field_name,
                child.gettype(),
            ));
        };
        self.compute_child_changes(mapping, child, id, &mapping.string("nodeName"), None)
    }

    /// Schedules a move when the user assigned another parent or name.
    fn compute_move(&self, subject: &Subject<'_>, change_set: &PhpArray) -> Result<(), Thrown> {
        let Subject {
            document,
            metadata,
            oid: object_id,
            ..
        } = *subject;
        let changed = |field_name: Option<&String>| -> Option<Value> {
            let field_name = field_name?;
            let value = change_set.get(&Key::from(field_name.as_str()))?;
            let original = self.original(object_id, field_name)?;
            (!original.identical(value)).then(|| value.clone())
        };

        let dest_path = changed(metadata.parent_mapping.as_ref())
            .map(|parent| self.get_value_id(&parent))
            .transpose()?;
        let dest_name = changed(metadata.nodename.as_ref());
        if dest_path.is_some() || dest_name.as_ref().is_some_and(Value::is_truthy) {
            let dest_path = match (dest_path, &metadata.parent_mapping) {
                (Some(path), _) => path,
                (None, Some(parent_field))
                    if change_set.contains_key(&Key::from(parent_field.as_str())) =>
                {
                    self.get_value_id(&field(change_set, parent_field))?
                }
                (None, _) => PathHelper::get_parent_path(&self.get_document_id(document)?)?,
            };
            let dest_name = if let Some(name) = dest_name {
                text_of(&name)?
            } else {
                let name = metadata
                    .nodename
                    .as_ref()
                    .map_or(Value::Null, |nodename| field(change_set, nodename));
                if name.is_truthy() {
                    text_of(&name)?
                } else {
                    PathHelper::get_node_name(&self.get_document_id(document)?)?
                }
            };
            if ClassMetadataInfo::is_valid_nodename(&dest_name).is_some() {
                return Err(IdException::illegal_name(
                    document,
                    metadata.nodename.as_deref().unwrap_or_default(),
                    &dest_name,
                    None,
                ));
            }
            let parent = if dest_path == "/" { "" } else { &dest_path };
            self.schedule_move(document, &path_to(parent, &dest_name))?;
        }

        if let Some(id) = changed(metadata.identifier.as_ref()) {
            let original = metadata
                .identifier
                .as_ref()
                .and_then(|identifier| self.original(object_id, identifier))
                .unwrap_or(Value::Null);
            return Err(PHPCRException::thrown(format!(
                "The Id is immutable ({} !== {}). Please use DocumentManager::move to move the document: {}",
                text_of(&original)?,
                text_of(&id)?,
                self.describe(document)?
            )));
        }
        Ok(())
    }

    fn compute_child_changes(
        &self,
        mapping: &Mapping,
        child: &Object,
        parent_id: &str,
        nodename: &str,
        parent: Option<&Object>,
    ) -> Result<Object, Thrown> {
        let target_class = self.metadata_of(child)?;
        match self.get_document_state(child)? {
            DocumentState::New => {
                // A child is persisted without a cascade in the mapping.
                if let Some(nodename_field) = &target_class.nodename {
                    let assigned = target_class.get_field_value(child, nodename_field)?;
                    if assigned.is_truthy() {
                        let assigned = text_of(&assigned)?;
                        if assigned != nodename {
                            return Err(IdException::conflicting_child_name(
                                parent_id,
                                &mapping.field_name(),
                                nodename,
                                child,
                                &assigned,
                            ));
                        }
                    }
                }
                let child_id = path_to(parent_id, nodename);
                target_class.set_identifier_value(child, &child_id)?;
                let child = if self.get_document_by_id(&child_id).is_some() {
                    self.merge(child)?
                } else {
                    self.persist_new(&target_class, child, None, parent)?;
                    Arc::clone(child)
                };
                self.compute_change_set(&target_class, &child)?;
                Ok(child)
            }
            DocumentState::Detached => Err(InvalidArgumentException::thrown(format!(
                "A detached document was found through a child relationship during cascading a persist operation: {}",
                self.describe(child)?
            ))),
            _ => {
                if PathHelper::get_parent_path(&self.get_document_id(child)?)? != parent_id {
                    return Err(PHPCRException::cannot_move_by_assignment(
                        &self.describe(child)?,
                    ));
                }
                Ok(Arc::clone(child))
            }
        }
    }

    /// `computeReferenceChanges()` and `computeReferrerChanges()`.
    fn compute_related_changes(
        &self,
        mapping: &Mapping,
        related: &Object,
        association: Association,
    ) -> Result<(), Thrown> {
        let target_class = self.metadata_of(related)?;
        match self.get_document_state(related)? {
            DocumentState::New => {
                if !mapping.cascades(CASCADE_PERSIST) {
                    return Err(CascadeException::new_document_found(&super::name_of(
                        related,
                    )?));
                }
                self.persist_new(&target_class, related, None, None)?;
                self.compute_change_set(&target_class, related)
            }
            DocumentState::Detached => {
                let what = match association {
                    Association::Reference => "reference",
                    Association::Referrer => "referrer",
                };
                Err(InvalidArgumentException::thrown(format!(
                    "A detached document was found through a {what} during cascading a persist operation: {}",
                    self.describe(related)?
                )))
            }
            _ => Ok(()),
        }
    }
}

/// `getDocumentActualData()`: the values of the fields, without those of
/// the version, which the user does not manage.
fn actual_data(metadata: &ClassMetadataInfo, document: &Object) -> Result<PhpArray, Thrown> {
    let mut data = PhpArray::new();
    for (field_name, property) in &metadata.refl_fields {
        if metadata.version_name_field.as_ref() == Some(field_name)
            || metadata.version_created_field.as_ref() == Some(field_name)
        {
            continue;
        }
        let value = if property.is_initialized(&**document) {
            property.get_value(&**document)?
        } else {
            Value::Null
        };
        data.insert(field_name.as_str(), value);
    }
    Ok(data)
}

/// `$a === $b`. A node is one PHP object, whatever value holds it.
fn is_same(a: &Value, b: &Value) -> bool {
    match (node_of(a), node_of(b)) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => a.identical(b),
    }
}
