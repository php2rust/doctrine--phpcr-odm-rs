//! Tracks the documents of a manager and writes their changes.
//!
//! The parts of the class are in the modules of this directory: what loads
//! documents, computes the changes, writes them, merges documents, and
//! works with translations and versions.
//!
//! PHP identifies an object by its `spl_object_hash()`. Here it is
//! `spl_object_id()`.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

mod change_sets;
mod commit;
mod load;
mod merge;
mod translations;
mod versions;

#[cfg(feature = "jackalope")]
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::{fmt, mem};

use indexmap::{IndexMap, IndexSet};
use php2rs_compatibility_tools::value::value::spl_object_id;
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_event_manager::{
    EventArgs, EventDispatcher, EventListenerIntrospector, EventManager,
};
use php2rs_doctrine_persistence::event::{LifecycleEventArgs, OnClearEventArgs};
use php2rs_doctrine_persistence::proxy::Proxy;
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::version::{VersionHistoryInterface, VersionInterface};
use php2rs_phpcr_phpcr::{ExceptionClass, Filter, NodeInterface, SessionInterface};
use php2rs_phpcr_phpcr_utils::UUIDHelper;

use crate::change_set::ChangeSet;
use crate::class_utils::get_class;
use crate::collection_object::{CollectionRef, downcast};
use crate::configuration::{Configuration, UuidGenerator};
use crate::document_class_mapper_interface::DocumentClassMapperInterface;
use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::event::{self, ListenersInvoker, from_listener};
use crate::exception::{InvalidArgumentException, RuntimeException};
use crate::id::{self, IdGenerator};
use crate::mapping::class_metadata::{CASCADE_PERSIST, CASCADE_REMOVE, MANY_TO_ONE};
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::object::as_proxy;
use crate::persistent_collection::PersistentCollection;
use crate::phpcr_exception::PHPCRException;
use crate::phpcr_exception_interface::is_exception;
use crate::reference_many_collection::ReferenceType;
use crate::tools::helper::PrefetchHelper;

/// The state of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentState {
    /// `STATE_NEW`: the database does not have it.
    New = 1,
    /// `STATE_MANAGED`.
    Managed = 2,
    /// `STATE_REMOVED`: the next flush removes it.
    Removed = 3,
    /// `STATE_DETACHED`: the database has it, but it is not managed.
    Detached = 4,
    /// `STATE_FROZEN`: a version, which cannot be changed.
    Frozen = 5,
}

/// `$hints`: how to load a document.
#[derive(Debug, Clone, Default)]
#[expect(clippy::struct_excessive_bools, reason = "the hints of PHP")]
pub struct Hints {
    /// Loads the values of a managed document again.
    pub refresh: bool,
    /// The locale of the document.
    pub locale: Option<String>,
    /// Whether other locales are permitted: by default only with a locale.
    pub fallback: Option<bool>,
    /// Whether to load related nodes in one call: yes by default.
    pub prefetch: Option<bool>,
    /// The name of the version that the node is of.
    pub version_name: Option<String>,
    /// Gives `null` for a hard reference to a node that does not exist.
    pub ignore_hard_reference_not_found: bool,
}

/// `[$document, $srcName, $targetName, $before]`: a scheduled reorder.
#[derive(Debug, Clone)]
pub struct ScheduledReorder {
    /// The parent.
    pub document: Object,
    /// The name of the child to move.
    pub src_name: String,
    /// The name of the child that it goes to.
    pub target_name: String,
    /// Whether it goes before that child.
    pub before: bool,
}

/// The locales of a document.
#[derive(Debug, Clone, Default)]
struct Locales {
    original: Option<String>,
    current: Option<String>,
}

type Translations = IndexMap<String, Option<PhpArray>>;

