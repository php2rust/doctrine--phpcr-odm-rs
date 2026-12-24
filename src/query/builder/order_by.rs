//! The orders of the results.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OrderBy.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_ORDER_ASCENDING, JCR_ORDER_DESCENDING,
};

use super::Ordering;
use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OrderBy`.
    OrderBy
}

impl<P: QueryNode> OrderByMethods for OrderBy<P> {}

/// The methods of `OrderBy`, for the class that extends it.
pub trait OrderByMethods: QueryNode {
    /// `asc()`: the least value first.
    fn asc(&self) -> Result<Ordering<Self>, Thrown> {
        child(self, NodeKind::Ordering(JCR_ORDER_ASCENDING.to_owned()))
    }

    /// `desc()`: the greatest value first.
    fn desc(&self) -> Result<Ordering<Self>, Thrown> {
        child(self, NodeKind::Ordering(JCR_ORDER_DESCENDING.to_owned()))
    }
}
