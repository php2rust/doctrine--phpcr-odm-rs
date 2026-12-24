//! A join of a document with the one at a path.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinConditionSameDocument.php

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinConditionSameDocument`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceJoinConditionSameDocument {
    alias1_name: String,
    alias2_name: String,
    alias2_path: String,
}

impl SourceJoinConditionSameDocument {
    /// `new SourceJoinConditionSameDocument()`.
    pub fn new(alias1_name: &str, alias2_name: &str, alias2_path: &str) -> Self {
        Self {
            alias1_name: alias1_name.to_owned(),
            alias2_name: alias2_name.to_owned(),
            alias2_path: alias2_path.to_owned(),
        }
    }

    /// The alias of the first source.
    pub fn get_alias1_name(&self) -> &str {
        &self.alias1_name
    }

    /// The alias of the second source.
    pub fn get_alias2_name(&self) -> &str {
        &self.alias2_name
    }

    /// The path from the second source.
    pub fn get_alias2_path(&self) -> &str {
        &self.alias2_path
    }
}
