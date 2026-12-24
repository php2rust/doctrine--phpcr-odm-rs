//! The node name without its namespace.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicLocalName.php

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicLocalName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandDynamicLocalName {
    alias: String,
}

impl OperandDynamicLocalName {
    /// `new OperandDynamicLocalName()`.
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
