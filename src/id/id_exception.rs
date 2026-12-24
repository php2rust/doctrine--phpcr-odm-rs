//! The id of a document cannot be found.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/IdException.php

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::class_utils::get_class;
use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Id\IdException`.
    IdException, "Doctrine\\ODM\\PHPCR\\Id\\IdException", "Doctrine\\ODM\\PHPCR\\PHPCRException"
}

impl IdException {
    /// The document has no id, no parent and no node name.
    pub fn no_identification_parameters(
        document: &Object,
        parent_field: &str,
        nodename: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "Property \"{parent_field}\" mapped as ParentDocument and property \"{nodename}\" mapped as Nodename may not be empty in document of class \"{}\"",
            get_class(document)
        ))
    }

    /// The document has no id and no parent.
    pub fn no_id_no_parent(document: &Object, parent_field: &str) -> Thrown {
        Self::thrown(format!(
            "Property \"{parent_field}\" mapped as ParentDocument may not be empty in document of class \"{}\"",
            get_class(document)
        ))
    }

    /// The document has no id and no node name.
    pub fn no_id_no_name(document: &Object, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Nodename property \"{field_name}\" may not be empty in document of class \"{}\"",
            get_class(document)
        ))
    }

    /// The parent has no id.
    pub fn parent_id_could_not_be_determined(
        document: &Object,
        parent: &str,
        parent_object: &Object,
    ) -> Thrown {
        Self::thrown(format!(
            "ParentDocument property \"{parent}\" of document of class \"{}\" contains an object with class {} for which no ID could be found",
            get_class(document),
            get_class(parent_object)
        ))
    }

    /// The node name is not valid in PHPCR.
    pub fn illegal_name(
        document: &Object,
        field_name: &str,
        node_name: &str,
        previous: Option<Thrown>,
    ) -> Thrown {
        Self::thrown_from(
            format!(
                "Nodename property \"{field_name}\" of document \"{}\" contains the illegal PHPCR value \"{node_name}\".",
                get_class(document)
            ),
            0,
            previous,
        )
    }

    /// The node name in a child document is not that of the child mapping.
    pub fn conflicting_child_name(
        parent_id: &str,
        parent_field_name: &str,
        field_node_name: &str,
        child_document: &Object,
        child_node_name: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "{} discovered as new child of {parent_id} in field \"{parent_field_name}\" has a node name mismatch. The mapping says \"{field_node_name}\" but the child was assigned \"{child_node_name}\".",
            get_class(child_document)
        ))
    }
}
