//! An `ArrayCollection` as a PHP object that a document's property holds
//! (`$this->children = new ArrayCollection()`): the object of the collections
//! crate.
//!
//! [`CollectionRef`] is a property value that is either such an object or a
//! [`PersistentCollection`], with the methods that documents and the ODM
//! call on it.
//!
//! Upstream: none

use std::mem;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_collections::ArrayCollection;
pub use php2rs_doctrine_collections::object::{ARRAY_COLLECTION, ArrayCollectionObject, downcast};

use crate::persistent_collection::PersistentCollection;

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
