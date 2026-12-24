//! The value of a field.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicField.php

use php2rs_compatibility_tools::value::Thrown;

use super::abstract_leaf_node::explode_field;

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicField`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandDynamicField {
    alias: String,
    field: String,
}

impl OperandDynamicField {
    /// `new OperandDynamicField()`: `field` is `alias.field`.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for another form.
    pub fn new(field: &str) -> Result<Self, Thrown> {
        let (alias, field) = explode_field(field)?;
        Ok(Self { alias, field })
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }

    /// The name of the field.
    pub fn get_field(&self) -> &str {
        &self.field
    }
}
