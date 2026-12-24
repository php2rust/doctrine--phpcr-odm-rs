//! The tests of the query builder.
//!
//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/NodeTestCase.php tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/LeafNodeTestCase.php

use php2rs_doctrine_phpcr_odm::query::builder::{
    AbstractNode, CardinalityMap, CustomNode, NodeKind, QueryNode,
};

use crate::support::prelude::*;

mod abstract_leaf_node_test;
mod abstract_node_test;
mod constraint_factory_test;
mod converter_phpcr_test;
mod field_test;
mod from_test;
mod operand_dynamic_factory_test;
mod operand_static_factory_test;
mod order_by_test;
mod query_builder_test;
mod select_test;
mod source_document_test;
mod source_join_condition_factory_test;
mod source_join_test;

/// A node of a class that only the tests have.
fn custom_node(name: &str, cardinality_map: CardinalityMap, is_leaf: bool) -> NodeKind {
    NodeKind::Custom(CustomNode {
        name: name.to_owned(),
        node_type: name.to_owned(),
        cardinality_map,
        is_leaf,
    })
}

/// `$this->parent` of `NodeTestCase` and `LeafNodeTestCase`.
fn parent_node() -> AbstractNode {
    AbstractNode::new(None, custom_node("ParentNode", Vec::new(), false))
}

/// `NodeTestCase::testInterface()`: a method gives the new node, whose
/// parent is `node`, or `node` for a leaf node.
fn assert_interface<N: QueryNode, R: QueryNode>(
    node: &N,
    method: impl FnOnce(&N) -> TestResult<R>,
    r#type: &str,
) -> TestResult {
    let before = node.node().get_children()?.len();
    let result = method(node)?;
    let children = node.node().get_children()?;
    assert_eq!(children.len(), before + 1);
    let child = children.iter().find(|child| child.get_name() == r#type);
    let child = child.unwrap_or_else(|| panic!("no {type} in {children:?}"));
    if child.is_leaf() {
        assert_eq!(result.node(), node.node(), "{type} returns parent");
    } else {
        assert_eq!(result.node(), child);
        assert_eq!(child.get_parent().as_ref(), Some(node.node()));
    }
    Ok(())
}
