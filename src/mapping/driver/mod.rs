//! The drivers that read the mapping of the documents.
//!
//! Upstream: none

mod attribute_driver;
mod attribute_reader;
mod builtin_documents_driver;
mod xml_driver;
mod yaml_driver;

pub use attribute_driver::{AttributeDriver, Paths};
pub use attribute_reader::{AttributeReader, AttributeSet};
pub use builtin_documents_driver::BuiltinDocumentsDriver;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::mapping_exception::is_mapping_exception;
pub use xml_driver::{XmlDriver, XmlElement};
pub use yaml_driver::YamlDriver;

use crate::mapping::class_metadata::{self, ClassMetadata};
use crate::mapping::mapping_exception::MappingException;

/// The ODM's metadata of a driver's argument.
fn odm_metadata<'a>(
    driver: &str,
    metadata: &'a dyn PersistenceClassMetadata,
) -> Result<&'a ClassMetadata, Thrown> {
    metadata.downcast_ref::<ClassMetadata>().ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "{driver}::loadMetadataForClass(): Argument #2 ($metadata) must be of type {}",
                class_metadata::CLASS
            ),
            0,
        )
    })
}

/// Converts persistence's exception, for consistency with other drivers.
fn convert_exception(exception: Thrown) -> Thrown {
    if is_mapping_exception(&exception) {
        MappingException::from_previous(exception)
    } else {
        exception
    }
}
