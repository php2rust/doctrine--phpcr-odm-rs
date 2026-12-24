//! A full text search in a field.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Expression/TextSearch.php

/// `Doctrine\ODM\PHPCR\Query\Expression\TextSearch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextSearch {
    field: String,
    search: String,
}

impl TextSearch {
    /// `new TextSearch()`.
    pub fn new(field: &str, search: &str) -> Self {
        Self {
            field: field.to_owned(),
            search: search.to_owned(),
        }
    }

    /// The field.
    pub fn get_field(&self) -> &str {
        &self.field
    }

    /// The text.
    pub fn get_search(&self) -> &str {
        &self.search
    }
}