#[expect(clippy::struct_field_names, reason = "the names of PHP")]
#[derive(Default)]
struct State {
    identity_map: IndexMap<String, Object>,
    document_ids: IndexMap<i64, String>,
    document_history: HashMap<i64, Arc<dyn VersionHistoryInterface>>,
    document_version: HashMap<i64, Arc<dyn VersionInterface>>,
    document_state: HashMap<i64, DocumentState>,
    /// The bound translations: `None` for a removed one.
    document_translations: HashMap<i64, Translations>,
    document_locales: HashMap<i64, Locales>,
    original_data: HashMap<i64, PhpArray>,
    original_translated_data: HashMap<i64, IndexMap<String, PhpArray>>,
    document_changesets: HashMap<i64, ChangeSet>,
    scheduled_updates: IndexMap<i64, Object>,
    scheduled_inserts: IndexMap<i64, Object>,
    scheduled_moves: IndexMap<i64, (Object, String)>,
    scheduled_reorders: IndexMap<i64, Vec<ScheduledReorder>>,
    scheduled_removals: IndexMap<i64, Object>,
    visited_collections: IndexMap<i64, Arc<PersistentCollection>>,
    changeset_computed: IndexSet<i64>,
}

/// `Doctrine\ODM\PHPCR\UnitOfWork`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the properties of the PHP class"
)]
pub struct UnitOfWork {
    dm: Weak<dyn DocumentManagerInterface>,
    session: Arc<dyn SessionInterface>,
    event_manager: Arc<EventManager>,
    event_listeners_invoker: ListenersInvoker,
    document_class_mapper: Arc<dyn DocumentClassMapperInterface>,
    uuid_generator: UuidGenerator,
    validate_document_name: bool,
    write_metadata: bool,
    prefetch_helper: Mutex<Arc<PrefetchHelper>>,
    id_generators: Mutex<HashMap<i64, Arc<dyn IdGenerator>>>,
    /// Never locked while code outside of this module runs.
    state: Mutex<State>,
}

impl fmt::Debug for UnitOfWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UnitOfWork")
            .field(
                "documents",
                &self.with(|state| state.identity_map.keys().cloned().collect::<Vec<_>>()),
            )
            .finish_non_exhaustive()
    }
}

/// The objects that a pass over the documents saw.
type Visited = IndexSet<i64>;

fn oid(object: &Object) -> i64 {
    spl_object_id(object)
}

/// The object of a value. `argument` is the argument of the method that
/// takes it in PHP.
///
/// # Errors
///
/// PHP's `TypeError` for another value.
fn object_of<'a>(value: &'a Value, argument: &str) -> Result<&'a Object, Thrown> {
    value.as_object().ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "Doctrine\\ODM\\PHPCR\\UnitOfWork::{argument} must be of type object, {} given",
                value.debug_type()
            ),
            0,
        )
    })
}

/// `$array[$name]`: `null` for an unknown name.
fn field(array: &PhpArray, name: &str) -> Value {
    array.get(&Key::from(name)).cloned().unwrap_or(Value::Null)
}

/// `$value instanceof PersistentCollection`.
fn persistent(value: &Value) -> Option<Arc<PersistentCollection>> {
    downcast::<PersistentCollection>(value.as_object()?)
}

/// `is_array($value) || $value instanceof Collection`.
fn is_collection(value: &Value) -> bool {
    value.as_array().is_some() || CollectionRef::of(value).is_some()
}

/// The elements of `foreach ($value as …)`: none for another value than an
/// array or a collection.
fn elements(value: &Value) -> Result<PhpArray, Thrown> {
    if let Some(array) = value.as_array() {
        return Ok(array.clone());
    }
    CollectionRef::of(value).map_or_else(|| Ok(PhpArray::new()), |collection| collection.to_array())
}

/// The elements of a related collection. A `PersistentCollection` is not
/// loaded for it.
fn loaded_elements(value: &Value) -> Result<PhpArray, Thrown> {
    persistent(value).map_or_else(
        || elements(value),
        |collection| collection.unwrap().to_array(),
    )
}

/// Whether the object is a proxy that is not loaded.
fn is_uninitialized(object: &Object) -> bool {
    as_proxy(object).is_some_and(|proxy| !proxy.is_loaded())
}

