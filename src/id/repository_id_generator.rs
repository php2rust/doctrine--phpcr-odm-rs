//! The repository of the document makes the id.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/RepositoryIdGenerator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::ExceptionClass;

use super::{IdException, IdGenerator, parent_of};
use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;

/// `Doctrine\ODM\PHPCR\Id\RepositoryIdGenerator`.
#[derive(Debug, Clone, Copy, Default)]
pub struct RepositoryIdGenerator;

impl IdGenerator for RepositoryIdGenerator {
    fn generate(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        dm: &Arc<dyn DocumentManagerInterface>,
        parent: Option<&Object>,
    ) -> Result<String, Thrown> {
        let parent = parent_of(document, metadata, parent)?;
        let repository = dm.get_document_repository(&metadata.name)?;
        let Some(generator) = repository.as_repository_id() else {
            return Err(IdException::thrown(format!(
                "ID could not be determined. Make sure the that the Repository '{}' implements RepositoryIdInterface",
                repository.class()
            )));
        };
        let id = generator.generate_id(document, parent.as_ref())?;
        if id.is_empty() || id == "0" {
            return Err(IdException::thrown(
                "ID could not be determined. Repository was unable to generate an ID",
            ));
        }
        Ok(id)
    }
}
