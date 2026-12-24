//! The id from the parent document and a name that the generator makes.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/AutoIdGenerator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::{ExceptionClass, RepositoryException};
use php2rs_phpcr_phpcr_utils::NodeHelper;

use super::parent_id_generator::build_name;
use super::{IdException, IdGenerator, filled, mapped_value, parent_of};
use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;

/// `Doctrine\ODM\PHPCR\Id\AutoIdGenerator`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AutoIdGenerator;

impl IdGenerator for AutoIdGenerator {
    fn generate(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        dm: &Arc<dyn DocumentManagerInterface>,
        parent: Option<&Object>,
    ) -> Result<String, Thrown> {
        let Some(parent) = parent_of(document, metadata, parent)? else {
            let id = mapped_value(document, metadata, metadata.identifier.as_ref())?;
            return filled(&id).ok_or_else(|| {
                IdException::no_id_no_parent(
                    document,
                    metadata.parent_mapping.as_deref().unwrap_or_default(),
                )
            });
        };

        let existing_names = match existing_names(dm, &parent) {
            Ok(names) => names,
            // This typically happens while cascading persisting documents.
            Err(error) if RepositoryException::is_class_of(&error) => Vec::new(),
            Err(error) => return Err(error),
        };
        let namespaces = dm
            .get_phpcr_session()
            .get_workspace()?
            .get_namespace_registry()?
            .get_namespaces()?;
        let name = NodeHelper::generate_auto_node_name(&existing_names, &namespaces, "", Some(""))?;
        build_name(document, metadata, dm, &parent, &name)
    }
}

fn existing_names(
    dm: &Arc<dyn DocumentManagerInterface>,
    parent: &Object,
) -> Result<Vec<String>, Thrown> {
    dm.get_node_for_document(parent)?
        .get_node_names(None, None)?
        .collect()
}
