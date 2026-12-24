//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/OperandDynamicFactoryTest.php

use php2rs_doctrine_phpcr_odm::query::builder::OperandDynamicFactory;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || OperandDynamicFactory::new(&parent);
    assert_interface(
        &node(),
        |node| node.full_text_search_score("alias"),
        "OperandDynamicFullTextSearchScore",
    )?;
    assert_interface(
        &node(),
        |node| node.length("alias.field"),
        "OperandDynamicLength",
    )?;
    assert_interface(
        &node(),
        OperandDynamicMethods::lower_case,
        "OperandDynamicLowerCase",
    )?;
    assert_interface(
        &node(),
        OperandDynamicMethods::upper_case,
        "OperandDynamicUpperCase",
    )?;
    assert_interface(&node(), |node| node.name("alias"), "OperandDynamicName")?;
    assert_interface(
        &node(),
        |node| node.local_name("alias"),
        "OperandDynamicLocalName",
    )?;
    assert_interface(
        &node(),
        |node| node.field("alias.field"),
        "OperandDynamicField",
    )?;
    Ok(())
}
