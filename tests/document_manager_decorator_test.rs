//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Decorator/DocumentManagerDecoratorTest.php

use std::collections::BTreeSet;

const INTERFACE: &str = include_str!("../src/document_manager_interface.rs");
const MANAGER: &str = include_str!("../src/document_manager.rs");
const DECORATOR: &str = include_str!("../src/decorator/document_manager_decorator.rs");

/// The names of the methods in a block of a source file, which ends at the
/// first `}` in the first column.
fn methods(source: &'static str, start: &str) -> BTreeSet<&'static str> {
    let (_, block) = source.split_once(start).expect("the block");
    block
        .lines()
        .take_while(|line| *line != "}")
        .filter_map(|line| line.strip_prefix("    fn "))
        .filter_map(|line| line.split(['(', '<']).next())
        .collect()
}

/// PHP compares the lists of `get_class_methods()`. Rust refuses a missing
/// method, but not one that has a body in the trait, so this compares the
/// names in the sources.
#[test]
fn testCheckIfAllPublicMethodsAreDecorated() {
    let dmi_methods = methods(INTERFACE, "pub trait DocumentManagerInterface");
    let dm_methods = methods(
        MANAGER,
        "impl DocumentManagerInterface for DocumentManager ",
    );
    let dmd_methods = methods(
        DECORATOR,
        "impl DocumentManagerInterface for DocumentManagerDecorator ",
    );
    assert!(dm_methods.len() > 40, "{dm_methods:?}");
    assert_eq!(dm_methods, dmi_methods);
    assert_eq!(dm_methods, dmd_methods);
}
