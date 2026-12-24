//! The node name with its namespace.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicName.php

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandDynamicName {
    alias: String,
}

impl OperandDynamicName {
    /// `new OperandDynamicName()`.
    pub fn new(alias: &str) -> Self {
        Self {
            alias: alias.to_owned(),
        }
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }
}
