//! What finds the id (the path) of a new document.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/IdGenerator.php

mod assigned_id_generator;
mod auto_id_generator;
mod id_exception;
mod parent_id_generator;
mod repository_id_generator;
mod repository_id_interface;

use std::fmt;
use std::sync::Arc;

pub use assigned_id_generator::AssignedIdGenerator;
pub use auto_id_generator::AutoIdGenerator;
pub use id_exception::IdException;
pub use parent_id_generator::ParentIdGenerator;
use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_phpcr_phpcr::ExceptionClass;
pub use repository_id_generator::RepositoryIdGenerator;
pub use repository_id_interface::RepositoryIdInterface;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::exception::InvalidArgumentException;
use crate::mapping::ClassMetadataInfo;
use crate::mapping::class_metadata::{
    GENERATOR_TYPE_ASSIGNED, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_PARENT, GENERATOR_TYPE_REPOSITORY,
};

/// `Doctrine\ODM\PHPCR\Id\IdGenerator`.
pub trait IdGenerator: fmt::Debug + Send + Sync {
    /// The id for the document. `parent` is given when the document was
    /// found through a relation of its parent.
    fn generate(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        dm: &Arc<dyn DocumentManagerInterface>,
        parent: Option<&Object>,
    ) -> Result<String, Thrown>;

    /// `$generator instanceof AssignedIdGenerator`.
    fn is_assigned(&self) -> bool {
        false
    }
}

/// `IdGenerator::create()`: the generator for a `GENERATOR_TYPE_` constant.
///
/// # Errors
///
/// `InvalidArgumentException` for another number.
pub fn create(generator_type: i64) -> Result<Arc<dyn IdGenerator>, Thrown> {
    Ok(match generator_type {
        GENERATOR_TYPE_ASSIGNED => Arc::new(AssignedIdGenerator),
        GENERATOR_TYPE_REPOSITORY => Arc::new(RepositoryIdGenerator),
        GENERATOR_TYPE_PARENT => Arc::new(ParentIdGenerator),
        GENERATOR_TYPE_AUTO => Arc::new(AutoIdGenerator),
        _ => {
            return Err(InvalidArgumentException::thrown(format!(
                "ID Generator does not exist: {generator_type}"
            )));
        }
    })
}

/// `$field ? $metadata->getFieldValue($document, $field) : null`.
fn mapped_value(
    document: &Object,
    metadata: &ClassMetadataInfo,
    field: Option<&String>,
) -> Result<Value, Thrown> {
    field.map_or(Ok(Value::Null), |field| {
        metadata.get_field_value(document, field)
    })
}

/// The text of a value that is not empty.
fn filled(value: &Value) -> Option<String> {
    value
        .is_truthy()
        .then(|| value.to_php_string())
        .flatten()
        .map(|text| text.to_string_lossy().into_owned())
}

/// The parent that the caller gave, or the one in the document.
fn parent_of(
    document: &Object,
    metadata: &ClassMetadataInfo,
    parent: Option<&Object>,
) -> Result<Option<Object>, Thrown> {
    if let Some(parent) = parent {
        return Ok(Some(Arc::clone(parent)));
    }
    let value = mapped_value(document, metadata, metadata.parent_mapping.as_ref())?;
    Ok(value.as_object().cloned())
}
