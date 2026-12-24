//! The document at a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Expression/SameNode.php

/// `Doctrine\ODM\PHPCR\Query\Expression\SameNode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SameNode {
    path: String,
}

impl SameNode {
    /// `new SameNode()`.
    pub fn new(path: &str) -> Self {
        Self {
            path: path.to_owned(),
        }
    }

    /// The path.
    pub fn get_path(&self) -> &str {
        &self.path
    }
}
