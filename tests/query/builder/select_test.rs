//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/SelectTest.php

use php2rs_doctrine_phpcr_odm::query::builder::Select;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || Select::new(&parent);
    assert_interface(&node(), |node| node.field("alias.field"), "Field")?;
    Ok(())
}
