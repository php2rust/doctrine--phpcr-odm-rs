//! The names of the properties of translated fields.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/AbstractTranslationStrategy.php

use std::fmt;
use std::sync::{Arc, RwLock, Weak};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::mapping::Mapping;
use crate::translation::LOCALE_NAMESPACE;

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\AbstractTranslationStrategy`.
pub struct AbstractTranslationStrategy {
    dm: Weak<dyn DocumentManagerInterface>,
    prefix: RwLock<String>,
    /// `ChildTranslationStrategy` overrides `getTranslatedPropertyName()`:
    /// the names stay as they are.
    keeps_names: bool,
}

impl fmt::Debug for AbstractTranslationStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AbstractTranslationStrategy")
            .field("prefix", &self.prefix)
            .field("keeps_names", &self.keeps_names)
            .finish_non_exhaustive()
    }
}

impl AbstractTranslationStrategy {
    pub(super) fn new(dm: Weak<dyn DocumentManagerInterface>, keeps_names: bool) -> Self {
        Self {
            dm,
            prefix: RwLock::new(LOCALE_NAMESPACE.to_owned()),
            keeps_names,
        }
    }

    /// `$this->dm`.
    pub fn dm(&self) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
        upgrade(&self.dm)
    }

    /// `$this->prefix`.
    pub fn prefix(&self) -> String {
        self.prefix.read().ignore_poison().clone()
    }

    /// `setPrefix()`: the namespace of the translated properties.
    pub fn set_prefix(&self, prefix: &str) {
        prefix.clone_into(&mut self.prefix.write().ignore_poison());
    }

    /// `getTranslatedPropertyName()`.
    pub fn get_translated_property_name(&self, locale: &str, property_name: &str) -> String {
        if self.keeps_names {
            property_name.to_owned()
        } else {
            format!("{}:{locale}-{property_name}", self.prefix())
        }
    }

    /// `getTranslatedPropertyNameAssoc()`: the names of the properties of
    /// an associative array.
    pub fn get_translated_property_name_assoc(&self, locale: &str, mapping: &Mapping) -> Mapping {
        ["property", "assoc", "assocNulls"]
            .into_iter()
            .fold(Mapping::new(), |names, key| {
                names.with(
                    key,
                    self.get_translated_property_name(locale, &mapping.string(key)),
                )
            })
    }
}
