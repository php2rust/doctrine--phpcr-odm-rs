//! The mapping of one property.
//!
//! Upstream keeps it as an array. Which keys exist, and with which types,
//! depends on the driver and is visible in the metadata, so [`Mapping`]
//! keeps the array too and adds the reads that the ODM does.
//!
//! Upstream: none

use std::fmt;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, ops};

/// The mapping of one property.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mapping(PhpArray);

impl Mapping {
    /// An empty mapping.
    pub fn new() -> Self {
        Self::default()
    }

    /// The array.
    pub const fn as_array(&self) -> &PhpArray {
        &self.0
    }

    /// `$mapping[$key] ?? null`.
    pub fn get(&self, key: &str) -> Value {
        self.0.get(&Key::from(key)).cloned().unwrap_or(Value::Null)
    }

    /// `array_key_exists($key, $mapping)`.
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(&Key::from(key))
    }

    /// `!empty($mapping[$key])`.
    pub fn is_truthy(&self, key: &str) -> bool {
        self.0.get(&Key::from(key)).is_some_and(Value::is_truthy)
    }

    /// The text at `key`; `None` for `null` and a missing key.
    pub fn text(&self, key: &str) -> Option<String> {
        match self.0.get(&Key::from(key)) {
            None | Some(Value::Null) => None,
            Some(value) => value
                .to_php_string()
                .map(|text| text.to_string_lossy().into_owned()),
        }
    }

    /// The text at `key`, empty for `null` and a missing key.
    pub fn string(&self, key: &str) -> String {
        self.text(key).unwrap_or_default()
    }

    /// The integer at `key`, 0 for a missing key.
    pub fn int(&self, key: &str) -> i64 {
        self.0.get(&Key::from(key)).map_or(0, ops::to_int)
    }

    /// `$mapping['fieldName']`.
    pub fn field_name(&self) -> String {
        self.string("fieldName")
    }

    /// `$mapping['property']`.
    pub fn property(&self) -> String {
        self.string("property")
    }

    /// `$mapping['type'] === $type` for a type with a name.
    pub fn is_type(&self, r#type: &str) -> bool {
        matches!(self.0.get(&Key::from("type")), Some(Value::String(text)) if *text == *r#type)
    }

    /// `$mapping['type'] === $type` for `ClassMetadata::MANY_TO_ONE` and
    /// `MANY_TO_MANY`.
    pub fn is_association(&self, r#type: i64) -> bool {
        matches!(self.0.get(&Key::from("type")), Some(Value::Int(known)) if *known == r#type)
    }

    /// `$mapping['cascade'] & $cascade`.
    pub fn cascades(&self, cascade: i64) -> bool {
        self.int("cascade") & cascade != 0
    }

    /// `$mapping[$key] = $value`.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) {
        self.0.insert(key, value.into());
    }

    /// [`set`](Self::set), for a chain of calls.
    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Self {
        self.set(key, value);
        self
    }

    /// `unset($mapping[$key])`.
    pub fn unset(&mut self, key: &str) {
        self.0.remove(&Key::from(key));
    }

    /// `$mapping = array_merge($mapping, $other)`.
    pub fn merge(&mut self, other: &PhpArray) {
        self.0 = PhpArray::merge(&[&self.0, other]);
    }
}

impl From<PhpArray> for Mapping {
    fn from(array: PhpArray) -> Self {
        Self(array)
    }
}

impl From<Mapping> for PhpArray {
    fn from(mapping: Mapping) -> Self {
        mapping.0
    }
}

impl From<Mapping> for Value {
    fn from(mapping: Mapping) -> Self {
        Self::Array(mapping.0)
    }
}

impl<const N: usize> From<[(&str, Value); N]> for Mapping {
    fn from(pairs: [(&str, Value); N]) -> Self {
        Self(pairs.into_iter().collect())
    }
}

impl fmt::Display for Mapping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.field_name())
    }
}
