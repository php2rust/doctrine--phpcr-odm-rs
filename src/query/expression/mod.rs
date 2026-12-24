//! Expressions that upstream declares but does not use.
//!
//! In PHP they implement the `Expression` of collections, with a `visit()`
//! that does nothing. `Comparison` is only a constant, so it is a module
//! here. `NodeLocalName` has no equivalent: its constructor always throws a
//! `TypeError`, because it gives `null` for the `string $field` of
//! `Doctrine\Common\Collections\Expr\Comparison`.
//!
//! Upstream: none

mod descendant;
mod same_node;
mod text_search;

pub mod comparison;

pub use descendant::Descendant;
pub use same_node::SameNode;
pub use text_search::TextSearch;
