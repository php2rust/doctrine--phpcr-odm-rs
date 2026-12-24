//! PHP's operations on the documents and collections of the tests.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::date_create::date_create;
use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::object::{StdClass, is_instance};
use php2rs_compatibility_tools::value::serialize::{Classes, serialize, unserialize};
use php2rs_compatibility_tools::value::stream::{Resource, stream_get_contents};
use php2rs_compatibility_tools::value::value::spl_object_id;
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpString, Thrown, Value};
use php2rs_doctrine_phpcr_odm::PersistentCollection;
use php2rs_doctrine_phpcr_odm::collection_object::{
    ArrayCollectionObject, CollectionRef, downcast,
};
use php2rs_doctrine_phpcr_odm::mapping::Mapping;
use php2rs_doctrine_phpcr_odm::object::{self, Call, document};
use php2rs_phpcr_phpcr::{NodeInterface, OneOrMany, node_of, node_value};

use super::TestResult;
use super::assertions::object;

/// `new $class(...$arguments)`.
pub fn new(class: &str, arguments: &[Value]) -> TestResult<Value> {
    super::models::register();
    object::construct(class, arguments).map(|object| Value::Object(object as _))
}

/// `new ArrayCollection($elements)`.
pub fn array_collection(elements: impl Into<Value>) -> Value {
    ArrayCollectionObject::value(array(&elements.into()))
}

/// The array in a value.
#[track_caller]
pub fn array(value: &Value) -> PhpArray {
    value
        .as_array()
        .unwrap_or_else(|| panic!("an array: {value:?}"))
        .clone()
}

/// `new \stdClass()`.
pub fn std_class() -> Value {
    Value::Object(Arc::new(StdClass::from_array(PhpArray::new())))
}

/// `new \DateTime($text)`.
pub fn date_time(text: &str) -> TestResult<Value> {
    let date = date_create(text.as_bytes(), None).unwrap().unwrap();
    Ok(DateTime::object(date))
}

/// `(new \DateTime())->add(new \DateInterval('PT1S'))`.
pub fn in_one_second() -> Value {
    let now = DateTimeImmutable::now(date_default_timezone_get()).timestamp();
    DateTime::object(DateTimeImmutable::from_timestamp(
        now + 1,
        0,
        date_default_timezone_get(),
    ))
}

/// `$date->getTimestamp()`.
#[track_caller]
pub fn timestamp(date: &Value) -> i64 {
    let date = object(date);
    let date = date.downcast_ref::<DateTime>().expect("a DateTime");
    date.get().timestamp()
}

/// `stream_get_contents($stream)`.
#[track_caller]
pub fn stream_contents(stream: OneOrMany<Resource>) -> String {
    let OneOrMany::One(stream) = stream else {
        panic!("one stream");
    };
    let content = stream_get_contents(&stream, None, -1).unwrap().unwrap();
    content.to_string_lossy().into_owned()
}

/// `array_map('strval', $values)`.
pub fn texts(values: &Value) -> TestResult<Vec<String>> {
    Ok(entries(values)?
        .iter()
        .map(|(_, value)| text(value))
        .collect())
}

/// `get_class($object)`.
#[track_caller]
pub fn class_of(value: &Value) -> String {
    object(value).class().to_owned()
}

/// `reset($values)`.
pub fn first(values: &Value) -> TestResult<Value> {
    Ok(entries(values)?
        .first()
        .map_or(Value::Bool(false), |(_, value)| value.clone()))
}

/// `end($values)`.
pub fn last(values: &Value) -> TestResult<Value> {
    Ok(entries(values)?
        .last()
        .map_or(Value::Bool(false), |(_, value)| value.clone()))
}

/// `$value + 1`, for `null` too.
pub fn increment(value: &Value) -> Value {
    match value {
        Value::Int(value) => Value::Int(value + 1),
        Value::Null => Value::Int(1),
        other => panic!("a number: {other:?}"),
    }
}

/// `serialize($value)`.
pub fn serialized(value: &Value) -> String {
    serialize(value).to_string_lossy().into_owned()
}

/// `unserialize($text)`: arrays and scalars.
pub fn unserialized(value: &Value) -> Value {
    let (classes, constants) = (Classes::new(), Registry::empty());
    unserialize(text(value).as_bytes(), &classes, &constants).expect("serialized data")
}

