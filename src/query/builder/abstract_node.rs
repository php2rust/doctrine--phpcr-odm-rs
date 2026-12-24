//! The node of the query builder's tree, which every other node extends.
//!
//! In PHP a node is an object of its class. Here [`AbstractNode`] is the
//! handle of any node, and the class of the node is in its [`NodeKind`].
//! The nodes with factory methods have typed handles too (such as
//! [`Where`](super::Where)), which dereference to an `AbstractNode`.
//!
//! A handle keeps the whole tree alive.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/AbstractNode.php

use std::fmt;
use std::sync::{Arc, Mutex, Weak};

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use super::node_kind::{CardinalityMap, NodeKind};
use super::reference;
use crate::exception::{
    BadMethodCallException, InvalidArgumentException, OutOfBoundsException, RuntimeException,
};

/// `AbstractNode::NT_BUILDER`.
pub const NT_BUILDER: &str = "builder";
/// `AbstractNode::NT_CONSTRAINT`.
pub const NT_CONSTRAINT: &str = "constraint";
/// `AbstractNode::NT_CONSTRAINT_FACTORY`.
pub const NT_CONSTRAINT_FACTORY: &str = "constraint_factory";
/// `AbstractNode::NT_FROM`.
pub const NT_FROM: &str = "from";
/// `AbstractNode::NT_OPERAND_DYNAMIC`.
pub const NT_OPERAND_DYNAMIC: &str = "operand_dynamic";
/// `AbstractNode::NT_OPERAND_DYNAMIC_FACTORY`.
pub const NT_OPERAND_DYNAMIC_FACTORY: &str = "operand_dynamic_factory";
/// `AbstractNode::NT_OPERAND_STATIC`.
pub const NT_OPERAND_STATIC: &str = "operand_static";
/// `AbstractNode::NT_OPERAND_FACTORY`.
pub const NT_OPERAND_FACTORY: &str = "operand_static_factory";
/// `AbstractNode::NT_ORDERING`.
pub const NT_ORDERING: &str = "ordering";
/// `AbstractNode::NT_ORDER_BY`.
pub const NT_ORDER_BY: &str = "order_by";
/// `AbstractNode::NT_PROPERTY`.
pub const NT_PROPERTY: &str = "property";
/// `AbstractNode::NT_SELECT`.
pub const NT_SELECT: &str = "select";
/// `AbstractNode::NT_SOURCE`.
pub const NT_SOURCE: &str = "source";
/// `AbstractNode::NT_SOURCE_FACTORY`.
pub const NT_SOURCE_FACTORY: &str = "source_factory";
/// `AbstractNode::NT_SOURCE_JOIN_CONDITION`.
pub const NT_SOURCE_JOIN_CONDITION: &str = "source_join_condition";
/// `AbstractNode::NT_SOURCE_JOIN_CONDITION_FACTORY`.
pub const NT_SOURCE_JOIN_CONDITION_FACTORY: &str = "source_join_condition_factory";
/// `AbstractNode::NT_SOURCE_JOIN_LEFT`.
pub const NT_SOURCE_JOIN_LEFT: &str = "source_join_left";
/// `AbstractNode::NT_SOURCE_JOIN_RIGHT`.
pub const NT_SOURCE_JOIN_RIGHT: &str = "source_join_right";
/// `AbstractNode::NT_WHERE`.
pub const NT_WHERE: &str = "where";
/// `AbstractNode::NT_WHERE_AND`.
pub const NT_WHERE_AND: &str = "where_and";
/// `AbstractNode::NT_WHERE_OR`.
pub const NT_WHERE_OR: &str = "where_or";

struct Node {
    parent: Option<Weak<Self>>,
    kind: NodeKind,
    children: Mutex<IndexMap<String, Vec<Arc<Self>>>>,
    /// The tree that a cloned query builder shares nodes with.
    _origin: Option<Arc<Self>>,
}

/// `Doctrine\ODM\PHPCR\Query\Builder\AbstractNode`: any node of the tree.
#[derive(Clone)]
pub struct AbstractNode {
    node: Arc<Node>,
    root: Arc<Node>,
}

impl fmt::Debug for AbstractNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(self.get_name())
            .field("children", &self.children())
            .finish()
    }
}

/// `===`: the same node.
impl PartialEq for AbstractNode {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.node, &other.node)
    }
}

impl Eq for AbstractNode {}

