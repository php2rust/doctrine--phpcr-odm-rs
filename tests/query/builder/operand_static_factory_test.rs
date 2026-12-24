//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/OperandStaticFactoryTest.php

use php2rs_doctrine_phpcr_odm::query::builder::OperandStaticFactory;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || OperandStaticFactory::new(&parent);
    assert_interface(
        &node(),
        |node| node.literal("value"),
        "OperandStaticLiteral",
    )?;
    assert_interface(
        &node(),
        |node| node.parameter("variable_name"),
        "OperandStaticParameter",
    )?;
    Ok(())
}
