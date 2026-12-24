//! A comparison of two operands.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintComparison.php

use super::operand_dynamic_factory::OperandDynamicMethods;
use super::operand_factory::OperandMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintComparison`.
    ConstraintComparison(operator: &str)
}

impl<P: QueryNode> OperandDynamicMethods for ConstraintComparison<P> {}
impl<P: QueryNode> OperandMethods for ConstraintComparison<P> {}

impl<P: QueryNode> ConstraintComparison<P> {
    /// The operator: one of the `JCR_OPERATOR_` constants.
    pub fn get_operator(&self) -> &str {
        self.kind().text()
    }
}
