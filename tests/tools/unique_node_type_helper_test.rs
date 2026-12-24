//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Tools/Helper/UniqueNodeTypeHelperTest.php

use std::any::Any;

use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, register_class};
use php2rs_doctrine_phpcr_odm::tools::helper::UniqueNodeTypeHelper;
use php2rs_doctrine_phpcr_odm::{Configuration, DocumentManager};
use php2rs_phpcr_phpcr::mocks::MockSession;

use crate::support::prelude::*;

const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const CLASS_A: &str = "Doctrine\\PHPCR\\Models\\ClassA";
const CLASS_B: &str = "Doctrine\\PHPCR\\Models\\ClassB";
const CLASS_C: &str = "Doctrine\\PHPCR\\Models\\ClassC";

/// Gives each class its node type, and says whether it is unique.
struct NodeTypes([(&'static str, &'static str, bool); 3]);

impl MappingDriver for NodeTypes {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> TestResult {
        let metadata: &dyn Any = metadata;
        let metadata = metadata
            .downcast_ref::<ClassMetadata>()
            .expect("our metadata");
        for (_, node_type, is_unique) in self.0.iter().filter(|(class, ..)| *class == class_name) {
            metadata.update(|metadata| {
                metadata.identifier = Some("id".to_owned());
                metadata.set_node_type(node_type);
                metadata.set_unique_node_type(*is_unique);
            });
        }
        Ok(())
    }

    fn get_all_class_names(&self) -> TestResult<Vec<String>> {
        Ok(self
            .0
            .iter()
            .map(|(class, ..)| (*class).to_owned())
            .collect())
    }

    fn is_transient(&self, _class_name: &str) -> TestResult<bool> {
        Ok(false)
    }
}

/// `configureDocumentManager()`: a manager with only these classes.
fn configure_document_manager(metadata: NodeTypes) -> TestResult<Dm> {
    for (class, ..) in metadata.0 {
        register_class(ClassInfo::class(class).property(PropertyInfo::new("id")));
    }
    let config = Configuration::new();
    config.set_metadata_driver_impl(Arc::new(metadata), false);
    let session = Arc::new(MockSession::new());
    Ok(Dm(DocumentManager::create(
        session,
        Some(Arc::new(config)),
        None,
    )?))
}

/// Verify that a `MappingException` is correctly thrown when more than one
/// document uses the same node type, but one is marked as unique.
#[test]
fn testCheckNodeTypeMappingsWithDuplicate() -> TestResult {
    let document_manager = configure_document_manager(NodeTypes([
        (CLASS_A, "nt:unstructured", false),
        (CLASS_B, "custom:type", true),
        (CLASS_C, "nt:unstructured", true),
    ]))?;
    let message = "The class \"Doctrine\\PHPCR\\Models\\ClassC\" is mapped with uniqueNodeType set to true, but the node type \"nt:unstructured\" is used by \"Doctrine\\PHPCR\\Models\\ClassA\" as well.";
    expect_exception(MAPPING_EXCEPTION, Some(message), || {
        UniqueNodeTypeHelper
            .check_node_type_mappings(&*document_manager.0)
            .map(drop)
    })
}

/// Verify that no exception results from a correctly-mapped set of
/// documents.
#[test]
fn testCheckNodeTypeMappingsWithoutDuplicate() -> TestResult {
    let document_manager = configure_document_manager(NodeTypes([
        (CLASS_A, "nt:unstructured", false),
        (CLASS_B, "custom:type", true),
        (CLASS_C, "nt:unstructured", false),
    ]))?;
    let node_types = UniqueNodeTypeHelper.check_node_type_mappings(&*document_manager.0)?;
    assert_eq!(node_types.len(), 3);
    Ok(())
}
