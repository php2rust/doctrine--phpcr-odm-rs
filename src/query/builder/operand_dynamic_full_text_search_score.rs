//! The score of a full text search.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicFullTextSearchScore.php

/// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicFullTextSearchScore`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperandDynamicFullTextSearchScore {
    alias: String,
}

impl OperandDynamicFullTextSearchScore {
    /// `new OperandDynamicFullTextSearchScore()`.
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
