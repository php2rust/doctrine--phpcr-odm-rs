//! What chooses the locale of a document.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/LocaleChooser/LocaleChooserInterface.php

#[expect(clippy::module_inception, reason = "the name of the PHP class")]
mod locale_chooser;

use std::fmt;

use indexmap::IndexMap;
pub use locale_chooser::LocaleChooser;
use php2rs_compatibility_tools::value::{Object, Thrown};

use crate::mapping::ClassMetadataInfo;

/// The fallback locales of each locale, in the order of preference.
pub type LocalePreference = IndexMap<String, Vec<String>>;

/// `Doctrine\ODM\PHPCR\Translation\LocaleChooser\LocaleChooserInterface`.
pub trait LocaleChooserInterface: fmt::Debug + Send + Sync {
    /// Sets the fallback locales of every locale.
    fn set_locale_preference(&self, locale_preference: LocalePreference) -> Result<(), Thrown>;

    /// Sets the fallback locales of one locale. The old ones stay behind
    /// the new ones unless `replace` is set.
    fn set_fallback_locales(&self, locale: &str, order: Vec<String>, replace: bool);

    /// The fallback locales of `for_locale`, or of the current locale.
    fn get_fallback_locales(
        &self,
        document: Option<&Object>,
        metadata: &ClassMetadataInfo,
        for_locale: Option<&str>,
    ) -> Result<Vec<String>, Thrown>;

    /// The current locale.
    fn get_locale(&self) -> String;

    /// Sets the current locale.
    fn set_locale(&self, locale: &str) -> Result<(), Thrown>;

    /// The default locale and its fallback locales.
    fn get_default_locales_order(&self) -> Vec<String>;

    /// The default locale.
    fn get_default_locale(&self) -> String;
}
