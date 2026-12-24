//! Declares the ODM's classes and interfaces in persistence's class
//! registry, which `instanceof` and reflection use.
//!
//! PHP's autoloader does this on the first use of a class. Here the entry
//! points of the ODM call [`register`].
//!
//! Upstream: none

use std::sync::Once;

use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo};
use php2rs_phpcr_phpcr::exception;

use crate::{document, document_repository, phpcr_exception_interface};

/// PHP's own exception classes that persistence does not declare.
const SPL_EXCEPTIONS: &[(&str, &str)] = &[
    ("BadFunctionCallException", "LogicException"),
    ("BadMethodCallException", "BadFunctionCallException"),
    ("OutOfBoundsException", "RuntimeException"),
];

/// The exception classes that implement `PHPCRExceptionInterface`, with
/// their parents.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("Doctrine\\ODM\\PHPCR\\PHPCRException", "Exception"),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\BadMethodCallException",
        "BadMethodCallException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException",
        "InvalidArgumentException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\OutOfBoundsException",
        "OutOfBoundsException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException",
        "RuntimeException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\ClassMismatchException",
        "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Exception\\CascadeException",
        "Doctrine\\ODM\\PHPCR\\PHPCRException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Id\\IdException",
        "Doctrine\\ODM\\PHPCR\\PHPCRException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Translation\\MissingTranslationException",
        "Doctrine\\ODM\\PHPCR\\PHPCRException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Query\\QueryException",
        "Doctrine\\ODM\\PHPCR\\PHPCRException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Query\\NoResultException",
        "Doctrine\\ODM\\PHPCR\\Query\\QueryException",
    ),
    (
        "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException",
        "Doctrine\\Persistence\\Mapping\\MappingException",
    ),
];

/// The exception classes of doctrine/common's proxies.
const PROXY_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "Doctrine\\Common\\Proxy\\Exception\\InvalidArgumentException",
        "InvalidArgumentException",
    ),
    (
        "Doctrine\\Common\\Proxy\\Exception\\OutOfBoundsException",
        "OutOfBoundsException",
    ),
    (
        "Doctrine\\Common\\Proxy\\Exception\\UnexpectedValueException",
        "UnexpectedValueException",
    ),
];

/// Interfaces with the interfaces that they extend.
const INTERFACES: &[(&str, &[&str])] = &[
    ("Traversable", &[]),
    ("IteratorAggregate", &["Traversable"]),
    ("Countable", &[]),
    ("ArrayAccess", &[]),
    (phpcr_exception_interface::CLASS, &["Throwable"]),
    (
        "Doctrine\\Common\\Proxy\\Proxy",
        &["Doctrine\\Persistence\\Proxy"],
    ),
    ("Doctrine\\Common\\Proxy\\Exception\\ProxyException", &[]),
    (
        "Doctrine\\ODM\\PHPCR\\DocumentManagerInterface",
        &["Doctrine\\Persistence\\ObjectManager"],
    ),
    ("Doctrine\\ODM\\PHPCR\\DocumentClassMapperInterface", &[]),
    ("Doctrine\\ODM\\PHPCR\\HierarchyInterface", &[]),
    ("Doctrine\\ODM\\PHPCR\\Id\\RepositoryIdInterface", &[]),
    ("Doctrine\\ODM\\PHPCR\\Repository\\RepositoryFactory", &[]),
];

/// Declares the classes once.
pub fn register() {
    static REGISTERED: Once = Once::new();
    REGISTERED.call_once(|| {
        for (name, parents) in INTERFACES {
            let info = parents
                .iter()
                .fold(ClassInfo::interface(*name), |info, parent| {
                    info.implements(*parent)
                });
            php_reflection::register_class(info);
        }
        for (name, parent) in SPL_EXCEPTIONS {
            php_reflection::register_class(ClassInfo::class(*name).internal().extends(*parent));
        }
        for (exceptions, interface) in [
            (EXCEPTIONS, phpcr_exception_interface::CLASS),
            (
                PROXY_EXCEPTIONS,
                "Doctrine\\Common\\Proxy\\Exception\\ProxyException",
            ),
        ] {
            for (name, parent) in exceptions {
                exception::register(name, parent);
                php_reflection::register_class(
                    ClassInfo::class(*name)
                        .extends(*parent)
                        .implements(interface),
                );
            }
        }
        exception::register(
            "Doctrine\\Persistence\\Mapping\\MappingException",
            "Exception",
        );
        php_reflection::register_class(
            ClassInfo::class(document_repository::CLASS)
                .implements("Doctrine\\Persistence\\ObjectRepository"),
        );
        document::register();
    });
}