/// The filter of a children mapping.
fn filter_of(value: &Value) -> Option<Filter> {
    match value {
        Value::Array(names) => Some(Filter::Names(
            names
                .values()
                .filter_map(Value::to_php_string)
                .map(|name| name.to_string_lossy().into_owned())
                .collect(),
        )),
        Value::Null => None,
        pattern => pattern
            .to_php_string()
            .map(|pattern| Filter::Pattern(pattern.to_string_lossy().into_owned())),
    }
}

/// `fetchDepth` of a children mapping.
fn fetch_depth_of(mapping: &Mapping) -> i64 {
    if mapping.get("fetchDepth").is_null() {
        -1
    } else {
        mapping.int("fetchDepth")
    }
}

fn text_of(value: &Value) -> Result<String, Thrown> {
    Ok(ops::to_string(value)?.to_string_lossy().into_owned())
}

/// `getReferenceManyCollectionTypeFromMetadata()`.
fn reference_type(mapping: &Mapping) -> ReferenceType {
    if mapping.text("strategy").as_deref() == Some("path") {
        ReferenceType::Path
    } else {
        ReferenceType::Uuid
    }
}

/// The fields of the references and the referrers.
fn association_fields(metadata: &ClassMetadataInfo) -> impl Iterator<Item = &String> {
    metadata
        .reference_mappings
        .iter()
        .chain(&metadata.referrers_mappings)
}

fn mapping_of<'a>(metadata: &'a ClassMetadataInfo, field: &str) -> Result<&'a Mapping, Thrown> {
    metadata
        .mappings
        .get(field)
        .ok_or_else(|| Thrown::new("Error", format!("Undefined array key \"{field}\""), 0))
}

impl UnitOfWork {
    /// `new UnitOfWork($dm)`.
    pub fn new(dm: &Arc<dyn DocumentManagerInterface>) -> Self {
        Self::for_manager(
            Arc::downgrade(dm),
            &dm.get_phpcr_session(),
            &dm.get_configuration(),
            &dm.get_event_manager(),
        )
    }

    /// `new UnitOfWork($dm)` for a manager that is not complete.
    pub(crate) fn for_manager(
        dm: Weak<dyn DocumentManagerInterface>,
        session: &Arc<dyn SessionInterface>,
        config: &Arc<Configuration>,
        event_manager: &Arc<EventManager>,
    ) -> Self {
        Self {
            dm,
            session: Arc::clone(session),
            event_manager: Arc::clone(event_manager),
            event_listeners_invoker: ListenersInvoker::new(Arc::clone(event_manager)),
            document_class_mapper: config.get_document_class_mapper(),
            uuid_generator: config.get_uuid_generator(),
            validate_document_name: config.get_validate_doctrine_metadata(),
            write_metadata: config.get_write_doctrine_metadata(),
            prefetch_helper: Mutex::new(Arc::new(PrefetchHelper)),
            id_generators: Mutex::default(),
            state: Mutex::default(),
        }
    }

    fn with<R>(&self, work: impl FnOnce(&mut State) -> R) -> R {
        work(&mut self.state.lock().ignore_poison())
    }

