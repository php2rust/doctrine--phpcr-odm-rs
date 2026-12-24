//! The ODM's `BadMethodCallException`.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/BadMethodCallException.php

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\BadMethodCallException`.
    BadMethodCallException, "Doctrine\\ODM\\PHPCR\\Exception\\BadMethodCallException", "BadMethodCallException"
}
