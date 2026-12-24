//! A join of two sources whose fields have the same value.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinConditionEqui.php

use php2rs_compatibility_tools::value::Thrown;

use super::abstract_leaf_node::explode_field;

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinConditionEqui`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceJoinConditionEqui {
    property1: String,
    alias1: String,
    property2: String,
    alias2: String,
}

impl SourceJoinConditionEqui {
    /// `new SourceJoinConditionEqui()`: each field is `alias.field`.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for another form.
    pub fn new(field1: &str, field2: &str) -> Result<Self, Thrown> {
        let (alias1, property1) = explode_field(field1)?;
        let (alias2, property2) = explode_field(field2)?;
        Ok(Self {
            property1,
            alias1,
            property2,
            alias2,
        })
    }

    /// The field of the first source.
    pub fn get_property1(&self) -> &str {
        &self.property1
    }

    /// The alias of the first source.
    pub fn get_alias1(&self) -> &str {
        &self.alias1
    }

    /// The field of the second source.
    pub fn get_property2(&self) -> &str {
        &self.property2
    }

    /// The alias of the second source.
    pub fn get_alias2(&self) -> &str {
        &self.alias2
    }
}