    fn dm(&self) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
        upgrade(&self.dm)
    }

    /// `$this->dm->getClassMetadata(get_class($document))`.
    fn metadata_of(&self, document: &Object) -> Result<Arc<ClassMetadataInfo>, Thrown> {
        self.metadata(document.class())
    }

    fn metadata(&self, class: &str) -> Result<Arc<ClassMetadataInfo>, Thrown> {
        Ok(self.dm()?.get_document_metadata(class)?.info())
    }

    /// Calls the callbacks and the listeners of a lifecycle event.
    fn fire(
        &self,
        metadata: &ClassMetadataInfo,
        event_name: &str,
        document: &Object,
    ) -> Result<(), Thrown> {
        let invoke = self
            .event_listeners_invoker
            .get_subscribed_systems(metadata, event_name);
        if invoke == event::INVOKE_NONE {
            return Ok(());
        }
        let args = LifecycleEventArgs::new(Arc::clone(document), self.dm()?);
        self.event_listeners_invoker
            .invoke(metadata, event_name, document, &args, invoke)
    }

    /// `setPrefetchHelper()`.
    pub fn set_prefetch_helper(&self, helper: Arc<PrefetchHelper>) {
        *self.prefetch_helper.lock().ignore_poison() = helper;
    }

    /// `getPrefetchHelper()`.
    pub fn get_prefetch_helper(&self) -> Arc<PrefetchHelper> {
        Arc::clone(&self.prefetch_helper.lock().ignore_poison())
    }

    /// `validateClassName()`: a `ClassMismatchException` for a document of
    /// another class, unless the configuration turns the validation off.
    pub fn validate_class_name(
        &self,
        document: &Object,
        class_name: Option<&str>,
    ) -> Result<(), Thrown> {
        match class_name {
            Some(class_name) if !class_name.is_empty() && self.validate_document_name => self
                .document_class_mapper
                .validate_class_name(&self.dm()?, document, class_name),
            _ => Ok(()),
        }
    }

    /// `scheduleInsert()`: makes a document managed, and those that its
    /// mapping cascades to.
    pub fn schedule_insert(&self, document: &Object) -> Result<(), Thrown> {
        self.do_schedule_insert(document, &mut Visited::new())
    }

    fn do_schedule_insert(&self, document: &Object, visited: &mut Visited) -> Result<(), Thrown> {
        let id = oid(document);
        if !visited.insert(id) {
            return Ok(());
        }
        let class = self.metadata_of(document)?;
        if class.is_mapped_superclass {
            return Err(InvalidArgumentException::thrown(format!(
                "Cannot persist a mapped super class instance: {}",
                class.name
            )));
        }
        self.cascade_schedule_parent_insert(&class, document, visited)?;
        match self.get_document_state(document)? {
            DocumentState::New => {
                self.persist_new(&class, document, None, None)?;
            }
            DocumentState::Managed => {}
            DocumentState::Removed => {
                self.with(|state| state.scheduled_removals.shift_remove(&id));
                self.set_document_state(id, DocumentState::Managed);
            }
            DocumentState::Detached => {
                return Err(InvalidArgumentException::thrown(format!(
                    "Detached document or new document with already existing id passed to persist(): {}",
                    self.describe(document)?
                )));
            }
            DocumentState::Frozen => {
                return Err(InvalidArgumentException::thrown(format!(
                    "Document versions cannot be persisted: {}",
                    self.describe(document)?
                )));
            }
        }
        self.cascade_schedule_insert(&class, document, visited)
    }

    fn cascade_schedule_insert(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
        visited: &mut Visited,
    ) -> Result<(), Thrown> {
        for field_name in association_fields(metadata) {
            let mapping = mapping_of(metadata, field_name)?;
            if !mapping.cascades(CASCADE_PERSIST) {
                continue;
            }
            let related = metadata.get_field_value(document, field_name)?;
            if related.is_null() {
                continue;
            }
            let no_document = |value: &Value| -> Result<Thrown, Thrown> {
                Ok(PHPCRException::thrown(format!(
                    "A reference field may only contain mapped documents, found <{}> in field \"{field_name}\" of \"{}\"",
                    value.gettype(),
                    self.describe(document)?
                )))
            };
            if mapping.is_association(MANY_TO_ONE) {
                if is_collection(&related) {
                    return Err(PHPCRException::thrown(format!(
                        "Referenced document is not stored correctly in a reference-one property. Do not use array notation or a (ReferenceMany)Collection in field \"{field_name}\" of document \"{}\"",
                        self.describe(document)?
                    )));
                }
                let Some(related) = related.as_object() else {
                    return Err(no_document(&related)?);
                };
                if self.get_document_state(related)? == DocumentState::New {
                    self.do_schedule_insert(related, visited)?;
                }
                continue;
            }
            if !is_collection(&related) {
                return Err(PHPCRException::thrown(format!(
                    "Referenced documents are not stored correctly in a reference-many property. Use array notation or a (ReferenceMany)Collection: {}",
                    self.describe(document)?
                )));
            }
            for value in elements(&related)?.values() {
                if !value.is_truthy() {
                    continue;
                }
                let Some(related) = value.as_object() else {
                    return Err(no_document(value)?);
                };
                if self.get_document_state(related)? == DocumentState::New {
                    self.do_schedule_insert(related, visited)?;
                }
            }
        }
        Ok(())
    }

    fn cascade_schedule_parent_insert(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
        visited: &mut Visited,
    ) -> Result<(), Thrown> {
        let Some(parent_field) = &metadata.parent_mapping else {
            return Ok(());
        };
        let parent = metadata.get_field_value(document, parent_field)?;
        if parent.is_null() {
            return Ok(());
        }
        let parent = object_of(&parent, "getDocumentState(): Argument #1 ($document)")?;
        if self.get_document_state(parent)? == DocumentState::New {
            self.do_schedule_insert(parent, visited)?;
        }
        Ok(())
    }

    fn get_id_generator(&self, r#type: i64) -> Result<Arc<dyn IdGenerator>, Thrown> {
        let known = self
            .id_generators
            .lock()
            .ignore_poison()
            .get(&r#type)
            .cloned();
        if let Some(generator) = known {
            return Ok(generator);
        }
        let generator = id::create(r#type)?;
        self.id_generators
            .lock()
            .ignore_poison()
            .insert(r#type, Arc::clone(&generator));
        Ok(generator)
    }

    /// `scheduleMove()`: moves the document on the next flush.
    pub fn schedule_move(&self, document: &Object, target_path: &str) -> Result<(), Thrown> {
        let id = oid(document);
        match self.get_document_state(document)? {
            DocumentState::New => {
                self.with(|state| state.scheduled_inserts.shift_remove(&id));
            }
            DocumentState::Removed => {
                self.with(|state| state.scheduled_removals.shift_remove(&id));
            }
            DocumentState::Detached => {
                return Err(InvalidArgumentException::thrown(format!(
                    "Detached document passed to move(): {}",
                    self.describe(document)?
                )));
            }
            DocumentState::Managed | DocumentState::Frozen => {}
        }
        self.with(|state| {
            state
                .scheduled_moves
                .insert(id, (Arc::clone(document), target_path.to_owned()))
        });
        self.set_document_state(id, DocumentState::Managed);
        Ok(())
    }

    /// `scheduleReorder()`: moves a child on the next flush.
    pub fn schedule_reorder(
        &self,
        document: &Object,
        src_name: &str,
        target_name: &str,
        before: bool,
    ) -> Result<(), Thrown> {
        let what = match self.get_document_state(document)? {
            DocumentState::Removed => Some("Removed"),
            DocumentState::Detached => Some("Detached"),
            _ => None,
        };
        if let Some(what) = what {
            return Err(InvalidArgumentException::thrown(format!(
                "{what} document passed to reorder(): {}",
                self.describe(document)?
            )));
        }
        self.with(|state| {
            state
                .scheduled_reorders
                .entry(oid(document))
                .or_default()
                .push(ScheduledReorder {
                    document: Arc::clone(document),
                    src_name: src_name.to_owned(),
                    target_name: target_name.to_owned(),
                    before,
                });
        });
        Ok(())
    }

    /// `scheduleRemove()`: removes the document on the next flush, and
    /// those that its mapping cascades to.
    pub fn schedule_remove(&self, document: &Object) -> Result<(), Thrown> {
        self.do_remove(document, &mut Visited::new())
    }

    fn do_remove(&self, document: &Object, visited: &mut Visited) -> Result<(), Thrown> {
        let id = oid(document);
        if !visited.insert(id) {
            return Ok(());
        }
        match self.get_document_state(document)? {
            DocumentState::New => {
                self.with(|state| state.scheduled_inserts.shift_remove(&id));
            }
            DocumentState::Managed => {
                self.with(|state| {
                    let moved = state.scheduled_moves.shift_remove(&id);
                    (moved, state.scheduled_reorders.shift_remove(&id))
                });
            }
            DocumentState::Detached => {
                return Err(InvalidArgumentException::thrown(format!(
                    "Detached document passed to remove(): {}",
                    self.describe(document)?
                )));
            }
            DocumentState::Removed | DocumentState::Frozen => {}
        }
        self.with(|state| state.scheduled_removals.insert(id, Arc::clone(document)));
        self.set_document_state(id, DocumentState::Removed);
        let class = self.metadata_of(document)?;
        self.fire(&class, event::PRE_REMOVE, document)?;
        self.cascade_remove(&class, document, visited)
    }

    /// PHPCR removes the children itself.
    fn cascade_remove(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
        visited: &mut Visited,
    ) -> Result<(), Thrown> {
        for field_name in association_fields(metadata) {
            if !mapping_of(metadata, field_name)?.cascades(CASCADE_REMOVE) {
                continue;
            }
            let related = metadata.get_field_value(document, field_name)?;
            if is_collection(&related) {
                // This loads the collection.
                for document in elements(&related)?
                    .values()
                    .filter(|value| !value.is_null())
                {
                    self.do_remove(
                        object_of(document, "doRemove(): Argument #1 ($document)")?,
                        visited,
                    )?;
                }
            } else if !related.is_null() {
                self.do_remove(
                    object_of(&related, "doRemove(): Argument #1 ($document)")?,
                    visited,
                )?;
            }
        }
        Ok(())
    }

    fn purge_children(&self, document: &Object) -> Result<(), Thrown> {
        if is_uninitialized(document) {
            return Ok(());
        }
        let class = self.metadata_of(document)?;
        for field_name in &class.child_mappings {
            let child = class.get_field_value(document, field_name)?;
            if !child.is_null() {
                let child = object_of(&child, "purgeChildren(): Argument #1 ($document)")?;
                self.purge_children(child)?;
                self.unregister_document(child);
            }
        }
        Ok(())
    }

    fn set_document_state(&self, id: i64, document_state: DocumentState) {
        self.with(|state| state.document_state.insert(id, document_state));
    }

    /// `getDocumentState()`.
    pub fn get_document_state(&self, document: &Object) -> Result<DocumentState, Thrown> {
        if let Some(state) = self.with(|state| state.document_state.get(&oid(document)).copied()) {
            return Ok(state);
        }
        // This uses the metadata only if the id is mapped.
        let Some(id) = self.determine_document_id(document, None)? else {
            return Ok(DocumentState::New);
        };
        if self.get_document_by_id(&id).is_some() || self.session.node_exists(&id)? {
            Ok(DocumentState::Detached)
        } else {
            Ok(DocumentState::New)
        }
    }

    /// `isScheduledForInsert()`.
    pub fn is_scheduled_for_insert(&self, document: &Object) -> bool {
        self.with(|state| state.scheduled_inserts.contains_key(&oid(document)))
    }

    /// `persistNew()`: makes a new document managed, with an id from its
    /// generator. `override_id_generator` is another type of generator.
    pub fn persist_new(
        &self,
        metadata: &ClassMetadataInfo,
        document: &Object,
        override_id_generator: Option<i64>,
        parent: Option<&Object>,
    ) -> Result<(), Thrown> {
        self.fire(metadata, event::PRE_PERSIST, document)?;
        let generator_type = override_id_generator
            .filter(|r#type| *r#type != 0)
            .unwrap_or(metadata.id_generator);
        let generator = self.get_id_generator(generator_type)?;
        let id = generator.generate(document, metadata, &self.dm()?, parent)?;
        self.register_document(document, &id)?;
        if !generator.is_assigned() {
            metadata.set_identifier_value(document, &id)?;
        }

        // A mapped UUID is made early, or checked if there is one.
        if let Some(uuid_field) = metadata.get_uuid_field_name() {
            let existing = metadata.get_field_value(document, uuid_field)?;
            if existing.is_truthy() {
                let existing = text_of(&existing)?;
                if !UUIDHelper::is_uuid(&existing) {
                    return Err(RuntimeException::invalid_uuid(
                        &id,
                        &get_class(document),
                        &existing,
                    ));
                }
            } else {
                metadata.set_field_value(document, uuid_field, self.generate_uuid())?;
            }
        }
        Ok(())
    }

    fn unregister_document(&self, document: &Object) {
        let id = oid(document);
        // What goes is dropped after the lock.
        let _gone = self.with(|state| {
            let path = state.document_ids.shift_remove(&id);
            state.document_state.remove(&id);
            state.document_translations.remove(&id);
            state.document_locales.remove(&id);
            state.original_translated_data.remove(&id);
            state.changeset_computed.shift_remove(&id);
            (
                path.and_then(|path| state.identity_map.shift_remove(&path)),
                state.scheduled_removals.shift_remove(&id),
                state.scheduled_updates.shift_remove(&id),
                state.scheduled_moves.shift_remove(&id),
                state.scheduled_reorders.shift_remove(&id),
                state.scheduled_inserts.shift_remove(&id),
                state.original_data.remove(&id),
                state.document_changesets.remove(&id),
                state.document_history.remove(&id),
                state.document_version.remove(&id),
            )
        });
    }

    /// `registerDocument()`: makes the document managed under the path.
    pub fn register_document(&self, document: &Object, id: &str) -> Result<(), Thrown> {
        let object_id = oid(document);
        self.with(|state| {
            state.document_ids.insert(object_id, id.to_owned());
            state
                .identity_map
                .insert(id.to_owned(), Arc::clone(document))
        });
        // Versions are managed, but take no updates.
        let is_frozen = self.session.node_exists(id)?
            && self
                .session
                .get_node(id, -1)?
                .is_node_type("nt:frozenNode")?;
        self.set_document_state(
            object_id,
            if is_frozen {
                DocumentState::Frozen
            } else {
                DocumentState::Managed
            },
        );
        Ok(())
    }

    /// `contains()`: whether the document is managed and not scheduled for
    /// removal.
    pub fn contains(&self, document: &Object) -> bool {
        self.contains_oid(oid(document))
    }

    fn contains_oid(&self, id: i64) -> bool {
        self.with(|state| {
            state.document_ids.contains_key(&id) && !state.scheduled_removals.contains_key(&id)
        })
    }

    /// `getDocumentById()`: the managed document with the path.
    pub fn get_document_by_id(&self, id: &str) -> Option<Object> {
        self.with(|state| state.identity_map.get(id).cloned())
    }

    fn known_id(&self, id: i64) -> Option<String> {
        self.with(|state| state.document_ids.get(&id).cloned())
            .filter(|id| !id.is_empty())
    }

    /// `getDocumentId()`: the path of a managed document.
    ///
    /// # Errors
    ///
    /// `PHPCRException` for a document that is not managed.
    pub fn get_document_id(&self, document: &Object) -> Result<String, Thrown> {
        match self.known_id(oid(document)) {
            Some(id) => Ok(id),
            None => Err(PHPCRException::thrown(format!(
                "Document is not managed and has no id: {}",
                name_of(document)?
            ))),
        }
    }

    /// `getDocumentId()` of a value, which can be `null`.
    fn get_value_id(&self, document: &Value) -> Result<String, Thrown> {
        let document = document
            .as_object()
            .ok_or_else(|| PHPCRException::thrown("Document is not managed and has no id"))?;
        self.get_document_id(document)
    }

    /// `determineDocumentId()`: the mapped id, else the one of the managed
    /// document.
    pub fn determine_document_id(
        &self,
        document: &Object,
        metadata: Option<&ClassMetadataInfo>,
    ) -> Result<Option<String>, Thrown> {
        let loaded;
        let metadata = if let Some(metadata) = metadata {
            metadata
        } else {
            loaded = self.metadata_of(document)?;
            &loaded
        };
        if metadata.identifier.is_some() {
            let id = metadata.get_identifier_value(document)?;
            if !id.is_empty() && id != "0" {
                return Ok(Some(id));
            }
        }
        Ok(self.known_id(oid(document)))
    }

    /// `initializeObject()`: loads a proxy or a collection.
    #[expect(clippy::unused_self, reason = "a method of an object in PHP")]
    pub fn initialize_object(&self, object: &Object) -> Result<(), Thrown> {
        if let Some(proxy) = as_proxy(object) {
            return proxy.load();
        }
        downcast::<PersistentCollection>(object)
            .map_or(Ok(()), |collection| collection.initialize())
    }

    /// `clear()`: forgets all documents and changes.
    pub fn clear(&self) -> Result<(), Thrown> {
        let old = self.with(mem::take);
        drop(old);
        self.invoke_global_event(event::ON_CLEAR, &OnClearEventArgs::new(self.dm()?))?;
        self.session.refresh(false)
    }

    /// `objToStr()`: a text for error messages.
    fn describe(&self, object: &Object) -> Result<String, Thrown> {
        let name = name_of(object)?;
        let id = match self.determine_document_id(object, None) {
            Ok(Some(id)) => id,
            Ok(None) => "unmanaged or new document without id".to_owned(),
            Err(error) if is_exception(&error) => "failed to determine id".to_owned(),
            Err(error) => return Err(error),
        };
        Ok(format!("{name} ({id})"))
    }

    fn generate_uuid(&self) -> String {
        (self.uuid_generator)()
    }

    /// `setFetchDepth()`: sets how many levels of children Jackalope loads
    /// with a node, and returns the old value, which `getSessionOption()`
    /// of Jackalope gives as a boolean. 0 for another session, or without
    /// the feature `jackalope`.
    #[cfg_attr(
        not(feature = "jackalope"),
        expect(
            clippy::unused_self,
            clippy::missing_const_for_fn,
            clippy::unnecessary_wraps,
            reason = "the feature uses the session"
        )
    )]
    pub fn set_fetch_depth(&self, fetch_depth: Option<i64>) -> Result<i64, Thrown> {
        #[cfg(feature = "jackalope")]
        {
            use php2rs_jackalope_jackalope::session::{OPTION_FETCH_DEPTH, Session};

            let session: &dyn Any = &*self.session;
            if let Some(session) = session.downcast_ref::<Session>() {
                let old = session.get_session_option(OPTION_FETCH_DEPTH)?;
                if let Some(fetch_depth) = fetch_depth {
                    session.set_session_option(OPTION_FETCH_DEPTH, &Value::Int(fetch_depth))?;
                }
                return Ok(i64::from(old));
            }
        }
        let _ = fetch_depth;
        Ok(0)
    }

    /// `getScheduledUpdates()`.
    pub fn get_scheduled_updates(&self) -> Vec<Object> {
        self.with(|state| state.scheduled_updates.values().cloned().collect())
    }

    /// `getScheduledInserts()`.
    pub fn get_scheduled_inserts(&self) -> Vec<Object> {
        self.with(|state| state.scheduled_inserts.values().cloned().collect())
    }

    /// `getScheduledMoves()`: the documents with their new paths.
    pub fn get_scheduled_moves(&self) -> Vec<(Object, String)> {
        self.with(|state| state.scheduled_moves.values().cloned().collect())
    }

    /// `getScheduledReorders()`: one list for each parent.
    pub fn get_scheduled_reorders(&self) -> Vec<Vec<ScheduledReorder>> {
        self.with(|state| state.scheduled_reorders.values().cloned().collect())
    }

    /// `getScheduledRemovals()`.
    pub fn get_scheduled_removals(&self) -> Vec<Object> {
        self.with(|state| state.scheduled_removals.values().cloned().collect())
    }

    /// `invokeGlobalEvent()`.
    pub fn invoke_global_event(
        &self,
        event_name: &str,
        event: &dyn EventArgs,
    ) -> Result<(), Thrown> {
        if self.event_manager.has_listeners(event_name) {
            self.event_manager
                .dispatch_event(event_name, Some(event))
                .map_err(from_listener)?;
        }
        Ok(())
    }

    /// A `ClassMetadata::assertValidChildClass()` for the parent node.
    fn validate_child_class(
        &self,
        parent_node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        let parent_class =
            self.document_class_mapper
                .get_class_name(&self.dm()?, parent_node, None)?;
        self.metadata(&parent_class)?
            .assert_valid_child_class(metadata)
    }
}

/// `objToStr()` without a document manager.
fn name_of(object: &Object) -> Result<String, Thrown> {
    if object.is_stringable() {
        text_of(&Value::Object(Arc::clone(object)))
    } else {
        Ok(format!("{}@{:032x}", get_class(object), oid(object)))
    }
}
