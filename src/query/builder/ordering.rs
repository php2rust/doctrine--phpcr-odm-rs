//! One order of the results.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/Ordering.php

use super::operand_dynamic_factory::OperandDynamicMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\Ordering`.
    Ordering(order: &str)
}

impl<P: QueryNode> OperandDynamicMethods for Ordering<P> {}

impl<P: QueryNode> Ordering<P> {
    /// The order: one of the `JCR_ORDER_` constants.
    pub fn get_order(&self) -> &str {
        self.kind().text()
    }
}
