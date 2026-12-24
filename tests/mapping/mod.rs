//! The tests of the mapping.
//!
//! Upstream: none

use std::path::PathBuf;

use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
use php2rs_doctrine_phpcr_odm::mapping::ClassMetadata;
use php2rs_doctrine_phpcr_odm::mapping::driver::AttributeDriver;

use crate::support::models;

mod abstract_mapping_driver_test;
mod class_metadata_factory_test;
mod class_metadata_test;

/// The folder of the test classes of the mapping.
const MODEL: &str = "Doctrine/Tests/ODM/PHPCR/Mapping/Model";

/// The folder of the mapping files of one format.
fn model(format: &str) -> String {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/mapping");
    data.join(format).to_string_lossy().into_owned()
}

/// An `AttributeDriver` for the classes that upstream declares in [`MODEL`].
fn model_attribute_driver() -> AttributeDriver {
    models::driver(MODEL)
}

/// A `ClassMetadata` with its reflection.
fn class_metadata(class_name: &str) -> ClassMetadata {
    models::register();
    let class = ClassMetadata::new(class_name);
    class
        .update(|info| info.initialize_reflection(&RuntimeReflectionService))
        .unwrap();
    class
}
