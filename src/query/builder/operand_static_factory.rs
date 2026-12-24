//! A place for one static operand.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandStaticFactory.php

use super::operand_dynamic_factory::OperandDynamicMethods;
use super::operand_factory::OperandMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OperandStaticFactory`.
    OperandStaticFactory
}

impl<P: QueryNode> OperandDynamicMethods for OperandStaticFactory<P> {}
impl<P: QueryNode> OperandMethods for OperandStaticFactory<P> {}
