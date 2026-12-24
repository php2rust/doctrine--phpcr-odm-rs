//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/SourceJoinConditionFactoryTest.php

use php2rs_doctrine_phpcr_odm::query::builder::SourceJoinConditionFactory;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || SourceJoinConditionFactory::new(&parent);
    assert_interface(
        &node(),
        |node| node.descendant("alias_1", "alias_2"),
        "SourceJoinConditionDescendant",
    )?;
    assert_interface(
        &node(),
        |node| node.equi("alias1.property1", "alias2.property2"),
        "SourceJoinConditionEqui",
    )?;
    assert_interface(
        &node(),
        |node| node.child("child_alias", "parent_alias"),
        "SourceJoinConditionChildDocument",
    )?;
    assert_interface(
        &node(),
        |node| node.same("alias_1", "alias_2", "/path/to/doc"),
        "SourceJoinConditionSameDocument",
    )?;
    Ok(())
}
