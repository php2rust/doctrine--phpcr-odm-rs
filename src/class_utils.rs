//! The class names of proxies (`Doctrine\Common\Util\ClassUtils`).
//!
//! doctrine/common is not a port of its own; the ODM uses this class and
//! the proxies of it (see [`crate::proxy`]).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_doctrine_persistence::php_reflection::{ReflectionClass, ReflectionProperty};
use php2rs_doctrine_persistence::proxy::MARKER;

/// `ClassUtils::getRealClass()`: the class behind the name of a proxy
/// class.
pub fn get_real_class(class_name: &str) -> &str {
    let marker = format!("\\{MARKER}\\");
    class_name
        .rfind(&marker)
        .and_then(|position| class_name.get(position + marker.len()..))
        .unwrap_or(class_name)
}

/// `ClassUtils::getClass()`: the class of an object, the real one for a
/// proxy.
pub fn get_class(object: &Object) -> String {
    get_real_class(object.class()).to_owned()
}

/// `ClassUtils::newReflectionObject()`.
pub fn new_reflection_object(object: &Object) -> Result<ReflectionClass, Thrown> {
    ReflectionClass::new(&get_class(object))
}

/// `ClassUtils::generateProxyClassName()`.
pub fn generate_proxy_class_name(class_name: &str, proxy_namespace: &str) -> String {
    format!(
        "{}\\{MARKER}\\{}",
        proxy_namespace.trim_end_matches('\\'),
        class_name.trim_start_matches('\\')
    )
}

/// `ReflectionClass::getProperties()`: the properties of the class, then
/// those of its parents that are not private.
pub(crate) fn get_properties(class: &ReflectionClass) -> Result<Vec<ReflectionProperty>, Thrown> {
    let mut properties: Vec<ReflectionProperty> = Vec::new();
    let mut current = Some(class.clone());
    while let Some(declaring) = current {
        let is_own = declaring.get_name() == class.get_name();
        for property in declaring.info().properties() {
            let name = property.name();
            if properties.iter().any(|known| known.get_name() == name) {
                continue;
            }
            let property = declaring.get_property(name)?;
            if is_own || !property.is_private() {
                properties.push(property);
            }
        }
        current = declaring.get_parent_class();
    }
    Ok(properties)
}
