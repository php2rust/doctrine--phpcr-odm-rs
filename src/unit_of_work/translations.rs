//! Binds, loads and stores the translations of documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::proxy::Proxy;
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface, PathNotFoundException};

use super::{
    DocumentState, UnitOfWork, elements, is_uninitialized, mapping_of, object_of, oid, persistent,
    text_of,
};
use crate::event;
use crate::exception::{InvalidArgumentException, RuntimeException};
use crate::mapping::class_metadata::CASCADE_TRANSLATION;
use crate::mapping::{ClassMetadataInfo, Mapping};
use crate::object::{as_proxy, key_text};
use crate::phpcr_exception::PHPCRException;
use crate::phpcr_exception_interface::is_exception;
use crate::translation::MissingTranslationException;
use crate::translation::translation_strategy::TranslationStrategyInterface;

impl UnitOfWork {
    /// `bindTranslation()`: takes the translated fields of a managed
    /// document as the translation in the locale.
    pub fn bind_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        if self.get_document_state(document)? != DocumentState::Managed {
            return Err(InvalidArgumentException::thrown(format!(
                "Document has to be managed to be able to bind a translation {}",
                self.describe(document)?
            )));
        }
        let class = self.metadata_of(document)?;
        if !self.is_document_translatable(&class) {
            return Err(PHPCRException::thrown(format!(
                "This document is not translatable, do not use bindTranslation: {}",
                self.describe(document)?
            )));
        }
        if self.get_current_locale(document, None)?.as_deref() != Some(locale)
            && self
                .get_locales_for(document)?
                .iter()
                .any(|known| known == locale)
        {
            return Err(RuntimeException::thrown(format!(
                "Translation \"{locale}\" already exists for \"{}\". First load this translation if you want to change it, or remove the existing translation.",
                self.describe(document)?
            )));
        }
        self.do_bind_translation(document, locale, &class)
    }

    pub(super) fn do_bind_translation(
        &self,
        document: &Object,
        locale: &str,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        let id = oid(document);
        let is_new = !self.with(|state| {
            state
                .document_translations
                .get(&id)
                .and_then(|translations| translations.get(locale)?.as_ref())
                .is_some_and(|data| !data.is_empty())
        });
        // Without a subscriber for new translations, those for updates are
        // called.
        let has_create = is_new
            && self
                .event_listeners_invoker
                .get_subscribed_systems(metadata, event::PRE_CREATE_TRANSLATION)
                != event::INVOKE_NONE;
        let event_name = if has_create {
            event::PRE_CREATE_TRANSLATION
        } else {
            event::PRE_UPDATE_TRANSLATION
        };
        self.fire(metadata, event_name, document)?;

        self.set_locale(document, metadata, Some(locale))?;
        for field_name in &metadata.translatable_fields {
            let value = metadata.get_field_value(document, field_name)?;
            self.with(|state| {
                state
                    .document_translations
                    .entry(id)
                    .or_default()
                    .entry(locale.to_owned())
                    .or_default()
                    .get_or_insert_default()
                    .insert(field_name.as_str(), value);
            });
        }
        Ok(())
    }

    /// `getLocalesFor()`: the locales of the stored and the bound
    /// translations.
    ///
    /// # Errors
    ///
    /// `MissingTranslationException` for a document without translated
    /// fields.
    pub fn get_locales_for(&self, document: &Object) -> Result<Vec<String>, Thrown> {
        let metadata = self.metadata_of(document)?;
        if !self.is_document_translatable(&metadata) {
            return Err(MissingTranslationException::thrown(format!(
                "This document is not translatable: : {}",
                self.describe(document)?
            )));
        }
        let mut locales = if self.contains(document) {
            let stored = || {
                let node = self
                    .session
                    .get_node(&self.get_document_id(document)?, -1)?;
                self.strategy(&metadata)?
                    .get_locales_for(document, &node, &metadata)
            };
            match stored() {
                Ok(locales) => locales,
                Err(error) if PathNotFoundException::is_class_of(&error) => Vec::new(),
                Err(error) => return Err(error),
            }
        } else {
            Vec::new()
        };
        self.with(|state| {
            let translations = state.document_translations.get(&oid(document));
            for (locale, data) in translations.into_iter().flatten() {
                let has_data = data.as_ref().is_some_and(|data| !data.is_empty());
                match locales.iter().position(|known| known == locale) {
                    None if has_data => locales.push(locale.clone()),
                    Some(position) if !has_data => {
                        locales.remove(position);
                    }
                    _ => {}
                }
            }
        });
        Ok(locales)
    }

    fn strategy(
        &self,
        metadata: &ClassMetadataInfo,
    ) -> Result<Arc<dyn TranslationStrategyInterface>, Thrown> {
        self.dm()?
            .get_translation_strategy(metadata.translator.as_deref().unwrap_or_default())
    }

    pub(super) fn do_save_translation(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        if !self.is_document_translatable(metadata) {
            return Ok(());
        }
        let id = oid(document);
        let translations = self
            .with(|state| state.document_translations.get(&id).cloned())
            .unwrap_or_default();
        if translations.is_empty() {
            return Ok(());
        }
        let strategy = self.strategy(metadata)?;
        for (locale, data) in translations {
            if let Some(data) = data.filter(|data| !data.is_empty()) {
                for (field_name, value) in data.iter() {
                    self.set_original_translation(
                        id,
                        &locale,
                        &key_text(field_name),
                        value.clone(),
                    );
                }
                strategy.save_translation(&data, node, metadata, Some(&locale))?;
            } else {
                strategy.remove_translation(document, node, metadata, &locale)?;
                self.fire(metadata, event::POST_REMOVE_TRANSLATION, document)?;
            }
        }
        Ok(())
    }

    fn set_original_translation(&self, id: i64, locale: &str, field_name: &str, value: Value) {
        self.with(|state| {
            state
                .original_translated_data
                .entry(id)
                .or_default()
                .entry(locale.to_owned())
                .or_default()
                .insert(field_name, value);
        });
    }

    /// Sets the fields to a translation that is not stored yet: whether
    /// there is one.
    fn do_load_pending_translation(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<bool, Thrown> {
        let Some(translation) = self.with(|state| {
            state
                .document_translations
                .get(&oid(document))?
                .get(locale)
                .cloned()
        }) else {
            return Ok(false);
        };
        let translation = translation.unwrap_or_default();
        for field_name in &metadata.translatable_fields {
            let value = translation
                .get(&Key::from(field_name.as_str()))
                .cloned()
                .unwrap_or(Value::Null);
            metadata.set_field_value(document, field_name, value)?;
        }
        Ok(true)
    }

    /// Sets the fields to a stored translation: the locale that it has.
    #[expect(clippy::fn_params_excessive_bools, reason = "the parameters of PHP")]
    fn do_load_database_translation(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        locale: &str,
        fallback: bool,
        refresh: bool,
    ) -> Result<String, Thrown> {
        let strategy = self.strategy(metadata)?;
        let id = self.get_document_id(document)?;
        let load = || -> Result<(Arc<dyn NodeInterface>, bool), Thrown> {
            let node = self.session.get_node(&id, -1)?;
            let is_loaded = strategy.load_translation(document, &node, metadata, locale)?;
            Ok((node, is_loaded))
        };
        let node = match load() {
            Ok((_, true)) => return Ok(locale.to_owned()),
            Ok((node, false)) => Some(node),
            // The document is not stored yet.
            Err(error) if PathNotFoundException::is_class_of(&error) => None,
            Err(error) => return Err(error),
        };
        if !fallback {
            return Err(MissingTranslationException::thrown(format!(
                "Document {id} has no translation {locale} and fallback was not active"
            )));
        }

        let locales = self
            .dm()?
            .get_locale_chooser_strategy()?
            .get_fallback_locales(Some(document), metadata, Some(locale))?;
        for desired in locales {
            let is_current = !refresh
                && self.with(|state| {
                    state
                        .document_locales
                        .get(&oid(document))
                        .is_some_and(|locales| locales.current.as_ref() == Some(&desired))
                });
            if is_current || self.do_load_pending_translation(document, metadata, &desired)? {
                return Ok(desired);
            }
            if let Some(node) = &node
                && strategy.load_translation(document, node, metadata, &desired)?
            {
                return Ok(desired);
            }
        }

        // There is no translation at all.
        for field_name in &metadata.translatable_fields {
            let value = if mapping_of(metadata, field_name)?.is_truthy("multivalue") {
                Value::Array(PhpArray::new())
            } else {
                Value::Null
            };
            metadata.set_field_value(document, field_name, value)?;
        }
        Ok(locale.to_owned())
    }

    /// `doLoadTranslation()`: sets the translated fields to the values of
    /// the locale, by default the current one.
    ///
    /// # Errors
    ///
    /// `MissingTranslationException` when there is no translation in the
    /// locale and `fallback` is false.
    #[expect(clippy::fn_params_excessive_bools, reason = "the parameters of PHP")]
    pub fn do_load_translation(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        locale: Option<&str>,
        fallback: bool,
        refresh: bool,
    ) -> Result<(), Thrown> {
        if !self.is_document_translatable(metadata) {
            return Ok(());
        }
        let id = oid(document);
        let current = self.get_current_locale(document, Some(metadata))?;
        let locale = match locale {
            Some(locale) if current.as_deref() != Some(locale) => locale.to_owned(),
            _ => {
                let current = current.unwrap_or_default();
                let is_loaded = self.with(|state| {
                    state
                        .document_translations
                        .get(&id)
                        .is_some_and(|translations| translations.contains_key(&current))
                });
                if !refresh && is_loaded {
                    return Ok(());
                }
                current
            }
        };
        let locale_used =
            if !refresh && self.do_load_pending_translation(document, metadata, &locale)? {
                locale.clone()
            } else {
                self.do_load_database_translation(document, metadata, &locale, fallback, refresh)?
            };
        self.do_bind_translation(document, &locale_used, metadata)?;
        for field_name in &metadata.translatable_fields {
            let value = metadata.get_field_value(document, field_name)?;
            self.set_original_translation(id, &locale_used, field_name, value.clone());
            self.set_original(id, field_name, value);
        }

        let ones = metadata
            .parent_mapping
            .iter()
            .chain(&metadata.child_mappings);
        for field_name in ones {
            let related = metadata.get_field_value(document, field_name)?;
            if related.is_truthy() {
                let mapping = mapping_of(metadata, field_name)?;
                self.cascade_do_load_translation(
                    object_of(
                        &related,
                        "cascadeDoLoadTranslation(): Argument #1 ($document)",
                    )?,
                    mapping,
                    &locale,
                )?;
            }
        }
        let many = metadata
            .children_mappings
            .iter()
            .chain(&metadata.reference_mappings)
            .chain(&metadata.referrers_mappings);
        for field_name in many {
            let related = metadata.get_field_value(document, field_name)?;
            let mapping = mapping_of(metadata, field_name)?;
            if let Some(collection) =
                persistent(&related).filter(|collection| !collection.is_initialized())
            {
                collection.set_locale(Some(&locale));
            } else if super::is_collection(&related) {
                for related in elements(&related)?.values() {
                    self.cascade_do_load_translation(
                        object_of(
                            related,
                            "cascadeDoLoadTranslation(): Argument #1 ($document)",
                        )?,
                        mapping,
                        &locale,
                    )?;
                }
            } else if related.is_truthy() {
                self.cascade_do_load_translation(
                    object_of(
                        &related,
                        "cascadeDoLoadTranslation(): Argument #1 ($document)",
                    )?,
                    mapping,
                    &locale,
                )?;
            }
        }
        self.fire(metadata, event::POST_LOAD_TRANSLATION, document)
    }

    fn cascade_do_load_translation(
        &self,
        document: &Object,
        mapping: &Mapping,
        locale: &str,
    ) -> Result<(), Thrown> {
        if !mapping.cascades(CASCADE_TRANSLATION) {
            return Ok(());
        }
        let class = self.metadata_of(document)?;
        if is_uninitialized(document) {
            return self.set_locale(document, &class, Some(locale));
        }
        if self.is_document_translatable(&class)
            && self.get_current_locale(document, Some(&class))?.as_deref() != Some(locale)
        {
            match self.do_load_translation(document, &class, Some(locale), true, false) {
                Err(error) if !is_exception(&error) => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }

    /// `removeTranslation()`: removes the translation on the next flush.
    pub fn remove_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        let metadata = self.metadata_of(document)?;
        self.fire(&metadata, event::PRE_REMOVE_TRANSLATION, document)?;
        if !self.is_document_translatable(&metadata) {
            return Ok(());
        }
        if self.get_locales_for(document)?.len() == 1 {
            return Err(PHPCRException::thrown(
                "The last translation of a translatable document may not be removed",
            ));
        }
        if let Some(proxy) = as_proxy(document) {
            proxy.load()?;
        }
        self.with(|state| {
            state
                .document_translations
                .entry(oid(document))
                .or_default()
                .insert(locale.to_owned(), None)
        });
        self.set_locale(document, &metadata, None)
    }

    pub(super) fn is_translation_removed(&self, id: i64, locale: &str) -> bool {
        self.with(|state| {
            state
                .document_translations
                .get(&id)
                .and_then(|translations| translations.get(locale))
                .is_some_and(|data| data.as_ref().is_none_or(PhpArray::is_empty))
        })
    }

    pub(super) fn do_remove_all_translations(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        if !self.is_document_translatable(metadata) {
            return Ok(());
        }
        let node = self
            .session
            .get_node(&self.get_document_id(document)?, -1)?;
        self.strategy(metadata)?
            .remove_all_translations(document, &node, metadata)
    }

    pub(super) fn set_locale(
        &self,
        document: &Object,
        metadata: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<(), Thrown> {
        if !self.is_document_translatable(metadata) {
            return Ok(());
        }
        self.with(|state| {
            state
                .document_locales
                .entry(oid(document))
                .or_insert_with(|| super::Locales {
                    original: locale.map(str::to_owned),
                    current: None,
                })
                .current = locale.map(str::to_owned);
        });
        match &metadata.locale_mapping {
            Some(field_name) if !is_uninitialized(document) => metadata.set_field_value(
                document,
                field_name,
                locale.map_or(Value::Null, Value::from),
            ),
            _ => Ok(()),
        }
    }

    /// `getCurrentLocale()`: `None` for a document without translated
    /// fields.
    pub fn get_current_locale(
        &self,
        document: &Object,
        metadata: Option<&ClassMetadataInfo>,
    ) -> Result<Option<String>, Thrown> {
        let loaded;
        let metadata = if let Some(metadata) = metadata {
            metadata
        } else {
            loaded = self.metadata_of(document)?;
            &loaded
        };
        if !self.is_document_translatable(metadata) {
            return Ok(None);
        }
        if let Some(field_name) = &metadata.locale_mapping
            && !is_uninitialized(document)
        {
            let locale = metadata.get_field_value(document, field_name)?;
            if locale.is_truthy() {
                return text_of(&locale).map(Some);
            }
        }
        let current = self.with(|state| {
            state
                .document_locales
                .get(&oid(document))
                .and_then(|locales| locales.current.clone())
        });
        match current {
            Some(locale) => Ok(Some(locale)),
            None => Ok(Some(self.dm()?.get_locale_chooser_strategy()?.get_locale())),
        }
    }

    /// `isDocumentTranslatable()`: whether the class has translated fields
    /// and a strategy for them.
    #[expect(clippy::unused_self, reason = "a method of upstream's class")]
    pub fn is_document_translatable(&self, metadata: &ClassMetadataInfo) -> bool {
        metadata
            .translator
            .as_deref()
            .is_some_and(|translator| !translator.is_empty() && translator != "0")
            && !metadata.translatable_fields.is_empty()
    }
}
