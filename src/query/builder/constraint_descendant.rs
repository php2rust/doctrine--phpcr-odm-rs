//! A document that is below a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintDescendant.php

/// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintDescendant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintDescendant {
    alias: String,
    ancestor_path: String,
}

impl ConstraintDescendant {
    /// `new ConstraintDescendant()`.
    pub fn new(alias: &str, ancestor_path: &str) -> Self {
        Self {
            alias: alias.to_owned(),
            ancestor_path: ancestor_path.to_owned(),
        }
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }

    /// The path of the ancestor.
    pub fn get_ancestor_path(&self) -> &str {
        &self.ancestor_path
    }
}
