//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/AbstractNodeTest.php

use std::borrow::Cow;

use php2rs_doctrine_phpcr_odm::query::builder::{AbstractNode, Cardinality};

use super::{custom_node, parent_node};
use crate::support::prelude::*;

const OUT_OF_BOUNDS_EXCEPTION: &str = "OutOfBoundsException";

/// `$this->node1`: a child of the parent, with the cardinality map.
fn node1(parent: &AbstractNode, map: &[(&'static str, Cardinality)]) -> AbstractNode {
    let map = map
        .iter()
        .map(|(name, cardinality)| (Cow::Borrowed(*name), *cardinality))
        .collect();
    AbstractNode::new(Some(parent), custom_node("TestNode", map, false))
}

fn add_children(node: &AbstractNode, data: &[&str]) -> TestResult {
    for class_name in data {
        let child_node = AbstractNode::new(None, custom_node(class_name, Vec::new(), false));
        assert_eq!(node.add_child(&child_node)?, child_node);
    }
    Ok(())
}

#[test]
fn testGetName() {
    assert_eq!(node1(&parent_node(), &[]).get_name(), "TestNode");
}

#[rstest]
// 1. Foobar bounded 1..1
// VALID: We fulful criteria
#[case(Some(1), &["FooBar"], None)]
// 1a.
// INVALID: Out of bounds
#[case(Some(1), &["FooBar", "FooBar"], Some("cannot exceed"))]
// 1b.
// INVALID: Wrong child type
#[case(Some(1), &["BarFoo"], Some("cannot be appended"))]
// 2. FooBar bounded below, unbounded above
#[case(None, &["FooBar", "FooBar", "FooBar", "FooBar"], None)]
// 2a.
// INVALID: third datum is of wrong type
#[case(None, &["FooBar", "FooBar", "BarFoo"], Some("cannot be appended"))]
fn testAddChildValidation(
    #[case] max: Option<usize>,
    #[case] data: &[&str],
    #[case] message: Option<&str>,
) -> TestResult {
    let node = node1(&parent_node(), &[("FooBar", (Some(1), max))]);
    if message.is_some() {
        return expect_exception(OUT_OF_BOUNDS_EXCEPTION, message, || {
            add_children(&node, data)
        });
    }
    add_children(&node, data)?;
    assert_eq!(node.get_children()?.len(), data.len());
    Ok(())
}

#[test]
fn testAddChildLeaf() -> TestResult {
    let node = node1(&parent_node(), &[("LeafNode", (Some(1), Some(1)))]);
    let leaf_node = AbstractNode::new(Some(&node), custom_node("LeafNode", Vec::new(), true));
    assert_eq!(node.add_child(&leaf_node)?, node);
    Ok(())
}

#[rstest]
// 1. Not enough data
#[case(1, &[], r#""TestNode" must have at least "1" child nodes of type "FooBar". "0" given"#)]
// 1a.
#[case(3, &["FooBar", "FooBar"], r#""TestNode" must have at least "3" child nodes of type "FooBar". "2" given"#)]
fn testValidate(#[case] count: usize, #[case] data: &[&str], #[case] message: &str) -> TestResult {
    let node = node1(&parent_node(), &[("FooBar", (Some(count), Some(count)))]);
    add_children(&node, data)?;
    expect_exception(OUT_OF_BOUNDS_EXCEPTION, Some(message), || node.validate())
}

#[test]
fn testSetChild() -> TestResult {
    let limits = (Some(1), Some(2));
    let parent = node1(&parent_node(), &[("foo", limits), ("bar", limits)]);
    let child =
        |r#type: &str| AbstractNode::new(Some(&parent), custom_node(r#type, Vec::new(), false));
    parent.add_child(&child("foo"))?;
    parent.add_child(&child("foo"))?;
    parent.add_child(&child("bar"))?;
    assert_eq!(parent.get_children()?.len(), 3);
    assert_eq!(parent.get_children_of_type("foo").len(), 2);

    // set child removes 2 existing "foo" nodes and adds one
    parent.set_child(&child("foo"))?;
    assert_eq!(parent.get_children()?.len(), 2);
    assert_eq!(parent.get_children_of_type("foo").len(), 1);
    Ok(())
}

#[test]
fn testEnd() -> TestResult {
    let parent = parent_node();
    let node = node1(&parent, &[]);
    assert_eq!(node.end()?, Some(parent));
    Ok(())
}
