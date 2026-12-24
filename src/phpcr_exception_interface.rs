//! `PHPCRExceptionInterface`, which every exception class of the ODM
//! implements, and what `catch` does with the ODM's classes.
//!
//! An exception is a `php2rs_compatibility_tools::value::Thrown`, which has the name of its class.
//! Each class is a type that implements phpcr's
//! [`ExceptionClass`](php2rs_phpcr_phpcr::ExceptionClass).
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/PHPCRExceptionInterface.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::php_reflection;
use php2rs_phpcr_phpcr::exception;

use crate::class_table;

/// `Doctrine\ODM\PHPCR\PHPCRExceptionInterface`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\PHPCRExceptionInterface";

/// `$thrown instanceof PHPCRExceptionInterface`.
pub fn is_phpcr_exception(thrown: &Thrown) -> bool {
    class_table::register();
    php_reflection::is_a(&thrown.class, CLASS)
}

/// `catch (\Exception $e)`: true for every class that is not an `Error`.
pub fn is_exception(thrown: &Thrown) -> bool {
    !exception::is_a(&thrown.class, "Error")
}

/// Declares an exception class of the ODM.
macro_rules! exception_class {
    ($(#[$meta:meta])* $name:ident, $class:literal, $parent:literal) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy)]
        pub struct $name;

        impl ::php2rs_phpcr_phpcr::ExceptionClass for $name {
            const CLASS: &str = $class;
            const PARENT: &str = $parent;

            fn is_class_of(thrown: &::php2rs_compatibility_tools::value::Thrown) -> bool {
                $crate::class_table::register();
                ::php2rs_phpcr_phpcr::exception::is_a(&thrown.class, Self::CLASS)
            }
        }
    };
}
pub(crate) use exception_class;