/// `[$a, $b]`.
pub fn list<T: ToValue>(values: impl IntoIterator<Item = T>) -> Value {
    Value::Array(PhpArray::list(values.into_iter().map(ToValue::to_value)))
}

/// `['a' => $a, 'b' => $b]`.
pub fn map<K: Into<Key>, const N: usize>(values: [(K, Value); N]) -> Value {
    Value::Array(
        values
            .into_iter()
            .map(|(key, value)| (key.into(), value))
            .collect(),
    )
}

/// `$value` as text.
#[track_caller]
pub fn text(value: &Value) -> String {
    value
        .to_php_string_or_stringable()
        .unwrap_or_else(|| panic!("a text: {value:?}"))
        .to_string_lossy()
        .into_owned()
}

/// The node behind a value.
#[track_caller]
pub fn node(value: &Value) -> Arc<dyn NodeInterface> {
    Arc::clone(node_of(value).unwrap_or_else(|| panic!("a node: {value:?}")))
}

/// A list of nodes, or one node, as a value.
pub fn nodes(nodes: OneOrMany<Arc<dyn NodeInterface>>) -> Value {
    one_or_many(nodes.map(node_value))
}

/// One value, or a list of values.
pub fn one_or_many<T: ToValue>(values: OneOrMany<T>) -> Value {
    match values {
        OneOrMany::One(value) => value.to_value(),
        OneOrMany::Many(values) => list(values),
    }
}

/// `count($value)`.
pub fn count(value: &Value) -> TestResult<usize> {
    CollectionRef::of(value).map_or_else(
        || entries(value).map(|entries| entries.len()),
        |collection| collection.count(),
    )
}

/// `foreach ($value as $key => $item)`.
pub fn entries(value: &Value) -> TestResult<Vec<(Value, Value)>> {
    let array = match value {
        Value::Array(array) => array.clone(),
        Value::Object(_) => CollectionRef::of(value)
            .unwrap_or_else(|| panic!("a collection: {value:?}"))
            .to_array()?,
        other => panic!("not countable: {other:?}"),
    };
    Ok(array
        .iter()
        .map(|(key, value)| (Value::from(key.clone()), value.clone()))
        .collect())
}

/// `array_keys($value)`, also for a collection.
pub fn keys(value: &Value) -> TestResult<Value> {
    Ok(list(entries(value)?.into_iter().map(|(key, _)| key)))
}

/// `spl_object_hash($object)`.
#[track_caller]
pub fn spl_object_hash(value: &Value) -> i64 {
    spl_object_id(&object(value))
}

fn undefined(class: &str, method: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Call to undefined method {class}::{method}()"),
        0,
    )
}

/// What the helpers of the tests take as a PHP value.
pub trait ToValue {
    /// As a value.
    fn to_value(self) -> Value;
}

macro_rules! to_value {
    ($($type:ty),*) => {
        $(
            impl ToValue for $type {
                fn to_value(self) -> Value {
                    Value::from(self)
                }
            }
        )*
    };
}
to_value!(Value, &str, String, PhpString, i64, bool, f64, PhpArray);

impl ToValue for i32 {
    fn to_value(self) -> Value {
        Value::Int(i64::from(self))
    }
}

impl ToValue for &Value {
    fn to_value(self) -> Value {
        self.clone()
    }
}

impl ToValue for &String {
    fn to_value(self) -> Value {
        Value::from(self.as_str())
    }
}

impl ToValue for &Option<String> {
    fn to_value(self) -> Value {
        self.as_deref().map_or(Value::Null, Value::from)
    }
}

impl ToValue for &[String] {
    fn to_value(self) -> Value {
        list(self.iter().map(String::as_str))
    }
}

impl ToValue for &Vec<String> {
    fn to_value(self) -> Value {
        list(self.iter().map(String::as_str))
    }
}

impl ToValue for Vec<String> {
    fn to_value(self) -> Value {
        list(self)
    }
}

impl ToValue for &Mapping {
    fn to_value(self) -> Value {
        Value::from(self.clone())
    }
}

