//! Checks the node types that only one document class can have.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Helper/UniqueNodeTypeHelper.php

use std::collections::HashMap;
use std::sync::Arc;

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::MappingException;
use crate::mapping::class_metadata_factory::downcast;

/// `['unique_node_type' => …, 'node_type' => …]`: the node type of a class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MappedNodeType {
    /// Whether the class wants the node type for itself.
    pub unique_node_type: bool,
    /// The node type.
    pub node_type: String,
}

/// `Doctrine\ODM\PHPCR\Tools\Helper\UniqueNodeTypeHelper`.
#[derive(Debug, Clone, Copy, Default)]
pub struct UniqueNodeTypeHelper;

#[expect(
    clippy::unused_self,
    clippy::trivially_copy_pass_by_ref,
    reason = "a method of an object in PHP"
)]
impl UniqueNodeTypeHelper {
    /// `checkNodeTypeMappings()`: the node types of all mapped classes.
    ///
    /// # Errors
    ///
    /// `MappingException` for a class with a unique node type that a class
    /// before it has.
    pub fn check_node_type_mappings(
        &self,
        document_manager: &dyn DocumentManagerInterface,
    ) -> Result<IndexMap<String, MappedNodeType>, Thrown> {
        let mut known: HashMap<String, String> = HashMap::new();
        let mut debug_information = IndexMap::new();
        for metadata in document_manager.get_metadata_factory().get_all_metadata()? {
            let metadata = downcast(Arc::clone(&metadata))?.info();
            let node_type = metadata.get_node_type();
            if metadata.has_unique_node_type()
                && let Some(other) = known.get(node_type)
            {
                return Err(MappingException::thrown(format!(
                    "The class \"{}\" is mapped with uniqueNodeType set to true, but the node type \"{node_type}\" is used by \"{other}\" as well.",
                    metadata.name
                )));
            }
            known.insert(node_type.to_owned(), metadata.name.clone());
            debug_information.insert(
                metadata.name.clone(),
                MappedNodeType {
                    unique_node_type: metadata.has_unique_node_type(),
                    node_type: node_type.to_owned(),
                },
            );
        }
        Ok(debug_information)
    }
}
