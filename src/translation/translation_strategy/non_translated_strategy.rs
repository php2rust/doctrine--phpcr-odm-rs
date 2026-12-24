//! Stores the fields without a translation, for a document that is
//! converted to one without translations.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/NonTranslatedStrategy.php

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, QueryObjectModelFactoryInterface, SourceInterface,
};
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface};

use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::mapping::ClassMetadataInfo;
use crate::object::key_text;
use crate::phpcr_exception::PHPCRException;
use crate::translation::translation_strategy::TranslationStrategyInterface;
use crate::translation::translation_strategy::attribute_translation_strategy::mapping;

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\NonTranslatedStrategy`.
pub struct NonTranslatedStrategy {
    dm: Weak<dyn DocumentManagerInterface>,
}

impl fmt::Debug for NonTranslatedStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NonTranslatedStrategy")
            .finish_non_exhaustive()
    }
}

fn no_sense() -> Thrown {
    PHPCRException::thrown("This makes no sense with the NonTranslatedStrategy")
}

impl NonTranslatedStrategy {
    /// `NonTranslatedStrategy::NAME`.
    pub const NAME: &str = "none";

    /// `new NonTranslatedStrategy($dm)`.
    pub const fn new(dm: Weak<dyn DocumentManagerInterface>) -> Self {
        Self { dm }
    }
}

impl TranslationStrategyInterface for NonTranslatedStrategy {
    fn save_translation(
        &self,
        data: &PhpArray,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        _locale: Option<&str>,
    ) -> Result<(), Thrown> {
        for (field, value) in data.iter() {
            let mapping = mapping(metadata, &key_text(field))?;
            let mut value = value.clone();
            if mapping.is_truthy("multivalue") && value.is_truthy() {
                let mut values = to_array(&value);
                if !mapping.get("assoc").is_null() {
                    values = upgrade(&self.dm)?
                        .get_unit_of_work()
                        .process_assoc(node, mapping, &values)?;
                }
                value = Value::Array(values);
            }
            node.set_property(&mapping.property(), &value, None)?;
        }
        Ok(())
    }

    fn load_translation(
        &self,
        _document: &Object,
        _node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
        _locale: &str,
    ) -> Result<bool, Thrown> {
        Err(no_sense())
    }

    fn remove_all_translations(
        &self,
        _document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        for field in &metadata.translatable_fields {
            node.set_property(&mapping(metadata, field)?.property(), &Value::Null, None)?;
        }
        Ok(())
    }

    fn remove_translation(
        &self,
        _document: &Object,
        _node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
        _locale: &str,
    ) -> Result<(), Thrown> {
        Err(no_sense())
    }

    fn get_locales_for(
        &self,
        _document: &Object,
        _node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
    ) -> Result<Vec<String>, Thrown> {
        Err(no_sense())
    }

    fn get_translated_property_path(
        &self,
        alias: &str,
        property_name: &str,
        _locale: &str,
    ) -> (String, String) {
        (alias.to_owned(), property_name.to_owned())
    }

    fn alter_query_for_translation(
        &self,
        _qomf: &dyn QueryObjectModelFactoryInterface,
        _selector: &mut Arc<dyn SourceInterface>,
        _constraint: &mut Option<Arc<dyn ConstraintInterface>>,
        _alias: &str,
        _locale: &str,
    ) -> Result<(), Thrown> {
        Ok(())
    }
}
