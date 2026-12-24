//! A collection that loads its documents when it is used.
//!
//! PHP has an abstract class with one class for each sort of relation. Here
//! [`PersistentCollection`] is one type, and its sort is one of
//! [`ChildrenCollection`], [`ReferenceManyCollection`] and
//! [`ReferrersCollection`] (which has the immutable collection too). Their
//! `new` functions give a `PersistentCollection`.
//!
//! A collection does not keep its document or the document manager alive:
//! both hold the collection.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/PersistentCollection.php

use std::sync::{Arc, Mutex, MutexGuard, Weak};
use std::{fmt, ptr};

use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, PhpString, Thrown, Value,
};
use php2rs_doctrine_collections::ArrayCollection;
use php2rs_doctrine_collections::object::{METHODS, MethodCall, key_argument, optional_key, pairs};
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::children_collection::ChildrenCollection;
use crate::collection_object::CollectionRef;
use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::exception::BadMethodCallException;
use crate::reference_many_collection::ReferenceManyCollection;
use crate::referrers_collection;
use crate::referrers_collection::ReferrersCollection;

/// `Doctrine\ODM\PHPCR\PersistentCollection`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\PersistentCollection";

const INTERFACES: [&str; 8] = [
    CLASS,
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "ArrayAccess",
    "Countable",
    "IteratorAggregate",
    "Traversable",
    "Stringable",
];

/// Where the elements come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Initialized {
    /// `INITIALIZED_NONE`.
    None,
    /// `INITIALIZED_FROM_COLLECTION`.
    FromCollection,
    /// `INITIALIZED_FROM_COLLECTION_FORCE`: a new state for the database.
    FromCollectionForce,
    /// `INITIALIZED_FROM_PHPCR`.
    FromPhpcr,
}

/// The sort of the collection, with its own properties.
#[derive(Debug, Clone)]
pub enum Kind {
    Children(ChildrenCollection),
    ReferenceMany(ReferenceManyCollection),
    Referrers(ReferrersCollection),
}

pub struct State {
    pub(crate) collection: Option<CollectionRef>,
    pub(crate) is_dirty: bool,
    pub(crate) initialized: Initialized,
    pub(crate) locale: Option<String>,
    pub(crate) kind: Kind,
}

/// `Doctrine\ODM\PHPCR\PersistentCollection`: any collection of the ODM.
pub struct PersistentCollection {
    class: &'static str,
    dm: Weak<dyn DocumentManagerInterface>,
    document: Weak<dyn PhpObject>,
    state: Mutex<State>,
}

impl fmt::Debug for PersistentCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.lock();
        f.debug_struct(self.class)
            .field("initialized", &state.initialized)
            .field("is_dirty", &state.is_dirty)
            .finish_non_exhaustive()
    }
}

impl PersistentCollection {
    pub(crate) fn of_kind(
        class: &'static str,
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        locale: Option<&str>,
        kind: Kind,
    ) -> Arc<Self> {
        Arc::new(Self {
            class,
            dm: Arc::downgrade(dm),
            document: Arc::downgrade(document),
            state: Mutex::new(State {
                collection: None,
                is_dirty: false,
                initialized: Initialized::None,
                locale: locale.map(str::to_owned),
                kind,
            }),
        })
    }

