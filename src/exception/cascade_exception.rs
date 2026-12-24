//! A new document that no cascade persists.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/CascadeException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\CascadeException`.
    CascadeException, "Doctrine\\ODM\\PHPCR\\Exception\\CascadeException", "Doctrine\\ODM\\PHPCR\\PHPCRException"
}

impl CascadeException {
    /// A new document was found through a relation without cascade persist.
    pub fn new_document_found(document_string: &str) -> Thrown {
        Self::thrown(format!(
            "A new document was found through a relationship that was not configured to cascade persist operations: {document_string}. Explicitly persist the new document or configure cascading persist operations on the relationship."
        ))
    }
}
