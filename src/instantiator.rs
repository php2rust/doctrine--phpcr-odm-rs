//! `(new Instantiator())->instantiate($class)`: an object without a call of
//! its constructor.
//!
//! doctrine/instantiator is not a port of its own: its clones and its
//! serialization trick are not needed here, its exceptions are.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_doctrine_persistence::php_reflection::{self, ReflectionClass};

use crate::class_table;
use crate::object::DocumentObject;

/// `Doctrine\Instantiator\Exception\InvalidArgumentException`.
pub const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\Instantiator\\Exception\\InvalidArgumentException";

/// `Instantiator::instantiate()`.
///
/// # Errors
///
/// The instantiator's `InvalidArgumentException` for a class that does not
/// exist, an interface, a trait, an enum or an abstract class.
pub fn instantiate(class_name: &str) -> Result<Object, Thrown> {
    class_table::register();
    let error = |message: String| Err(Thrown::new(INVALID_ARGUMENT_EXCEPTION, message, 0));
    if php_reflection::interface_exists(class_name) {
        return error(format!(
            "The provided type \"{class_name}\" is an interface, and cannot be instantiated"
        ));
    }
    if php_reflection::trait_exists(class_name) {
        return error(format!(
            "The provided type \"{class_name}\" is a trait, and cannot be instantiated"
        ));
    }
    if php_reflection::enum_exists(class_name) {
        return error(format!(
            "The provided class \"{class_name}\" is an enum, and cannot be instantiated"
        ));
    }
    if php_reflection::class_exists(class_name) && ReflectionClass::new(class_name)?.is_abstract() {
        return error(format!(
            "The provided class \"{class_name}\" is abstract, and cannot be instantiated"
        ));
    }
    DocumentObject::object(class_name).map_or_else(
        || {
            error(format!(
                "The provided class \"{class_name}\" does not exist"
            ))
        },
        Ok,
    )
}
