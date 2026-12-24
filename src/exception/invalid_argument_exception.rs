//! The ODM's `InvalidArgumentException`.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/InvalidArgumentException.php

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\InvalidArgumentException`.
    InvalidArgumentException, "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException", "InvalidArgumentException"
}
