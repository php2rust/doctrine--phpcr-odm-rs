//! An `ArrayCollection` as a PHP object that a document's property holds
//! (`$this->children = new ArrayCollection()`): collections'
//! `ArrayCollection` behind a lock, shared like PHP's object.
//!
//! [`CollectionRef`] is a property value that is either such an object or a
//! [`PersistentCollection`], with the methods that documents and the ODM
//! call on it.
//!
//! Upstream: none

use std::any::Any;
use std::mem;
use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::ArrayCollection;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::persistent_collection::PersistentCollection;

/// `Doctrine\Common\Collections\ArrayCollection`.
pub const ARRAY_COLLECTION: &str = "Doctrine\\Common\\Collections\\ArrayCollection";

const COLLECTION_INTERFACES: [&str; 8] = [
    ARRAY_COLLECTION,
    "Doctrine\\Common\\Collections\\Collection",
    "Doctrine\\Common\\Collections\\ReadableCollection",
    "Doctrine\\Common\\Collections\\Selectable",
    "ArrayAccess",
    "Countable",
    "IteratorAggregate",
    "Traversable",
];

/// A `new ArrayCollection($elements)` object.
#[derive(Debug, Default)]
pub struct ArrayCollectionObject {
    inner: Mutex<ArrayCollection>,
}

impl ArrayCollectionObject {
    /// `new ArrayCollection($elements)`.
    pub fn new(elements: PhpArray) -> Arc<Self> {
        Arc::new(Self {
            inner: Mutex::new(ArrayCollection::new(elements)),
        })
    }

    /// `new ArrayCollection($elements)` as a property value.
    pub fn value(elements: PhpArray) -> Value {
        Value::Object(Self::new(elements))
    }

    /// The collection, locked.
    pub fn lock(&self) -> MutexGuard<'_, ArrayCollection> {
        self.inner.lock().ignore_poison()
    }
}

/// `$object instanceof T`, as the shared object.
pub fn downcast<T: PhpObject>(object: &Object) -> Option<Arc<T>> {
    let any: Arc<dyn Any + Send + Sync> = Arc::clone(object) as _;
    any.downcast::<T>().ok()
}

impl PhpObject for ArrayCollectionObject {
    fn class(&self) -> &str {
        ARRAY_COLLECTION
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        COLLECTION_INTERFACES
            .iter()
            .any(|known| known.eq_ignore_ascii_case(class))
    }

