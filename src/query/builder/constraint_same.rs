//! The document at a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintSame.php

/// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintSame`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintSame {
    alias: String,
    path: String,
}

impl ConstraintSame {
    /// `new ConstraintSame()`.
    pub fn new(alias: &str, path: &str) -> Self {
        Self {
            alias: alias.to_owned(),
            path: path.to_owned(),
        }
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }

    /// The path of the document.
    pub fn get_path(&self) -> &str {
        &self.path
    }
}
