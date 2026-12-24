//! What the typed handles of the nodes have in common.
//!
//! The parameter `P` of a handle is the type of its parent, so that
//! `end()` gives the handle that the chain came from:
//!
//! ```text
//! $qb->where()->andX()->…->end()->end()
//! Where<QueryBuilder> → ConstraintAndx<Where<QueryBuilder>> → … → Where<QueryBuilder> → QueryBuilder
//! ```
//!
//! Upstream: none

use super::abstract_node::AbstractNode;

/// A handle of a node.
pub trait QueryNode: Sized {
    /// The handle of `node`. The caller has made sure that the node is of
    /// the class of the handle.
    fn from_node(node: AbstractNode) -> Self;

    /// The node.
    fn node(&self) -> &AbstractNode;
}

impl QueryNode for AbstractNode {
    fn from_node(node: AbstractNode) -> Self {
        node
    }

    fn node(&self) -> &AbstractNode {
        self
    }
}

/// Declares the typed handle of a node class.
macro_rules! node_type {
    ($(#[$meta:meta])* $name:ident $(($field:ident: &str))?) => {
        $(#[$meta])*
        pub struct $name<P = $crate::query::builder::AbstractNode> {
            node: $crate::query::builder::AbstractNode,
            parent: ::std::marker::PhantomData<fn() -> P>,
        }

        impl<P> Clone for $name<P> {
            fn clone(&self) -> Self {
                Self {
                    node: self.node.clone(),
                    parent: ::std::marker::PhantomData,
                }
            }
        }

        impl<P> ::std::fmt::Debug for $name<P> {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                ::std::fmt::Debug::fmt(&self.node, f)
            }
        }

        impl<P> ::std::ops::Deref for $name<P> {
            type Target = $crate::query::builder::AbstractNode;

            fn deref(&self) -> &Self::Target {
                &self.node
            }
        }

        impl<P: $crate::query::builder::QueryNode> $crate::query::builder::QueryNode for $name<P> {
            fn from_node(node: $crate::query::builder::AbstractNode) -> Self {
                Self {
                    node,
                    parent: ::std::marker::PhantomData,
                }
            }

            fn node(&self) -> &$crate::query::builder::AbstractNode {
                &self.node
            }
        }

        impl<P: $crate::query::builder::QueryNode> $name<P> {
            /// Makes the node without adding it to its parent.
            pub fn new(parent: &P $(, $field: &str)?) -> Self {
                $crate::query::builder::QueryNode::from_node(
                    $crate::query::builder::AbstractNode::new(
                        Some(parent.node()),
                        $crate::query::builder::NodeKind::$name $(($field.to_owned()))?,
                    ),
                )
            }

            /// `end()`: validates this node and gives its parent.
            ///
            /// # Errors
            ///
            /// `OutOfBoundsException` when a child is missing, and PHP's
            /// `Error` when nothing holds the parent any more.
            pub fn end(&self) -> ::std::result::Result<P, ::php2rs_compatibility_tools::value::Thrown> {
                self.node.end()?.map(P::from_node).ok_or_else(|| {
                    ::php2rs_compatibility_tools::value::Thrown::new("Error", "The node has no parent", 0)
                })
            }
        }
    };
}
pub(super) use node_type;