impl ToValue for usize {
    fn to_value(self) -> Value {
        Value::Int(i64::try_from(self).expect("a small number"))
    }
}

impl ToValue for &Arc<dyn NodeInterface> {
    fn to_value(self) -> Value {
        node_value(Arc::clone(self))
    }
}

impl ToValue for Arc<dyn NodeInterface> {
    fn to_value(self) -> Value {
        node_value(self)
    }
}

/// `$array[$key] = $value`.
pub fn set_key(array: &mut Value, key: impl Into<Key>, value: impl ToValue) {
    let mut values = array.as_array().cloned().unwrap_or_default();
    values.insert(key.into(), value.to_value());
    *array = Value::Array(values);
}

/// `$array[] = $value`.
pub fn push_to(array: &mut Value, value: impl ToValue) {
    let mut values = array.as_array().cloned().unwrap_or_default();
    values.push(value.to_value()).unwrap();
    *array = Value::Array(values);
}

/// `unset($array[$key])`.
pub fn unset_key(array: &mut Value, key: impl Into<Key>) {
    let mut values = array.as_array().cloned().unwrap_or_default();
    values.remove(&key.into());
    *array = Value::Array(values);
}

/// The operations on a value.
pub trait Php {
    /// `$this->$name`.
    fn read(&self, name: &str) -> TestResult<Value>;
    /// `$this->$name = $value`.
    fn assign(&self, name: &str, value: impl ToValue) -> TestResult;
    /// `$this->$name[] = $value`.
    fn push(&self, name: &str, value: impl ToValue) -> TestResult;
    /// `$this->$name[$key] = $value`.
    fn put(&self, name: &str, key: impl Into<Key>, value: impl ToValue) -> TestResult;
    /// `unset($this->$name[$key])`.
    fn unset(&self, name: &str, key: impl Into<Key>) -> TestResult;
    /// `$this->$method(...$arguments)`.
    fn invoke(&self, method: &str, arguments: &[Value]) -> TestResult<Value>;
    /// `$this[$key]`.
    fn at(&self, key: impl Into<Key>) -> TestResult<Value>;
    /// `array_key_exists($key, $this)`.
    fn has_key(&self, key: impl Into<Key>) -> TestResult<bool>;
    /// `$this instanceof $class`.
    fn is_instance_of(&self, class: &str) -> bool;
}

/// Changes the array or collection in a property.
fn change(
    owner: &Value,
    name: &str,
    collection: impl FnOnce(&CollectionRef) -> TestResult,
    array: impl FnOnce(&mut PhpArray),
) -> TestResult {
    let current = owner.read(name)?;
    if let Some(found) = CollectionRef::of(&current) {
        return collection(&found);
    }
    let mut values = current.as_array().cloned().unwrap_or_default();
    array(&mut values);
    owner.assign(name, Value::Array(values))
}

impl Php for Value {
    #[track_caller]
    fn read(&self, name: &str) -> TestResult<Self> {
        let object = object(self);
        document(&object).map_or_else(
            || {
                Ok(object
                    .properties()
                    .get(&Key::from(name))
                    .cloned()
                    .unwrap_or(Self::Null))
            },
            |document| document.read(name),
        )
    }

    #[track_caller]
    fn assign(&self, name: &str, value: impl ToValue) -> TestResult {
        let object = object(self);
        if let Some(document) = document(&object) {
            return document.assign(name, value.to_value());
        }
        let store = object.property_store().expect("an object with properties");
        store.set(name, value.to_value());
        Ok(())
    }

    fn push(&self, name: &str, value: impl ToValue) -> TestResult {
        let value = value.to_value();
        let copy = value.clone();
        change(
            self,
            name,
            |found| found.add(value),
            |array| {
                array.push(copy).unwrap();
            },
        )
    }

    fn put(&self, name: &str, key: impl Into<Key>, value: impl ToValue) -> TestResult {
        let (key, value) = (key.into(), value.to_value());
        let copy = (key.clone(), value.clone());
        change(
            self,
            name,
            |found| found.set(key, value),
            |array| {
                array.insert(copy.0, copy.1);
            },
        )
    }

