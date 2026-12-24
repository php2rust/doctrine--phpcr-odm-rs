//! A document that is not of the class that was asked for.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/ClassMismatchException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\ClassMismatchException`.
    ClassMismatchException, "Doctrine\\ODM\\PHPCR\\Exception\\ClassMismatchException", "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException"
}

impl ClassMismatchException {
    /// The class of the document does not extend the class that was asked for.
    pub fn incompatible_classes(id: &str, node_class_name: &str, class_name: &str) -> Thrown {
        Self::thrown(format!(
            "Document at {id} is of class {node_class_name} incompatible with class {class_name}"
        ))
    }
}
