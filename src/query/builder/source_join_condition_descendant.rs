//! A join of descendants with their ancestors.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinConditionDescendant.php

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinConditionDescendant`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceJoinConditionDescendant {
    descendant_alias: String,
    ancestor_alias: String,
}

impl SourceJoinConditionDescendant {
    /// `new SourceJoinConditionDescendant()`.
    pub fn new(descendant_alias: &str, ancestor_alias: &str) -> Self {
        Self {
            descendant_alias: descendant_alias.to_owned(),
            ancestor_alias: ancestor_alias.to_owned(),
        }
    }

    /// The alias of the descendants.
    pub fn get_descendant_alias(&self) -> &str {
        &self.descendant_alias
    }

    /// The alias of the ancestors.
    pub fn get_ancestor_alias(&self) -> &str {
        &self.ancestor_alias
    }
}
