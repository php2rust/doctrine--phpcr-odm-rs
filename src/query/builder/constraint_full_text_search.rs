//! A full text search in a field.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintFullTextSearch.php

use php2rs_compatibility_tools::value::Thrown;

use super::abstract_leaf_node::explode_field;

/// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintFullTextSearch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintFullTextSearch {
    alias: String,
    field: String,
    full_text_search_expression: String,
}

impl ConstraintFullTextSearch {
    /// `new ConstraintFullTextSearch()`: `field` is `alias.field`.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for another form.
    pub fn new(field: &str, full_text_search_expression: &str) -> Result<Self, Thrown> {
        let (alias, field) = explode_field(field)?;
        Ok(Self {
            alias,
            field,
            full_text_search_expression: full_text_search_expression.to_owned(),
        })
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }

    /// The name of the field.
    pub fn get_field(&self) -> &str {
        &self.field
    }

    /// The expression to search for.
    pub fn get_full_text_search_expression(&self) -> &str {
        &self.full_text_search_expression
    }
}
