//! The id from the parent document and the node name.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/ParentIdGenerator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};

use super::{IdException, IdGenerator, filled, mapped_value, parent_of};
use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;

/// `Doctrine\ODM\PHPCR\Id\ParentIdGenerator`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ParentIdGenerator;

impl IdGenerator for ParentIdGenerator {
    fn generate(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        dm: &Arc<dyn DocumentManagerInterface>,
        parent: Option<&Object>,
    ) -> Result<String, Thrown> {
        let parent = parent_of(document, metadata, parent)?;
        let name = filled(&mapped_value(
            document,
            metadata,
            metadata.nodename.as_ref(),
        )?);
        let id = filled(&mapped_value(
            document,
            metadata,
            metadata.identifier.as_ref(),
        )?);
        let parent_field = metadata.parent_mapping.as_deref().unwrap_or_default();
        let nodename_field = metadata.nodename.as_deref().unwrap_or_default();

        match (parent, name, id) {
            (Some(parent), Some(name), _) => {
                if ClassMetadataInfo::is_valid_nodename(&name).is_some() {
                    return Err(IdException::illegal_name(
                        document,
                        nodename_field,
                        &name,
                        None,
                    ));
                }
                build_name(document, metadata, dm, &parent, &name)
            }
            // The assigned id by default.
            (_, _, Some(id)) => Ok(id),
            (None, None, None) => Err(IdException::no_identification_parameters(
                document,
                parent_field,
                nodename_field,
            )),
            (None, Some(_), None) => Err(IdException::no_id_no_parent(document, parent_field)),
            (Some(_), None, None) => Err(IdException::no_id_no_name(document, nodename_field)),
        }
    }
}

/// `buildName()`: the path of the parent document and the node name.
pub(super) fn build_name(
    document: &Object,
    metadata: &ClassMetadataInfo,
    dm: &Arc<dyn DocumentManagerInterface>,
    parent: &Object,
    name: &str,
) -> Result<String, Thrown> {
    let id = dm.get_unit_of_work().get_document_id(parent)?;
    child_id(document, metadata, parent, &id, name)
}

/// The id below the id of the parent.
fn child_id(
    document: &Object,
    metadata: &ClassMetadataInfo,
    parent: &Object,
    id: &str,
    name: &str,
) -> Result<String, Thrown> {
    if id.is_empty() {
        return Err(IdException::parent_id_could_not_be_determined(
            document,
            metadata.parent_mapping.as_deref().unwrap_or_default(),
            parent,
        ));
    }
    // The parent can be the root.
    let id = if id == "/" { "" } else { id };
    Ok(format!("{id}/{name}"))
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::PhpArray;
    use php2rs_compatibility_tools::value::object::StdClass;
    use php2rs_phpcr_phpcr::exception::ExceptionClass;

    use super::*;
    use crate::mapping::ClassMetadata;

    /// Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Id/ParentIdGeneratorTest.php
    ///
    /// The unit of work never gives an empty id, so upstream mocks it. This
    /// test gives the empty id to the function.
    #[test]
    #[expect(non_snake_case, reason = "the name of upstream")]
    fn testGenerateNoParentId() {
        let object = || -> Object { Arc::new(StdClass::from_array(PhpArray::new())) };
        let metadata = ClassMetadata::new("stdClass").info();
        let error = child_id(&object(), &metadata, &object(), "", "name").unwrap_err();
        assert!(IdException::is_class_of(&error));
    }
}
