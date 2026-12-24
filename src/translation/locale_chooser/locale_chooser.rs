//! Chooses the locales from a table.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/LocaleChooser/LocaleChooser.php

use std::iter;
use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::mapping::ClassMetadataInfo;
use crate::translation::MissingTranslationException;
use crate::translation::locale_chooser::{LocaleChooserInterface, LocalePreference};

#[derive(Debug, Default)]
struct State {
    locale_preference: LocalePreference,
    locale: Option<String>,
    default_locale: String,
}

impl State {
    fn locale(&self) -> &str {
        self.locale
            .as_deref()
            .filter(|locale| !matches!(*locale, "" | "0"))
            .unwrap_or(&self.default_locale)
    }
}

/// `Doctrine\ODM\PHPCR\Translation\LocaleChooser\LocaleChooser`.
#[derive(Debug)]
pub struct LocaleChooser {
    state: RwLock<State>,
}

impl LocaleChooser {
    /// `new LocaleChooser($localePreference, $defaultLocale)`.
    pub fn new(locale_preference: LocalePreference, default_locale: &str) -> Result<Self, Thrown> {
        let chooser = Self {
            state: RwLock::default(),
        };
        chooser
            .set_locale_preference_and_default_locale(locale_preference, default_locale)
            .map(|()| chooser)
    }

    fn read(&self) -> RwLockReadGuard<'_, State> {
        self.state.read().ignore_poison()
    }

    fn write(&self) -> RwLockWriteGuard<'_, State> {
        self.state.write().ignore_poison()
    }

    /// `setLocalePreferenceAndDefaultLocale()`.
    pub fn set_locale_preference_and_default_locale(
        &self,
        locale_preference: LocalePreference,
        default_locale: &str,
    ) -> Result<(), Thrown> {
        default_locale.clone_into(&mut self.write().default_locale);
        self.set_locale_preference(locale_preference)
    }
}

impl LocaleChooserInterface for LocaleChooser {
    fn set_locale_preference(&self, locale_preference: LocalePreference) -> Result<(), Thrown> {
        let mut state = self.write();
        if !locale_preference.contains_key(&state.default_locale) {
            return Err(MissingTranslationException::thrown(format!(
                "The supplied list of locales does not contain '{}'",
                state.default_locale
            )));
        }
        state.locale_preference = locale_preference;
        drop(state);
        Ok(())
    }

    fn set_fallback_locales(&self, locale: &str, mut order: Vec<String>, replace: bool) {
        let mut state = self.write();
        if !replace && let Some(old_locales) = state.locale_preference.get(locale) {
            for old_locale in old_locales {
                if !order.contains(old_locale) {
                    order.push(old_locale.clone());
                }
            }
        }
        state.locale_preference.insert(locale.to_owned(), order);
    }

    /// `document` and `metadata` are not used.
    fn get_fallback_locales(
        &self,
        _document: Option<&Object>,
        _metadata: &ClassMetadataInfo,
        for_locale: Option<&str>,
    ) -> Result<Vec<String>, Thrown> {
        let state = self.read();
        let Some(for_locale) = for_locale else {
            return Ok(state
                .locale_preference
                .get(state.locale())
                .cloned()
                .unwrap_or_default());
        };
        state
            .locale_preference
            .get(for_locale)
            .cloned()
            .ok_or_else(|| {
                MissingTranslationException::thrown(format!(
                    "There is no language fallback for language '{for_locale}'"
                ))
            })
    }

    fn get_default_locales_order(&self) -> Vec<String> {
        let state = self.read();
        let fallback = state.locale_preference.get(&state.default_locale);
        iter::once(&state.default_locale)
            .chain(fallback.into_iter().flatten())
            .cloned()
            .collect()
    }

    fn get_locale(&self) -> String {
        self.read().locale().to_owned()
    }

    /// Strips the region from a locale that is not in the table.
    fn set_locale(&self, locale: &str) -> Result<(), Thrown> {
        let mut state = self.write();
        let mut chosen = locale;
        if !state.locale_preference.contains_key(locale) {
            chosen = locale.get(..2).unwrap_or(locale);
            if state
                .locale_preference
                .get(chosen)
                .is_none_or(Vec::is_empty)
            {
                return Err(MissingTranslationException::thrown(format!(
                    "The locale '{locale}' is not present in the list of available locales"
                )));
            }
        }
        state.locale = Some(chosen.to_owned());
        drop(state);
        Ok(())
    }

    fn get_default_locale(&self) -> String {
        self.read().default_locale.clone()
    }
}
