//! Port of `doctrine/phpcr-odm`: see docs/port.md.
//!
//! Upstream: none

#![forbid(unsafe_code)]

mod change_set;
mod children_collection;
mod class_table;
pub mod class_utils;
pub mod collection_object;
mod configuration;
pub mod decorator;
pub mod document;
mod document_class_mapper;
mod document_class_mapper_interface;
mod document_manager;
mod document_manager_interface;
pub mod document_repository;
pub mod event;
pub mod exception;
pub mod hierarchy_interface;
pub mod id;
mod immutable_referrers_collection;
pub mod instantiator;
pub mod mapping;
mod node_type_registrator;
pub mod object;
mod persistent_collection;
mod phpcr_exception;
pub mod phpcr_exception_interface;
pub mod proxy;
pub mod query;
mod reference_many_collection;
mod referrers_collection;
pub mod repository;
pub mod tools;
pub mod translation;
pub mod unit_of_work;
pub mod version;

pub use change_set::{ChangeSet, Reordering};
pub use children_collection::ChildrenCollection;
pub use configuration::{Configuration, UuidGenerator};
pub use document_class_mapper::DocumentClassMapper;
pub use document_class_mapper_interface::DocumentClassMapperInterface;
pub use document_manager::DocumentManager;
pub use document_manager_interface::{DocumentManagerInterface, Documents, document_manager_of};
pub use document_repository::DocumentRepository;
pub use immutable_referrers_collection::ImmutableReferrersCollection;
pub use node_type_registrator::NodeTypeRegistrator;
pub use persistent_collection::PersistentCollection;
pub use phpcr_exception::PHPCRException;
pub use reference_many_collection::{ReferenceManyCollection, ReferenceType};
pub use referrers_collection::ReferrersCollection;
pub use unit_of_work::UnitOfWork;

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct PortExample;