    fn php_count(&self) -> Option<Result<i64, Thrown>> {
        Some(Ok(i64::try_from(self.lock().count()).unwrap_or(i64::MAX)))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        Some(Ok(pairs(&self.lock().to_array())))
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(key_argument(offset).map(|key| self.lock().offset_get(&key)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(key_argument(offset).map(|key| self.lock().offset_exists(&key)))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        Some(optional_key(offset).and_then(|key| self.lock().offset_set(key, value)))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        Some(key_argument(offset).map(|key| self.lock().offset_unset(&key)))
    }
}

/// A collection's elements, as `foreach` gives them.
pub(crate) fn pairs(elements: &PhpArray) -> Vec<(Value, Value)> {
    elements
        .iter()
        .map(|(key, value)| (key.to_value(), value.clone()))
        .collect()
}

/// The key of an `ArrayAccess` method: PHP's `TypeError` for a value that is
/// not an integer or a string.
pub(crate) fn key_argument(offset: &Value) -> Result<Key, Thrown> {
    match offset {
        Value::Int(index) => Ok(Key::Int(*index)),
        Value::String(name) => Ok(Key::from(name.clone())),
        _ => Err(Thrown::new(
            "TypeError",
            format!(
                "Argument #1 ($key) must be of type string|int, {} given",
                offset.debug_type()
            ),
            0,
        )),
    }
}

/// The key of `offsetSet()`: `None` for `$collection[] = $value`.
pub(crate) fn optional_key(offset: Option<&Value>) -> Result<Option<Key>, Thrown> {
    match offset {
        None | Some(Value::Null) => Ok(None),
        Some(offset) => key_argument(offset).map(Some),
    }
}

/// `$value instanceof Collection`.
#[derive(Debug, Clone)]
pub enum CollectionRef {
    /// An `ArrayCollection`.
    Array(Arc<ArrayCollectionObject>),
    /// A collection of the ODM.
    Persistent(Arc<PersistentCollection>),
}

impl CollectionRef {
    /// `new ArrayCollection($elements)`.
    pub fn new(elements: PhpArray) -> Self {
        Self::Array(ArrayCollectionObject::new(elements))
    }

    /// The collection behind a property value (`None` for `null` and other
    /// values).
    pub fn of(value: &Value) -> Option<Self> {
        let object = value.as_object()?;
        if let Some(collection) = downcast::<ArrayCollectionObject>(object) {
            return Some(Self::Array(collection));
        }
        downcast::<PersistentCollection>(object).map(Self::Persistent)
    }

    /// The collection as a property value.
    pub fn to_value(&self) -> Value {
        Value::Object(match self {
            Self::Array(collection) => Arc::clone(collection) as Object,
            Self::Persistent(collection) => Arc::clone(collection) as Object,
        })
    }

    /// Reads the loaded collection. `read` must not run code of a user: the
    /// collection is locked.
    pub(crate) fn read<R>(
        &self,
        read: impl FnOnce(&mut ArrayCollection) -> R,
    ) -> Result<R, Thrown> {
        match self {
            Self::Array(collection) => Ok(read(&mut collection.lock())),
            Self::Persistent(collection) => collection.loaded()?.read(read),
        }
    }

    /// `add()`.
    pub fn add(&self, element: impl Into<Value>) -> Result<(), Thrown> {
        match self {
            Self::Array(collection) => collection.lock().add(element.into()),
            Self::Persistent(collection) => collection.add(element),
        }
    }

    /// `set()`.
    pub fn set(&self, key: impl Into<Key>, value: impl Into<Value>) -> Result<(), Thrown> {
        match self {
            Self::Array(collection) => {
                collection.lock().set(key, value.into());
                Ok(())
            }
            Self::Persistent(collection) => collection.set(key, value),
        }
    }

    /// `remove()`: the removed element or `null`.
    pub fn remove(&self, key: impl Into<Key>) -> Result<Value, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().remove(&key.into())),
            Self::Persistent(collection) => collection.remove(key),
        }
    }

    /// `removeElement()`.
    pub fn remove_element(&self, element: &Value) -> Result<bool, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().remove_element(element)),
            Self::Persistent(collection) => collection.remove_element(element),
        }
    }

    /// `clear()`.
    pub fn clear(&self) -> Result<(), Thrown> {
        match self {
            Self::Array(collection) => {
                let old = mem::take(&mut *collection.lock());
                drop(old);
                Ok(())
            }
            Self::Persistent(collection) => collection.clear(),
        }
    }

    /// `toArray()`.
    pub fn to_array(&self) -> Result<PhpArray, Thrown> {
        self.read(|collection| collection.to_array())
    }

    /// `count()`.
    pub fn count(&self) -> Result<usize, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().count()),
            Self::Persistent(collection) => collection.count(),
        }
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> Result<bool, Thrown> {
        self.count().map(|count| count == 0)
    }

    /// `contains()`.
    pub fn contains(&self, element: &Value) -> Result<bool, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().contains(element)),
            Self::Persistent(collection) => collection.contains(element),
        }
    }

    /// `containsKey()`.
    pub fn contains_key(&self, key: impl Into<Key>) -> Result<bool, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().contains_key(&key.into())),
            Self::Persistent(collection) => collection.contains_key(key),
        }
    }

    /// `get()`: the element or `null`.
    pub fn get(&self, key: impl Into<Key>) -> Result<Value, Thrown> {
        let key = key.into();
        self.read(|collection| collection.get(&key))
    }

    /// `first()`: `false` when the collection is empty.
    pub fn first(&self) -> Result<Value, Thrown> {
        self.read(ArrayCollection::first)
    }

    /// `last()`: `false` when the collection is empty.
    pub fn last(&self) -> Result<Value, Thrown> {
        self.read(ArrayCollection::last)
    }

    /// `slice()`.
    pub fn slice(&self, offset: i64, length: Option<i64>) -> Result<PhpArray, Thrown> {
        match self {
            Self::Array(collection) => Ok(collection.lock().slice(offset, length)),
            Self::Persistent(collection) => collection.slice(offset, length),
        }
    }
}

/// `$value->…()` for a value that must be a collection.
///
/// # Errors
///
/// PHP's `Error` for another value.
pub fn collection(value: &Value) -> Result<CollectionRef, Thrown> {
    CollectionRef::of(value).ok_or_else(|| {
        Thrown::new(
            "Error",
            format!("Call to a member function on {}", value.debug_type()),
            0,
        )
    })
}
