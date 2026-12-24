//! Stores the translations in properties of the same node, with the locale
//! in their names.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/AttributeTranslationStrategy.php

use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, QueryObjectModelFactoryInterface, SourceInterface,
};
use php2rs_phpcr_phpcr::{ExceptionClass, Filter, NodeInterface};

use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::object::key_text;
use crate::phpcr_exception::PHPCRException;
use crate::translation::translation_strategy::{
    AbstractTranslationStrategy, TranslationStrategyInterface,
};

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\AttributeTranslationStrategy`.
#[derive(Debug)]
pub struct AttributeTranslationStrategy {
    names: AbstractTranslationStrategy,
}

pub(super) fn mapping<'a>(
    metadata: &'a ClassMetadataInfo,
    field: &str,
) -> Result<&'a Mapping, Thrown> {
    metadata.mappings.get(field).ok_or_else(|| {
        Thrown::new(
            "TypeError",
            format!(
                "The field \"{field}\" of \"{}\" has no mapping",
                metadata.name
            ),
            0,
        )
    })
}

impl AttributeTranslationStrategy {
    /// `AttributeTranslationStrategy::NAME`.
    pub const NAME: &str = "attribute";

    /// `AttributeTranslationStrategy::NULLFIELDS`: the end of the name of
    /// the property that lists the fields that are `null`.
    pub const NULLFIELDS: &str = "nullfields";

    /// `new AttributeTranslationStrategy($dm)`.
    pub fn new(dm: Weak<dyn DocumentManagerInterface>) -> Self {
        Self {
            names: AbstractTranslationStrategy::new(dm, false),
        }
    }

    /// The parent part of a `ChildTranslationStrategy`.
    pub(super) fn for_child(dm: Weak<dyn DocumentManagerInterface>) -> Self {
        Self {
            names: AbstractTranslationStrategy::new(dm, true),
        }
    }

    /// The methods of `AbstractTranslationStrategy`.
    pub const fn names(&self) -> &AbstractTranslationStrategy {
        &self.names
    }

    /// `setPrefix()`.
    pub fn set_prefix(&self, prefix: &str) {
        self.names.set_prefix(prefix);
    }

    /// `getTranslatedPropertyName()`.
    pub fn get_translated_property_name(&self, locale: &str, property_name: &str) -> String {
        self.names
            .get_translated_property_name(locale, property_name)
    }

    /// No `-`, to avoid name clashes.
    fn null_fields_name(&self, locale: &str) -> String {
        format!("{}:{locale}{}", self.names.prefix(), Self::NULLFIELDS)
    }

    /// `checkHasFields()`: the node has a translation in that locale.
    fn check_has_fields(
        &self,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<bool, Thrown> {
        if node.has_property(&self.null_fields_name(locale))? {
            return Ok(true);
        }
        for field in &metadata.translatable_fields {
            let property = mapping(metadata, field)?.property();
            if node.has_property(&self.get_translated_property_name(locale, &property))? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl TranslationStrategyInterface for AttributeTranslationStrategy {
    fn save_translation(
        &self,
        data: &PhpArray,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<(), Thrown> {
        let Some(locale) = locale else {
            return Err(PHPCRException::thrown("locale may not be null"));
        };

        // No need to validate the non-nullable condition: the unit of work
        // does that for all fields.
        let mut null_fields: Vec<Value> = Vec::new();
        for (field, value) in data.iter() {
            let mapping = mapping(metadata, &key_text(field))?;
            let property = mapping.property();
            let name = self.get_translated_property_name(locale, &property);
            let mut value = value.clone();
            if mapping.is_truthy("multivalue") && value.is_truthy() {
                let mut values = to_array(&value);
                if !mapping.get("assoc").is_null() {
                    let names = self
                        .names
                        .get_translated_property_name_assoc(locale, mapping);
                    values = self
                        .names
                        .dm()?
                        .get_unit_of_work()
                        .process_assoc(node, &names, &values)?;
                }
                value = Value::Array(values);
            }
            node.set_property(&name, &value, None)?;
            if value.is_null() {
                null_fields.push(Value::from(property));
            }
        }

        let null_fields = if null_fields.is_empty() {
            Value::Null
        } else {
            Value::Array(PhpArray::list(null_fields))
        };
        node.set_property(&self.null_fields_name(locale), &null_fields, None)
            .map(drop)
    }

    fn load_translation(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<bool, Thrown> {
        if !self.check_has_fields(node, metadata, locale)? {
            return Ok(false);
        }

        let properties = node.get_properties_values(None, false)?;

        // We have a translation, now update the document fields.
        for field in &metadata.translatable_fields {
            let mapping = mapping(metadata, field)?;
            let name = self.get_translated_property_name(locale, &mapping.property());
            let is_multivalue = mapping.get("multivalue").identical(&Value::Bool(true));
            let value = if node.has_property(&name)? {
                let value = node.get_property_value(&name, None)?;
                if !is_multivalue {
                    value
                } else if mapping.get("assoc").is_null() {
                    Value::Array(to_array(&value))
                } else {
                    let names = self
                        .names
                        .get_translated_property_name_assoc(locale, mapping);
                    let uow = self.names.dm()?.get_unit_of_work();
                    Value::Array(uow.create_assoc(&properties, &names))
                }
            } else if mapping.is_truthy("multivalue") {
                // A null field or a missing field.
                Value::Array(PhpArray::new())
            } else {
                Value::Null
            };
            metadata.set_field_value(document, field, value)?;
        }
        Ok(true)
    }

    fn remove_all_translations(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        for locale in self.get_locales_for(document, node, metadata)? {
            for field in &metadata.translatable_fields {
                let property = mapping(metadata, field)?.property();
                node.set_property(
                    &self.get_translated_property_name(&locale, &property),
                    &Value::Null,
                    None,
                )?;
            }
        }
        Ok(())
    }

    fn remove_translation(
        &self,
        _document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<(), Thrown> {
        for field in &metadata.translatable_fields {
            let mapping = mapping(metadata, field)?;
            let name = self.get_translated_property_name(locale, &mapping.property());
            if !node.has_property(&name)? {
                continue;
            }
            node.get_property(&name)?.remove()?;
            if mapping.get("multivalue").identical(&Value::Bool(true))
                && !mapping.get("assoc").is_null()
            {
                let names = self
                    .names
                    .get_translated_property_name_assoc(locale, mapping);
                self.names
                    .dm()?
                    .get_unit_of_work()
                    .remove_assoc(node, &names)?;
            }
        }
        let null_fields = self.null_fields_name(locale);
        if node.has_property(&null_fields)? {
            node.set_property(&null_fields, &Value::Null, None)?;
        }
        Ok(())
    }

    fn get_locales_for(
        &self,
        _document: &Object,
        node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
    ) -> Result<Vec<String>, Thrown> {
        let prefix = self.names.prefix();
        let filter = Filter::from(format!("{prefix}:*"));
        let start = format!("{prefix}:");
        let mut locales: Vec<String> = Vec::new();
        for property in node.get_properties(Some(&filter))? {
            let (_, property) = property?;
            if let Some(locale) = locale_of(&property.get_name()?, &start)
                && !locales.contains(&locale)
            {
                locales.push(locale);
            }
        }
        Ok(locales)
    }

    fn get_translated_property_path(
        &self,
        alias: &str,
        property_name: &str,
        locale: &str,
    ) -> (String, String) {
        (
            alias.to_owned(),
            self.get_translated_property_name(locale, property_name),
        )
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

/// The first group of `/$start([a-zA-Z1-9_]+)-/` (upstream's class has no
/// zero).
fn locale_of(name: &str, start: &str) -> Option<String> {
    name.match_indices(start).find_map(|(position, _)| {
        let rest = name.get(position + start.len()..)?;
        let end = rest
            .find(|c: char| !matches!(c, 'a'..='z' | 'A'..='Z' | '1'..='9' | '_'))
            .filter(|&end| end > 0 && rest[end..].starts_with('-'))?;
        rest.get(..end).map(str::to_owned)
    })
}