    /// The state. Nothing that can come back to this collection may run
    /// while it is locked.
    pub(crate) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().ignore_poison()
    }

    pub(crate) fn dm(&self) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
        upgrade(&self.dm)
    }

    /// The document that the collection belongs to.
    pub(crate) fn document(&self) -> Result<Object, Thrown> {
        self.document.upgrade().ok_or_else(|| {
            Thrown::new(
                "Error",
                "The document of the collection does not exist any more",
                0,
            )
        })
    }

    /// The locale of the collection, or the current one of the document.
    pub(crate) fn effective_locale(&self) -> Result<Option<String>, Thrown> {
        let locale = self.lock().locale.clone();
        match locale.filter(|locale| !locale.is_empty() && locale != "0") {
            Some(locale) => Ok(Some(locale)),
            None => self
                .dm()?
                .get_unit_of_work()
                .get_current_locale(&self.document()?, None),
        }
    }

    pub(crate) fn initialized(&self) -> Initialized {
        self.lock().initialized
    }

    /// The error for a method that this sort of collection does not have.
    pub(crate) fn no_method(&self, method: &str) -> Thrown {
        Thrown::new(
            "Error",
            format!("Call to undefined method {}::{method}()", self.class),
            0,
        )
    }

    /// Whether the collection permits no changes
    /// (`ImmutableReferrersCollection`).
    pub fn is_immutable(&self) -> bool {
        matches!(&self.lock().kind, Kind::Referrers(kind) if kind.is_immutable())
    }

    /// `$this instanceof ChildrenCollection`.
    pub fn is_children(&self) -> bool {
        matches!(&self.lock().kind, Kind::Children(_))
    }

    fn check_mutable(&self, method: &str) -> Result<(), Thrown> {
        if self.is_immutable() {
            return Err(BadMethodCallException::thrown(format!(
                "Can not call {}::{method} on immutable collection",
                self.class
            )));
        }
        Ok(())
    }

    /// The collection with the elements, after the load of them.
    pub(crate) fn loaded(&self) -> Result<CollectionRef, Thrown> {
        self.initialize()?;
        Ok(self.unwrap())
    }

    fn read<R>(&self, read: impl FnOnce(&mut ArrayCollection) -> R) -> Result<R, Thrown> {
        self.loaded()?.read(read)
    }

    /// The collection for a change, which `method` does.
    fn changing(&self, method: &str) -> Result<CollectionRef, Thrown> {
        self.check_mutable(method)?;
        let collection = self.loaded()?;
        self.set_dirty(true);
        Ok(collection)
    }

    /// `changed()`: whether the collection was changed since the last
    /// snapshot.
    pub fn changed(&self) -> bool {
        self.is_dirty()
    }

    /// `takeSnapshot()`: the current elements are those of the database.
    pub fn take_snapshot(&self) -> Result<(), Thrown> {
        let kind = self.lock().kind.clone();
        match kind {
            Kind::Children(_) => self.take_children_snapshot()?,
            Kind::ReferenceMany(kind) => {
                self.take_paths_snapshot(kind.original_paths.is_some())?;
            }
            Kind::Referrers(kind) => self.take_paths_snapshot(kind.original_paths.is_some())?,
        }
        self.set_dirty(false);
        Ok(())
    }

    /// `takeSnapshot()` of the collections that remember paths. Upstream
    /// adds the new paths behind the old ones.
    fn take_paths_snapshot(&self, has_paths: bool) -> Result<(), Thrown> {
        if !has_paths {
            return Ok(());
        }
        if !self.is_initialized() {
            *self.lock().kind.original_paths() = None;
            return Ok(());
        }
        let uow = self.dm()?.get_unit_of_work();
        let mut paths = Vec::new();
        for document in self.to_array()?.values().filter_map(Value::as_object) {
            match uow.get_document_id(document) {
                Ok(path) => paths.push(path),
                Err(error) if crate::PHPCRException::is_class_of(&error) => {}
                Err(error) => return Err(error),
            }
        }
        if let Some(known) = self.lock().kind.original_paths() {
            known.extend(paths);
        }
        Ok(())
    }

    /// `getOriginalPaths()`: the paths of the elements in the database, for
    /// references and referrers.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a collection of children.
    pub fn get_original_paths(&self) -> Result<Vec<String>, Thrown> {
        let (kind, collection) = {
            let mut state = self.lock();
            if let Some(paths) = state.kind.original_paths() {
                return Ok(paths.clone());
            }
            let collection = (state.initialized == Initialized::FromCollection)
                .then(|| state.collection.clone())
                .flatten();
            (state.kind.clone(), collection)
        };
        if matches!(kind, Kind::Children(_)) {
            return Err(self.no_method("getOriginalPaths"));
        }
        let paths = if let Some(collection) = collection {
            let uow = self.dm()?.get_unit_of_work();
            collection
                .to_array()?
                .values()
                .filter_map(Value::as_object)
                .map(|document| uow.get_document_id(document))
                .collect::<Result<_, _>>()?
        } else {
            match &kind {
                Kind::ReferenceMany(kind) => self.referenced_paths(kind)?,
                Kind::Referrers(kind) => self.referrer_paths(kind)?,
                Kind::Children(_) => Vec::new(),
            }
        };
        *self.lock().kind.original_paths() = Some(paths.clone());
        Ok(paths)
    }

    /// `unwrap()`: the collection with the elements, empty before the load.
    pub fn unwrap(&self) -> CollectionRef {
        self.lock()
            .collection
            .clone()
            .unwrap_or_else(|| CollectionRef::new(PhpArray::new()))
    }

    /// `initialize()`: loads the elements, unless that was done.
    pub fn initialize(&self) -> Result<(), Thrown> {
        if self.is_initialized() {
            return Ok(());
        }
        let kind = self.lock().kind.clone();
        let (elements, paths) = match &kind {
            Kind::Children(kind) => (self.load_children(kind)?, None),
            Kind::ReferenceMany(kind) => self.load_references(kind)?,
            Kind::Referrers(kind) => self.load_referrers(kind)?,
        };
        let mut state = self.lock();
        if let Some(paths) = paths {
            *state.kind.original_paths() = Some(paths);
        }
        let old = state.collection.replace(CollectionRef::new(elements));
        state.initialized = Initialized::FromPhpcr;
        drop(state);
        drop(old);
        Ok(())
    }

    /// `initializeFromCollection()`: takes the elements of a collection or
    /// an array as changes. `force_overwrite` ignores what the database
    /// has.
    pub(crate) fn initialize_from_collection(&self, collection: &Value, force_overwrite: bool) {
        let collection = match collection {
            Value::Array(elements) => CollectionRef::new(elements.clone()),
            collection => {
                CollectionRef::of(collection).unwrap_or_else(|| CollectionRef::new(PhpArray::new()))
            }
        };
        let mut state = self.lock();
        state.collection = Some(collection);
        state.initialized = if force_overwrite {
            Initialized::FromCollectionForce
        } else {
            Initialized::FromCollection
        };
        state.is_dirty = true;
    }

    /// `refresh()`: loads the elements again.
    pub fn refresh(&self) -> Result<(), Thrown> {
        if matches!(&self.lock().kind, Kind::ReferenceMany(_)) {
            self.reload_references()?;
        }
        self.lock().initialized = Initialized::None;
        self.initialize()
    }

    /// `isInitialized()`.
    pub fn is_initialized(&self) -> bool {
        self.initialized() != Initialized::None
    }

    /// `isDirty()`.
    pub fn is_dirty(&self) -> bool {
        self.lock().is_dirty
    }

    /// `setDirty()`.
    pub fn set_dirty(&self, dirty: bool) {
        self.lock().is_dirty = dirty;
    }

    /// `setLocale()`: the locale of the loaded documents.
    pub fn set_locale(&self, locale: Option<&str>) {
        self.lock().locale = locale.map(str::to_owned);
    }

    /// `add()`.
    pub fn add(&self, element: impl Into<Value>) -> Result<(), Thrown> {
        self.changing("add")?.add(element)
    }

    /// `clear()`.
    pub fn clear(&self) -> Result<(), Thrown> {
        self.changing("clear")?.clear()
    }

    /// `contains()`. A collection of children does not load them for it.
    pub fn contains(&self, element: &Value) -> Result<bool, Thrown> {
        if !self.is_initialized()
            && matches!(&self.lock().kind, Kind::Children(_))
            && let Some(document) = element.as_object()
        {
            return self.contains_child(document);
        }
        self.loaded()?.contains(element)
    }

    /// `containsKey()`. A collection of children does not load them for it.
    pub fn contains_key(&self, key: impl Into<Key>) -> Result<bool, Thrown> {
        let key = key.into();
        if !self.is_initialized() && matches!(&self.lock().kind, Kind::Children(_)) {
            let key = key.to_value();
            return Ok(self
                .get_original_node_names()?
                .values()
                .any(|name| name.identical(&key)));
        }
        self.loaded()?.contains_key(key)
    }

    /// `count()`. Only a collection of referrers loads the elements for it.
    pub fn count(&self) -> Result<usize, Thrown> {
        if !self.is_initialized() {
            let kind = self.lock().kind.clone();
            match kind {
                Kind::Children(_) => return Ok(self.get_original_node_names()?.len()),
                Kind::ReferenceMany(kind) => return Ok(kind.referenced_nodes.len()),
                Kind::Referrers(_) => {}
            }
        }
        self.loaded()?.count()
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> Result<bool, Thrown> {
        self.count().map(|count| count == 0)
    }

    /// `current()`: `false` behind the last element.
    pub fn current(&self) -> Result<Value, Thrown> {
        self.read(|collection| collection.current())
    }

    /// `key()`.
    pub fn key(&self) -> Result<Option<Key>, Thrown> {
        self.read(|collection| collection.key())
    }

    /// `next()`: `false` behind the last element.
    pub fn next(&self) -> Result<Value, Thrown> {
        self.read(ArrayCollection::next)
    }

    /// `first()`: `false` for an empty collection.
    pub fn first(&self) -> Result<Value, Thrown> {
        self.read(ArrayCollection::first)
    }

    /// `last()`: `false` for an empty collection.
    pub fn last(&self) -> Result<Value, Thrown> {
        self.read(ArrayCollection::last)
    }

    /// The elements for a function of the user, which can use this
    /// collection.
    fn copy(&self) -> Result<ArrayCollection, Thrown> {
        self.read(|collection| collection.clone())
    }

    /// `exists()`.
    pub fn exists(&self, predicate: impl FnMut(&Key, &Value) -> bool) -> Result<bool, Thrown> {
        Ok(self.copy()?.exists(predicate))
    }

    /// `filter()`.
    pub fn filter(
        &self,
        predicate: impl FnMut(&Value, &Key) -> bool,
    ) -> Result<ArrayCollection, Thrown> {
        Ok(self.copy()?.filter(predicate))
    }

    /// `findFirst()`: `null` when there is none.
    pub fn find_first(&self, predicate: impl FnMut(&Key, &Value) -> bool) -> Result<Value, Thrown> {
        Ok(self.copy()?.find_first(predicate))
    }

    /// `reduce()`. Upstream leaves out the initial value, so the first call
    /// gets `null`.
    pub fn reduce(
        &self,
        func: impl FnMut(Value, &Value) -> Value,
        _initial: Value,
    ) -> Result<Value, Thrown> {
        Ok(self.copy()?.reduce(func, Value::Null))
    }

    /// `forAll()`.
    pub fn for_all(&self, predicate: impl FnMut(&Key, &Value) -> bool) -> Result<bool, Thrown> {
        Ok(self.copy()?.for_all(predicate))
    }

    /// `map()`.
    pub fn map(&self, func: impl FnMut(&Value) -> Value) -> Result<ArrayCollection, Thrown> {
        Ok(self.copy()?.map(func))
    }

    /// `partition()`.
    pub fn partition(
        &self,
        predicate: impl FnMut(&Key, &Value) -> bool,
    ) -> Result<(ArrayCollection, ArrayCollection), Thrown> {
        Ok(self.copy()?.partition(predicate))
    }

    /// `get()`: `null` when there is none.
    pub fn get(&self, key: impl Into<Key>) -> Result<Value, Thrown> {
        self.loaded()?.get(key)
    }

    /// `getKeys()`.
    pub fn get_keys(&self) -> Result<PhpArray, Thrown> {
        self.read(|collection| collection.get_keys())
    }

    /// `getValues()`.
    pub fn get_values(&self) -> Result<PhpArray, Thrown> {
        self.read(|collection| collection.get_values())
    }

    /// `indexOf()`: `None` when there is none (PHP: `false`).
    pub fn index_of(&self, element: &Value) -> Result<Option<Key>, Thrown> {
        self.read(|collection| collection.index_of(element))
    }

    /// `remove()`: the removed element or `null`.
    pub fn remove(&self, key: impl Into<Key>) -> Result<Value, Thrown> {
        self.changing("remove")?.remove(key)
    }

    /// `removeElement()`: whether the collection had the element.
    pub fn remove_element(&self, element: &Value) -> Result<bool, Thrown> {
        self.changing("removeElement")?.remove_element(element)
    }

    /// `set()`.
    pub fn set(&self, key: impl Into<Key>, value: impl Into<Value>) -> Result<(), Thrown> {
        self.changing("set")?.set(key, value)
    }

    /// `slice()`. A collection of children loads only that part.
    pub fn slice(&self, offset: i64, length: Option<i64>) -> Result<PhpArray, Thrown> {
        if !self.is_initialized() && matches!(&self.lock().kind, Kind::Children(_)) {
            return self.slice_children(offset, length);
        }
        self.loaded()?.slice(offset, length)
    }

    /// `toArray()`.
    pub fn to_array(&self) -> Result<PhpArray, Thrown> {
        self.loaded()?.to_array()
    }

    /// `$collection->$name(...$arguments)`: the methods that need not load
    /// the collection, or that change it, are its own.
    fn call(&self, call: MethodCall) -> Result<Value, Thrown> {
        Ok(match call {
            MethodCall::Add(element) => {
                self.add(element)?;
                Value::Null
            }
            MethodCall::Clear => {
                self.clear()?;
                Value::Null
            }
            MethodCall::Contains(element) => Value::Bool(self.contains(&element)?),
            MethodCall::ContainsKey(key) => Value::Bool(self.contains_key(key)?),
            MethodCall::Count => Value::Int(i64::try_from(self.count()?).unwrap_or(i64::MAX)),
            MethodCall::IsEmpty => Value::Bool(self.is_empty()?),
            MethodCall::Remove(key) => self.remove(key)?,
            MethodCall::RemoveElement(element) => Value::Bool(self.remove_element(&element)?),
            MethodCall::Set(key, value) => {
                self.set(key, value)?;
                Value::Null
            }
            MethodCall::Slice(offset, length) => Value::Array(self.slice(offset, length)?),
            read => return self.loaded()?.read(|collection| read.apply(collection))?,
        })
    }
}

