//! An error in the mapping of a document class.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/MappingException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::php_reflection;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Mapping\MappingException`.
    MappingException,
    "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException",
    "Doctrine\\Persistence\\Mapping\\MappingException"
}

impl MappingException {
    /// `new MappingException($e->getMessage(), $e->getCode(), $e)`: the same
    /// error with the ODM's class.
    pub fn from_previous(previous: Thrown) -> Thrown {
        Self::thrown_from(previous.message.clone(), previous.code, Some(previous))
    }

    /// The class does not exist.
    pub fn class_not_found(class_name: &str) -> Thrown {
        Self::thrown(format!("The class '{class_name}' could not be found"))
    }

    /// The class has no mapping for the field.
    pub fn field_not_found(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "The class '{document_class}' does not have a field mapping for '{field_name}'"
        ))
    }

    /// A mapping names a property that the class does not have.
    pub fn class_has_no_field(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Invalid mapping: The class '{document_class}' does not have a field named '{field_name}'"
        ))
    }

    /// The node name of a child mapping is not valid.
    pub fn illegal_child_name(
        document_class: &str,
        field_name: &str,
        node_name: &str,
        previous: Option<Thrown>,
    ) -> Thrown {
        Self::thrown_from(
            format!(
                "Invalid mapping: The field '{field_name}' of '{document_class}' is configured to the illegal PHPCR node name '{node_name}'."
            ),
            0,
            previous,
        )
    }

    /// The class has no association with that name.
    pub fn association_not_found(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "The class '{document_class}' does not have a association mapping for '{field_name}'"
        ))
    }

    /// The class is neither a document nor a mapped superclass.
    pub fn class_is_not_a_valid_document(document_class: &str) -> Thrown {
        Self::thrown(format!(
            "Class '{document_class}' is not a valid document or mapped super class."
        ))
    }

    /// Two mappings for one property.
    pub fn duplicate_field_mapping(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Property '{field_name}' in '{document_class}' is declared twice."
        ))
    }

    /// A field mapping without a type.
    pub fn missing_type_definition(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Property '{field_name}' in '{document_class}' must have a type attribute defined"
        ))
    }

    /// The class has no mapping.
    pub fn class_not_mapped(class_name: &str) -> Thrown {
        Self::thrown(format!("Class '{class_name}' is not mapped to a document"))
    }

    /// The property for the keys of an assoc field is a mapped field.
    pub fn assoc_overlapping_field_definition(
        document_class: &str,
        field_name: &str,
        overlapping_field_name: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "The 'assoc' attributes may not overlap with field '{overlapping_field_name}' for property '{field_name}' in '{document_class}'."
        ))
    }

    /// Two assoc fields use the same property for their keys.
    pub fn assoc_overlapping_assoc_definition(
        document_class: &str,
        field_name: &str,
        overlapping_assoc: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "The 'assoc' attributes may not overlap with assoc property '{overlapping_assoc}' for property '{field_name}' in '{document_class}'."
        ))
    }

    /// A referrers mapping without `referencedBy`.
    pub fn referrer_without_referenced_by(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "The referrer field '{field_name}' in '{document_class}' is missing the required 'referencedBy' attribute. If you want all referrers, use the immutable MixedReferrers mapping"
        ))
    }

    /// A referrers mapping without `referringDocument`.
    pub fn referrer_without_referring_document(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "The referrer field '{field_name}' in '{document_class}' is missing the required 'referringDocument' attribute. If you want all referrers, use the immutable MixedReferrers mapping"
        ))
    }

    /// The class lacks a field that its id strategy needs.
    pub fn identifier_required(document_class: &str, what: &str) -> Thrown {
        let parent_class =
            php_reflection::class_info(document_class).and_then(|c| c.parent().map(str::to_owned));
        Self::thrown(parent_class.map_or_else(
            || {
                format!(
                    "No {what} specified for Document \"{document_class}\". Every Document must have an identifier/path."
                )
            },
            |parent_class| {
                format!(
                    "No {what} specified for Document \"{document_class}\" sub class of \"{parent_class}\". Every Document must have an identifier/path."
                )
            },
        ))
    }

    /// The repository id strategy without a repository class.
    pub fn repository_required(document_class: &str) -> Thrown {
        Self::thrown(format!(
            "Class {document_class} is configured to have the REPOSITORY id strategy, but no repository class is configured"
        ))
    }

    /// The repository class does not exist.
    pub fn repository_not_existing(document_class: &str, repository_class: &str) -> Thrown {
        Self::thrown(format!(
            "Repository class \"{repository_class}\" configured on class {document_class} does not exist"
        ))
    }

    /// The target class of a reference does not exist.
    pub fn invalid_target_document_class(
        target_document: &str,
        source_document: &str,
        association_name: &str,
    ) -> Thrown {
        Self::thrown(format!(
            "The target-document {target_document} cannot be found in '{source_document}#{association_name}'."
        ))
    }

    /// The method of a lifecycle callback does not exist.
    pub fn lifecycle_callback_method_not_found(document_class: &str, method_name: &str) -> Thrown {
        Self::thrown(format!(
            "Document '{document_class}' has no method '{method_name}' to be registered as lifecycle callback."
        ))
    }

    /// Translated fields without a translation strategy.
    pub fn no_translator_strategy(document_class: &str, field_names: &[String]) -> Thrown {
        Self::thrown(format!(
            "Document '{document_class}' does not have a translation strategy, but the fields ('{}') have been set as translatable.",
            field_names.join("', '")
        ))
    }

    /// A UUID field on a document that is not referenceable.
    pub fn not_referenceable(document_class: &str, field_name: &str) -> Thrown {
        Self::thrown(format!(
            "Document \"{document_class}\" is not referenceable. You can not map field \"{field_name}\" to the UUID."
        ))
    }
}
