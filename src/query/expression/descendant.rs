//! A document below a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Expression/Descendant.php

/// `Doctrine\ODM\PHPCR\Query\Expression\Descendant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Descendant {
    path: String,
}

impl Descendant {
    /// `new Descendant()`.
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
