//! What each test file imports.
//!
//! Upstream: none

pub use std::slice;
pub use std::sync::Arc;

pub use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
pub use php2rs_doctrine_event_manager::EventListenerRegistry;
pub use php2rs_doctrine_persistence::ObjectManager;
pub use php2rs_doctrine_phpcr_odm::mapping::ClassMetadata;
pub use php2rs_doctrine_phpcr_odm::query::builder::{
    ConstraintMethods, OperandDynamicMethods, OperandMethods, OrderByMethods, QueryBuilder,
    SelectMethods, SourceFactory,
};
pub use php2rs_doctrine_phpcr_odm::repository::DocumentRepositoryInterface;
pub use php2rs_doctrine_phpcr_odm::tools::helper::TranslationConverter;
pub use php2rs_doctrine_phpcr_odm::translation::locale_chooser::LocaleChooserInterface;
pub use php2rs_doctrine_phpcr_odm::translation::translation_strategy::{
    AttributeTranslationStrategy, ChildTranslationStrategy, TranslationStrategyInterface,
};
pub use php2rs_doctrine_phpcr_odm::{DocumentManagerInterface, UnitOfWork, event};
pub use php2rs_phpcr_phpcr::{
    ItemInterface, NodeInterface, PropertyInterface, PropertyType, SessionInterface,
    WorkspaceInterface,
};
pub use php2rs_phpcr_phpcr_utils::{NodeHelper, UUIDHelper};
pub use rstest::rstest;

pub use super::TestResult;
pub use super::assertions::*;
pub use super::manager::*;
pub use super::mocks::*;
pub use super::php::*;