    fn unset(&self, name: &str, key: impl Into<Key>) -> TestResult {
        let key = key.into();
        let copy = key.clone();
        change(
            self,
            name,
            |found| found.remove(key).map(drop),
            |array| {
                array.remove(&copy);
            },
        )
    }

    #[track_caller]
    fn invoke(&self, method: &str, arguments: &[Self]) -> TestResult<Self> {
        let object = object(self);
        if document(&object).is_none()
            && let Some(collection) = CollectionRef::of(self)
        {
            return collection_method(self, &collection, method, arguments);
        }
        object::invoke(&object, method, Call::with(arguments))
    }

    fn at(&self, key: impl Into<Key>) -> TestResult<Self> {
        let key = key.into();
        match self {
            Self::Array(array) => Ok(array.get(&key).cloned().unwrap_or(Self::Null)),
            _ => CollectionRef::of(self)
                .unwrap_or_else(|| panic!("a collection: {self:?}"))
                .get(key),
        }
    }

    fn has_key(&self, key: impl Into<Key>) -> TestResult<bool> {
        let key = key.into();
        match self {
            Self::Array(array) => Ok(array.contains_key(&key)),
            _ => CollectionRef::of(self)
                .unwrap_or_else(|| panic!("a collection: {self:?}"))
                .contains_key(key),
        }
    }

    fn is_instance_of(&self, class: &str) -> bool {
        super::models::register();
        self.as_object()
            .is_some_and(|object| is_instance(&**object, class))
    }
}

/// The key that a value gives.
#[track_caller]
pub fn to_key(value: &Value) -> Key {
    Key::from_value(value).expect("a key")
}

/// The [`PersistentCollection`] behind a value.
#[track_caller]
pub fn persistent(value: &Value) -> Arc<PersistentCollection> {
    downcast(&object(value)).unwrap_or_else(|| panic!("a persistent collection: {value:?}"))
}

fn collection_method(
    this: &Value,
    collection: &CollectionRef,
    method: &str,
    arguments: &[Value],
) -> TestResult<Value> {
    let argument = |index: usize| arguments.get(index).cloned().unwrap_or(Value::Null);
    let int = |index: usize| match argument(index) {
        Value::Int(value) => Some(value),
        _ => None,
    };
    Ok(match method {
        "add" => {
            collection.add(argument(0))?;
            Value::Bool(true)
        }
        "set" => {
            collection.set(to_key(&argument(0)), argument(1))?;
            Value::Null
        }
        "get" => collection.get(to_key(&argument(0)))?,
        "remove" => collection.remove(to_key(&argument(0)))?,
        "removeElement" => Value::Bool(collection.remove_element(&argument(0))?),
        "clear" => {
            collection.clear()?;
            Value::Null
        }
        "contains" => Value::Bool(collection.contains(&argument(0))?),
        "containsKey" => Value::Bool(collection.contains_key(to_key(&argument(0)))?),
        "toArray" => Value::Array(collection.to_array()?),
        "getKeys" => keys(this)?,
        "getValues" => list(collection.to_array()?.values().cloned()),
        "count" => Value::Int(i64::try_from(collection.count()?).unwrap()),
        "isEmpty" => Value::Bool(collection.is_empty()?),
        "first" => collection.first()?,
        "last" => collection.last()?,
        "slice" => Value::Array(collection.slice(int(0).unwrap(), int(1))?),
        "key" => persistent(this).key()?.map_or(Value::Null, Value::from),
        "current" => match downcast::<ArrayCollectionObject>(&object(this)) {
            Some(collection) => collection.lock().current(),
            None => persistent(this).current()?,
        },
        "sliceByChildName" => {
            Value::Array(persistent(this).slice_by_child_name(&text(&argument(0)), int(1))?)
        }
        "next" => persistent(this).next()?,
        "isInitialized" => Value::Bool(persistent(this).is_initialized()),
        "isDirty" => Value::Bool(persistent(this).is_dirty()),
        "refresh" => persistent(this).refresh().map(|()| Value::Null)?,
        "initialize" => persistent(this).initialize().map(|()| Value::Null)?,
        "takeSnapshot" => persistent(this).take_snapshot().map(|()| Value::Null)?,
        "unwrap" => persistent(this).unwrap().to_value(),
        _ => return Err(undefined(object(this).class(), method)),
    })
}
