//! The document has its id in a field.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/AssignedIdGenerator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::ExceptionClass;

use super::{IdException, IdGenerator, filled, mapped_value};
use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;

/// `Doctrine\ODM\PHPCR\Id\AssignedIdGenerator`.
#[derive(Debug, Clone, Copy, Default)]
pub struct AssignedIdGenerator;

impl IdGenerator for AssignedIdGenerator {
    fn generate(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        _dm: &Arc<dyn DocumentManagerInterface>,
        _parent: Option<&Object>,
    ) -> Result<String, Thrown> {
        filled(&mapped_value(
            document,
            metadata,
            metadata.identifier.as_ref(),
        )?)
        .ok_or_else(|| {
            IdException::thrown(
                "ID could not be read from the document instance using the AssignedIdGenerator.",
            )
        })
    }

    fn is_assigned(&self) -> bool {
        true
    }
}
