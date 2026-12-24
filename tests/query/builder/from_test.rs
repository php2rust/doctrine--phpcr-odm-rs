//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/FromTest.php

use php2rs_doctrine_phpcr_odm::query::builder::From;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

/// Upstream always skips `testInterface()` ("Joins temporarily disabled").
/// This has its data.
#[test]
fn a_method_of_from_gives_its_source() -> TestResult {
    let parent = parent_node();
    let node = || From::new(&parent);
    assert_interface(
        &node(),
        |node| node.document("/Fqn/To/Class", "a"),
        "SourceDocument",
    )?;
    assert_interface(&node(), SourceFactory::join_inner, "SourceJoin")?;
    assert_interface(&node(), SourceFactory::join_left_outer, "SourceJoin")?;
    assert_interface(&node(), SourceFactory::join_right_outer, "SourceJoin")
}
