//! The mapping of documents: metadata, attributes and drivers.
//!
//! Upstream: none

pub mod attributes;
pub mod class_metadata;
pub mod class_metadata_factory;
pub mod driver;
mod mapping_array;
pub mod mapping_exception;

pub use class_metadata::{ClassMetadata, ClassMetadataInfo};
pub use class_metadata_factory::ClassMetadataFactory;
pub use mapping_array::Mapping;
pub use mapping_exception::MappingException;
