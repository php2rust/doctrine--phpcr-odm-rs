//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/SourceJoinTest.php

use php2rs_doctrine_phpcr_odm::query::builder::SourceJoin;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || SourceJoin::new(&parent, "test-join-type");
    assert_interface(&node(), SourceJoin::left, "SourceJoinLeft")?;
    assert_interface(&node(), SourceJoin::right, "SourceJoinRight")?;
    assert_interface(&node(), SourceJoin::condition, "SourceJoinConditionFactory")?;
    Ok(())
}
