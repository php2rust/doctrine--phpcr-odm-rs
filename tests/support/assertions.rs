//! The assertions of PHPUnit on PHP values.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_doctrine_phpcr_odm::phpcr_exception_interface::is_phpcr_exception;
use php2rs_phpcr_phpcr::exception;

use super::TestResult;
use super::php::{Php, ToValue, count, entries};

/// `assertEquals()`: scalars and arrays by `==`, objects by their classes
/// and properties.
#[track_caller]
pub fn assert_equals(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        equals(&expected, &actual, &mut Vec::new()),
        "{actual:?} matches expected {expected:?}"
    );
}

/// `assertNotEquals()`.
#[track_caller]
pub fn assert_not_equals(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        !equals(&expected, &actual, &mut Vec::new()),
        "{actual:?} is not equal to {expected:?}"
    );
}

fn equals(expected: &Value, actual: &Value, seen: &mut Vec<(i64, i64)>) -> bool {
    use php2rs_compatibility_tools::value::value::spl_object_id;
    match (expected, actual) {
        (Value::Object(a), Value::Object(b)) => {
            let ids = (spl_object_id(a), spl_object_id(b));
            if ids.0 == ids.1 || seen.contains(&ids) {
                return true;
            }
            seen.push(ids);
            if a.instance_of("DateTimeInterface") && b.instance_of("DateTimeInterface") {
                return loose_equals(expected, actual);
            }
            a.class() == b.class()
                && equals(
                    &Value::Array(a.properties()),
                    &Value::Array(b.properties()),
                    seen,
                )
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| equals(value, other, seen)))
        }
        _ => loose_equals(expected, actual),
    }
}

/// `assertSame()`.
#[track_caller]
pub fn assert_same(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        expected.identical(&actual),
        "{actual:?} is identical to {expected:?}"
    );
}

/// `assertNotSame()`.
#[track_caller]
pub fn assert_not_same(expected: impl ToValue, actual: impl ToValue) {
    let (expected, actual) = (expected.to_value(), actual.to_value());
    assert!(
        !expected.identical(&actual),
        "{actual:?} is not identical to {expected:?}"
    );
}

/// `assertInstanceOf()`.
#[track_caller]
pub fn assert_instance_of(class: &str, actual: impl ToValue) {
    let actual = actual.to_value();
    assert!(
        actual.is_instance_of(class),
        "{actual:?} is an instance of {class}"
    );
}

/// `assertCount()`.
#[track_caller]
pub fn assert_count(expected: usize, actual: impl ToValue) -> TestResult {
    let count = count(&actual.to_value())?;
    assert_eq!(count, expected, "the actual size matches the expected size");
    Ok(())
}

/// `assertContains()`: with `===`.
#[track_caller]
pub fn assert_contains(needle: impl ToValue, haystack: impl ToValue) -> TestResult {
    let (needle, haystack) = (needle.to_value(), haystack.to_value());
    let is_in = entries(&haystack)?
        .iter()
        .any(|(_, value)| value.identical(&needle));
    assert!(is_in, "{haystack:?} contains {needle:?}");
    Ok(())
}

/// `assertObjectHasProperty()` (`has` is `true`) or
/// `assertObjectNotHasProperty()`.
#[track_caller]
pub fn assert_object_has_property(name: &str, object: &Value, has: bool) {
    let object = object.as_object().expect("an object");
    let is_declared = php_reflection::ReflectionClass::new(object.class())
        .is_ok_and(|class| class.has_property(name));
    let is_dynamic = object
        .property_store()
        .is_some_and(|properties| properties.contains(name));
    assert_eq!(is_declared || is_dynamic, has, "property ${name}");
}

/// Whether the exception is one of the class.
pub fn is_a(thrown: &Thrown, class: &str) -> bool {
    is_phpcr_exception(thrown);
    php_reflection::is_a(&thrown.class, class) || exception::is_a(&thrown.class, class)
}

/// `expectException()`, and `expectExceptionMessage()` (a part of the
/// message), for the code that follows them in the test.
#[track_caller]
pub fn expect_exception(
    class: &str,
    message: Option<&str>,
    code: impl FnOnce() -> TestResult,
) -> TestResult {
    let thrown = code().expect_err(class);
    assert!(is_a(&thrown, class), "{thrown:?} is a {class}");
    if let Some(message) = message {
        let actual = thrown.message.to_string_lossy();
        assert!(actual.contains(message), "{actual:?} contains {message:?}");
    }
    Ok(())
}

/// The object behind a value.
#[track_caller]
pub fn object(value: &Value) -> Object {
    value
        .as_object()
        .unwrap_or_else(|| panic!("an object: {value:?}"))
        .clone()
}
