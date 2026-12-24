//! Where the ODM stores the translated fields of a document.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/TranslationStrategyInterface.php

mod abstract_translation_strategy;
mod attribute_translation_strategy;
mod child_translation_strategy;
mod non_translated_strategy;
mod translation_nodes_warmer;

use std::sync::Arc;

pub use abstract_translation_strategy::AbstractTranslationStrategy;
pub use attribute_translation_strategy::AttributeTranslationStrategy;
pub use child_translation_strategy::ChildTranslationStrategy;
pub use non_translated_strategy::NonTranslatedStrategy;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown};
use php2rs_phpcr_phpcr::NodeInterface;
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, QueryObjectModelFactoryInterface, SourceInterface,
};
pub use translation_nodes_warmer::TranslationNodesWarmer;

use crate::mapping::ClassMetadataInfo;

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\TranslationStrategyInterface`.
pub trait TranslationStrategyInterface: Send + Sync {
    /// Writes the translated fields: `data` has the value of each field.
    fn save_translation(
        &self,
        data: &PhpArray,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<(), Thrown>;

    /// Writes the translation into the fields of the document: `false` when
    /// there is no translation in that locale.
    fn load_translation(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<bool, Thrown>;

    /// Removes the translations in all locales.
    fn remove_all_translations(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown>;

    /// Removes the translation in one locale.
    fn remove_translation(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<(), Thrown>;

    /// The locales that the document has translations in.
    fn get_locales_for(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<Vec<String>, Thrown>;

    /// The selector and the property of a translated field in a query.
    fn get_translated_property_path(
        &self,
        alias: &str,
        property_name: &str,
        locale: &str,
    ) -> (String, String);

    /// Changes a query so that it can reach the translated fields.
    fn alter_query_for_translation(
        &self,
        qomf: &dyn QueryObjectModelFactoryInterface,
        selector: &mut Arc<dyn SourceInterface>,
        constraint: &mut Option<Arc<dyn ConstraintInterface>>,
        alias: &str,
        locale: &str,
    ) -> Result<(), Thrown>;

    /// `$strategy instanceof TranslationNodesWarmer`.
    fn as_nodes_warmer(&self) -> Option<&dyn TranslationNodesWarmer> {
        None
    }
}
