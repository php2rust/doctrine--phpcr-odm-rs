//! A translation that does not exist.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/MissingTranslationException.php

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Translation\MissingTranslationException`.
    MissingTranslationException,
    "Doctrine\\ODM\\PHPCR\\Translation\\MissingTranslationException",
    "Doctrine\\ODM\\PHPCR\\PHPCRException"
}
