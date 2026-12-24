//! The fields of a query.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/Select.php

use php2rs_compatibility_tools::value::Thrown;

use super::Field;
use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\Select`.
    Select
}

impl<P: QueryNode> SelectMethods for Select<P> {}

/// The methods of `Select`, for the class that extends it.
pub trait SelectMethods: QueryNode {
    /// `field()`: selects the field `alias.field`.
    fn field(&self, field: &str) -> Result<Self, Thrown> {
        child(self, NodeKind::Field(Field::new(field)?))
    }
}
