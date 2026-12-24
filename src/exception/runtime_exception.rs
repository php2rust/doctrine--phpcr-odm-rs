//! The ODM's `RuntimeException`.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/RuntimeException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\RuntimeException`.
    RuntimeException, "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException", "RuntimeException"
}

impl RuntimeException {
    /// The field mapped to the UUID has a value that is not a UUID.
    pub fn invalid_uuid(id: &str, class: &str, uuid: &str) -> Thrown {
        Self::thrown(format!(
            "Document {id} of class {class} has an invalid UUID \"{uuid}\""
        ))
    }
}
