//! The translation of documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/Translation.php

pub mod locale_chooser;
mod missing_translation_exception;
pub mod translation_strategy;

pub use missing_translation_exception::MissingTranslationException;

/// `Translation::LOCALE_NAMESPACE`: the prefix of the names of translated
/// properties and nodes.
pub const LOCALE_NAMESPACE: &str = "phpcr_locale";

/// `Translation::LOCALE_NAMESPACE_URI`.
pub const LOCALE_NAMESPACE_URI: &str =
    "http://www.doctrine-project.org/projects/phpcr_odm/phpcr_locale";
