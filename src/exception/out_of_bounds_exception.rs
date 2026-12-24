//! The ODM's `OutOfBoundsException`.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Exception/OutOfBoundsException.php

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Exception\OutOfBoundsException`.
    OutOfBoundsException, "Doctrine\\ODM\\PHPCR\\Exception\\OutOfBoundsException", "OutOfBoundsException"
}
