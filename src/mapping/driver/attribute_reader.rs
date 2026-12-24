//! Reads the mapping attributes of a class, a property or a method.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/Driver/AttributeReader.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::php_reflection::{ReflectionClass, ReflectionProperty};

use crate::mapping::attributes::{self, AttributeClass, MappingAttribute};

/// The attributes, one of each class, in the order of their declaration.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AttributeSet(Vec<MappingAttribute>);

impl AttributeSet {
    /// `$attributes[$class] ?? null`.
    pub fn get<T: AttributeClass>(&self) -> Option<&T> {
        self.0.iter().find_map(T::from_attribute)
    }

    /// `foreach ($attributes as $attribute)`.
    pub fn iter(&self) -> impl Iterator<Item = &MappingAttribute> {
        self.0.iter()
    }

    /// `count($attributes)`.
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// `[] === $attributes`.
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// `Doctrine\ODM\PHPCR\Mapping\Driver\AttributeReader`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AttributeReader;

impl AttributeReader {
    /// `getClassAttributes()`.
    pub fn get_class_attributes(class: &ReflectionClass) -> Result<AttributeSet, Thrown> {
        convert(attributes::class_attributes(class.get_name()))
    }

    /// `getMethodAttributes()`: `class` is the one that declares the method.
    pub fn get_method_attributes(class: &str, method: &str) -> Result<AttributeSet, Thrown> {
        convert(attributes::method_attributes(class, method))
    }

    /// `getPropertyAttributes()`.
    pub fn get_property_attributes(property: &ReflectionProperty) -> Result<AttributeSet, Thrown> {
        convert(attributes::property_attributes(
            property.class(),
            property.get_name(),
        ))
    }
}

/// `convertToAttributeInstances()`: `newInstance()` throws PHP's `Error`
/// for a repeated attribute.
fn convert(attributes: Vec<MappingAttribute>) -> Result<AttributeSet, Thrown> {
    for (position, attribute) in attributes.iter().enumerate() {
        let class = attribute.class_name();
        if attributes
            .iter()
            .enumerate()
            .any(|(other, known)| other != position && known.class_name() == class)
        {
            return Err(Thrown::new(
                "Error",
                format!("Attribute \"{class}\" must not be repeated"),
                0,
            ));
        }
    }
    Ok(AttributeSet(attributes))
}
