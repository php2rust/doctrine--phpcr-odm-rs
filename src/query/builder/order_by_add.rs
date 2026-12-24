//! More orders of the results.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OrderByAdd.php

use super::order_by::OrderByMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OrderByAdd`.
    OrderByAdd
}

impl<P: QueryNode> OrderByMethods for OrderByAdd<P> {}
