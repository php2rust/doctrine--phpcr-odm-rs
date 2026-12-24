//! The tests of the id generators.
//!
//! Upstream: none

use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
use php2rs_doctrine_phpcr_odm::mapping::Mapping;

use crate::support::models;
use crate::support::prelude::*;

mod assigned_id_generator_test;
mod id_generator_test;
mod parent_id_generator_test;
mod repository_id_generator_test;

const NAME_DOC: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\NameDoc";

/// Metadata with an id, a node name and a parent. The `ClassMetadata`
/// proxies of upstream give fixed values for these fields; here they are in
/// a document.
fn metadata() -> ClassMetadata {
    models::register();
    let cm = ClassMetadata::new(NAME_DOC);
    cm.update(|cm| {
        cm.initialize_reflection(&RuntimeReflectionService)?;
        let field = |name: &str| Mapping::from([("fieldName", Value::from(name))]);
        cm.map_id(field("id").with("id", true), None)?;
        cm.map_nodename(field("nodename"), None)?;
        cm.map_parent_document(field("parent"), None)
    })
    .unwrap();
    cm
}

/// The document with the values of the fields.
fn document(parent: Value, nodename: &str, id: &str) -> TestResult<Object> {
    let document = new(NAME_DOC, &[])?;
    document.assign("parent", parent)?;
    document.assign("nodename", nodename)?;
    document.assign("id", id)?;
    Ok(object(&document))
}
