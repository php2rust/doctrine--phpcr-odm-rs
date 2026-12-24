//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/ConstraintFactoryTest.php

use php2rs_doctrine_phpcr_odm::query::builder::ConstraintFactory;

use super::{assert_interface, parent_node};
use crate::support::prelude::*;

#[test]
fn testInterface() -> TestResult {
    let parent = parent_node();
    let node = || ConstraintFactory::new(&parent);
    assert_interface(&node(), ConstraintMethods::and_x, "ConstraintAndx")?;
    assert_interface(&node(), ConstraintMethods::or_x, "ConstraintOrx")?;
    assert_interface(&node(), ConstraintMethods::not, "ConstraintNot")?;
    assert_interface(&node(), ConstraintMethods::eq, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::neq, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::lt, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::lte, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::gt, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::gte, "ConstraintComparison")?;
    assert_interface(&node(), ConstraintMethods::like, "ConstraintComparison")?;
    assert_interface(
        &node(),
        |node| node.field_isset("alias.propery_name"),
        "ConstraintFieldIsset",
    )?;
    assert_interface(
        &node(),
        |node| node.full_text_search("alias.field", "full_text_expression"),
        "ConstraintFullTextSearch",
    )?;
    assert_interface(&node(), |node| node.same("path", "alias"), "ConstraintSame")?;
    assert_interface(
        &node(),
        |node| node.descendant("ancestor_path", "alias"),
        "ConstraintDescendant",
    )?;
    assert_interface(
        &node(),
        |node| node.child("parent_path", "alias"),
        "ConstraintChild",
    )?;
    Ok(())
}