impl Kind {
    /// The remembered paths of references and referrers.
    const fn original_paths(&mut self) -> &mut Option<Vec<String>> {
        match self {
            Self::Children(kind) => &mut kind.no_paths,
            Self::ReferenceMany(kind) => &mut kind.original_paths,
            Self::Referrers(kind) => &mut kind.original_paths,
        }
    }
}

impl PhpObject for PersistentCollection {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        self.class.eq_ignore_ascii_case(class)
            || INTERFACES
                .iter()
                .any(|known| known.eq_ignore_ascii_case(class))
            || (self.is_immutable() && referrers_collection::CLASS.eq_ignore_ascii_case(class))
    }

    fn methods(&self) -> Vec<String> {
        METHODS.map(str::to_owned).into()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let call = MethodCall::new(self.class, name, arguments)?;
        Some(call.and_then(|call| self.call(call)))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(
            self.count()
                .map(|count| i64::try_from(count).unwrap_or(i64::MAX)),
        )
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(self.to_array().map(|elements| pairs(&elements)))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(key_argument(self.class, "get", offset).and_then(|key| self.get(key)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(
            key_argument(self.class, "containsKey", offset)
                .and_then(|key| self.loaded()?.contains_key(key)),
        )
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(self.changing("offsetSet").and_then(|collection| {
            match optional_key(self.class, offset)? {
                Some(key) => collection.set(key, value),
                None => collection.add(value),
            }
        }))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        Some(self.changing("offsetUnset").and_then(|collection| {
            collection
                .remove(key_argument(self.class, "remove", offset)?)
                .map(drop)
        }))
    }

    fn is_stringable(&self) -> bool {
        true
    }

    /// The name of the abstract class and the hash of the object: its
    /// address, as in `spl_object_id()`.
    fn to_php_string(&self) -> Option<PhpString> {
        let address = ptr::from_ref(self).addr();
        Some(PhpString::from(format!("{CLASS}@{address:032x}")))
    }
}
