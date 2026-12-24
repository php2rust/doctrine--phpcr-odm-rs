//! A document that is a child of a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintChild.php

/// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintChild`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintChild {
    alias: String,
    parent_path: String,
}

impl ConstraintChild {
    /// `new ConstraintChild()`.
    pub fn new(alias: &str, parent_path: &str) -> Self {
        Self {
            alias: alias.to_owned(),
            parent_path: parent_path.to_owned(),
        }
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }

    /// The path of the parent.
    pub fn get_parent_path(&self) -> &str {
        &self.parent_path
    }
}
