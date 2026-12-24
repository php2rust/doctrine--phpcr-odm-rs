//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/OrderByTest.php

use php2rs_doctrine_phpcr_odm::query::builder::OrderBy;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || OrderBy::new(&parent);
    assert_interface(&node(), OrderByMethods::asc, "Ordering")?;
    assert_interface(&node(), OrderByMethods::desc, "Ordering")?;
    Ok(())
}
