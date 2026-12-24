//! The documents of a class.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceDocument.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::exception::InvalidArgumentException;

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceDocument`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDocument {
    document_fqn: String,
    alias: String,
}

impl SourceDocument {
    /// `new SourceDocument()`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for an empty alias.
    pub fn new(document_fqn: &str, alias: &str) -> Result<Self, Thrown> {
        if alias.is_empty() {
            return Err(InvalidArgumentException::thrown(format!(
                "The alias for {document_fqn} must be a non-empty string."
            )));
        }
        Ok(Self {
            document_fqn: document_fqn.to_owned(),
            alias: alias.to_owned(),
        })
    }

    /// The document class.
    pub fn get_document_fqn(&self) -> &str {
        &self.document_fqn
    }

    /// The alias of the document source.
    pub fn get_alias(&self) -> &str {
        &self.alias
    }
}