impl AbstractNode {
    /// `new X($parent, …)`: a node of the class in `kind`. The parent does
    /// not get the node as a child.
    pub fn new(parent: Option<&Self>, kind: NodeKind) -> Self {
        let node = Arc::new(Node {
            parent: parent.map(|parent| Arc::downgrade(&parent.node)),
            kind,
            children: Mutex::default(),
            _origin: None,
        });
        let root = parent.map_or_else(|| Arc::clone(&node), |parent| Arc::clone(&parent.root));
        Self { node, root }
    }

    /// `clone $node`: the clone has the same child nodes.
    pub(super) fn cloned(&self, kind: NodeKind) -> Self {
        let node = Arc::new(Node {
            parent: self.node.parent.clone(),
            kind,
            children: Mutex::new(self.node.children.lock().ignore_poison().clone()),
            _origin: Some(Arc::clone(&self.root)),
        });
        Self {
            root: Arc::clone(&node),
            node,
        }
    }

    /// The class of the node, with the values of its constructor.
    pub fn kind(&self) -> &NodeKind {
        &self.node.kind
    }

    /// `$node instanceof AbstractLeafNode`.
    pub fn is_leaf(&self) -> bool {
        self.kind().is_leaf()
    }

    fn at(&self, node: &Arc<Node>) -> Self {
        Self {
            node: Arc::clone(node),
            root: Arc::clone(&self.root),
        }
    }

    /// `getNodeType()`: one of the `NT_` constants.
    pub fn get_node_type(&self) -> &str {
        self.kind().node_type()
    }

    /// `getParent()`.
    pub fn get_parent(&self) -> Option<Self> {
        let parent = self.node.parent.as_ref()?.upgrade()?;
        Some(self.at(&parent))
    }

    /// `getName()`: the short name of the class.
    pub fn get_name(&self) -> &str {
        self.kind().name()
    }

    /// `getCardinalityMap()`: the types of the children, with the least and
    /// the greatest number of each.
    pub fn get_cardinality_map(&self) -> CardinalityMap {
        self.kind().cardinality_map()
    }

    /// `setChild()`: removes the children of the type of `node`, then adds
    /// `node`.
    pub fn set_child(&self, node: &Self) -> Result<Self, Thrown> {
        self.remove_children_of_type(node.get_node_type());
        self.add_child(node)
    }

    /// `addChild()`: gives the node for the next call of a chain, which is
    /// `node`, or its parent for a leaf node.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` when the class of this node does not permit
    /// the child, `RuntimeException` for a leaf node.
    pub fn add_child(&self, node: &Self) -> Result<Self, Thrown> {
        if self.is_leaf() {
            return Err(RuntimeException::thrown(format!(
                "Cannot call addChild to leaf node \"{}\"",
                self.get_name()
            )));
        }
        let cardinality_map = self.get_cardinality_map();
        let node_type = node.get_node_type();
        let Some((_, (_, max))) = cardinality_map.iter().find(|(known, _)| known == node_type)
        else {
            let types: Vec<&str> = cardinality_map.iter().map(|(name, _)| &**name).collect();
            return Err(OutOfBoundsException::thrown(format!(
                "QueryBuilder node \"{}\" of type \"{node_type}\" cannot be appended to \"{}\". Must be one type of \"{}\"",
                node.get_name(),
                self.get_name(),
                types.join(", ")
            )));
        };

        let mut children = self.node.children.lock().ignore_poison();
        // Upstream counts by the name, but stores by the type.
        let current_cardinality = children.get(node.get_name()).map_or(0, Vec::len);
        if let Some(max) = max
            && current_cardinality + 1 > *max
        {
            return Err(OutOfBoundsException::thrown(format!(
                "QueryBuilder node \"{}\" cannot be appended to \"{}\". Number of \"{node_type}\" nodes cannot exceed \"{max}\"",
                node.get_name(),
                self.get_name(),
            )));
        }
        children
            .entry(node_type.to_owned())
            .or_default()
            .push(Arc::clone(&node.node));
        drop(children);
        node.get_next()
            .ok_or_else(|| Thrown::new("Error", "The leaf node has no parent", 0))
    }

    /// `$this->addChild(new X($this, …))`.
    pub(super) fn append(&self, kind: NodeKind) -> Result<Self, Thrown> {
        self.add_child(&Self::new(Some(self), kind))
    }

    /// `$this->setChild(new X($this, …))`.
    pub(super) fn put(&self, kind: NodeKind) -> Result<Self, Thrown> {
        self.set_child(&Self::new(Some(self), kind))
    }

