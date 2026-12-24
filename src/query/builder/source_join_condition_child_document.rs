//! A join of children with their parents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinConditionChildDocument.php

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinConditionChildDocument`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceJoinConditionChildDocument {
    child_alias: String,
    parent_alias: String,
}

impl SourceJoinConditionChildDocument {
    /// `new SourceJoinConditionChildDocument()`.
    pub fn new(child_alias: &str, parent_alias: &str) -> Self {
        Self {
            child_alias: child_alias.to_owned(),
            parent_alias: parent_alias.to_owned(),
        }
    }

    /// The alias of the children.
    pub fn get_child_alias(&self) -> &str {
        &self.child_alias
    }

    /// The alias of the parents.
    pub fn get_parent_alias(&self) -> &str {
        &self.parent_alias
    }
}
