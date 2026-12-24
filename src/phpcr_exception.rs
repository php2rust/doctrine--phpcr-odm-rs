//! The base class of the ODM's own exceptions.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/PHPCRException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\PHPCRException`.
    PHPCRException, "Doctrine\\ODM\\PHPCR\\PHPCRException", "Exception"
}

impl PHPCRException {
    /// An alias of a document namespace that is not known.
    pub fn unknown_document_namespace(document_namespace_alias: &str) -> Thrown {
        Self::thrown(format!(
            "Unknown Document namespace alias '{document_namespace_alias}'."
        ))
    }

    /// The document manager is closed.
    pub fn document_manager_closed() -> Thrown {
        Self::thrown("The DocumentManager is closed.")
    }

    /// A child was assigned to another parent.
    pub fn cannot_move_by_assignment(obj_info: &str) -> Thrown {
        Self::thrown(format!(
            "Cannot move/copy children by assignment as it would be ambiguous. Please use the DocumentManager::move() or PHPCR\\Session::copy() operations for this: {obj_info}"
        ))
    }

    /// The class is not an `ObjectRepository`.
    pub fn invalid_document_repository(class_name: &str) -> Thrown {
        Self::thrown(format!(
            "Invalid repository class '{class_name}'. It must implement Doctrine\\Persistence\\ObjectRepository"
        ))
    }

    /// A child property holds an array or a collection.
    pub fn child_field_is_array(class_name: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Child document is not stored correctly in a child property. Do not use array notation or a Collection in field \"{field_name}\" of document \"{class_name}\""
        ))
    }

    /// A child property holds something that is not an object.
    pub fn child_field_no_object(class_name: &str, field_name: &str, r#type: &str) -> Thrown {
        Self::thrown(format!(
            "A child field may only contain mapped documents, found <{type}> in field \"{field_name}\" of \"{class_name}\""
        ))
    }

    /// A children property holds something that is not a collection.
    pub fn children_field_no_array(class_name: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Children documents are not stored correctly in a children property. Use array notation or a Collection: field \"{field_name}\" of \"{class_name}\""
        ))
    }

    /// An association property holds something that is not a collection.
    pub fn association_field_no_array(class_name: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Association documents are not stored correctly in an association property. Use array notation or a Collection: field \"{field_name}\" of \"{class_name}\""
        ))
    }

    /// A children property contains something that is not an object.
    pub fn children_contains_non_object(
        class_name: &str,
        field_name: &str,
        r#type: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "A children field may only contain mapped documents, found <{type}> in field \"{field_name}\" of \"{class_name}\""
        ))
    }
}