    /// `getNext()`: the node for the next call of a chain.
    pub fn get_next(&self) -> Option<Self> {
        if self.is_leaf() {
            self.get_parent()
        } else {
            Some(self.clone())
        }
    }

    fn children(&self) -> Vec<Self> {
        self.node
            .children
            .lock()
            .ignore_poison()
            .values()
            .flatten()
            .map(|child| self.at(child))
            .collect()
    }

    /// `getChildren()`.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for a leaf node.
    pub fn get_children(&self) -> Result<Vec<Self>, Thrown> {
        if self.is_leaf() {
            return Err(RuntimeException::thrown(format!(
                "Cannot call getChildren on leaf node \"{}\"",
                self.get_name()
            )));
        }
        Ok(self.children())
    }

    /// `getChildrenOfType()`.
    pub fn get_children_of_type(&self, r#type: &str) -> Vec<Self> {
        self.node
            .children
            .lock()
            .ignore_poison()
            .get(r#type)
            .into_iter()
            .flatten()
            .map(|child| self.at(child))
            .collect()
    }

    /// `removeChildrenOfType()`.
    pub fn remove_children_of_type(&self, r#type: &str) {
        let removed = self
            .node
            .children
            .lock()
            .ignore_poison()
            .shift_remove(r#type);
        drop(removed);
    }

    /// `getChild()`: the only child.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` for no child and for more than one.
    pub fn get_child(&self) -> Result<Self, Thrown> {
        let mut children = self.get_children()?;
        match (children.len(), children.pop()) {
            (1, Some(child)) => Ok(child),
            (0, _) | (_, None) => Err(OutOfBoundsException::thrown(
                "Expected exactly one child, got none",
            )),
            (count, _) => Err(OutOfBoundsException::thrown(format!(
                "More than one child node but getChild will only ever return one. \"{count}\" returned."
            ))),
        }
    }

    /// `getChildOfType()`: the only child of a type.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` for no child and for more than one.
    pub fn get_child_of_type(&self, r#type: &str) -> Result<Self, Thrown> {
        let mut children = self.get_children_of_type(r#type);
        match (children.len(), children.pop()) {
            (1, Some(child)) => Ok(child),
            (0, _) | (_, None) => Err(OutOfBoundsException::thrown(format!(
                "Expected exactly one child of type \"{type}\", got none"
            ))),
            _ => Err(OutOfBoundsException::thrown(format!(
                "More than one node of type \"{type}\" but getChildOfType will only ever return one."
            ))),
        }
    }

    /// `validate()`: checks that there are enough children of each type.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` when there are not.
    pub fn validate(&self) -> Result<(), Thrown> {
        for (r#type, (min, _)) in self.get_cardinality_map() {
            let count = self.get_children_of_type(&r#type).len();
            if let Some(min) = min
                && count < min
            {
                return Err(OutOfBoundsException::thrown(format!(
                    "QueryBuilder node \"{}\" must have at least \"{min}\" child nodes of type \"{type}\". \"{count}\" given.",
                    self.get_name()
                )));
            }
        }
        Ok(())
    }

    /// `end()`: validates this node and gives its parent.
    pub fn end(&self) -> Result<Option<Self>, Thrown> {
        self.validate()?;
        Ok(self.get_parent())
    }

    /// `__call()`: the error for a method that the node does not have.
    pub fn unknown_method(&self, method_name: &str) -> Thrown {
        BadMethodCallException::thrown(format!(
            "Unknown method \"{method_name}\" called on node \"{}\", did you mean one of: \"{}\"",
            self.get_name(),
            self.get_factory_methods().join(", ")
        ))
    }

    /// `ensureNoArguments()`: a factory method got an argument by mistake.
    /// It is of use for [`call`](Self::call) only.
    #[expect(clippy::unused_self, reason = "a method of an object in PHP")]
    pub fn ensure_no_arguments(&self, method: &str, void: &Value) -> Result<(), Thrown> {
        if void.is_truthy() {
            return Err(InvalidArgumentException::thrown(format!(
                "Method \"{method}\" is a factory method and accepts no arguments"
            )));
        }
        Ok(())
    }

    /// `getFactoryMethods()`: the names of the methods that add children.
    pub fn get_factory_methods(&self) -> &'static [&'static str] {
        reference::factory_methods(self.get_name())
    }
}
