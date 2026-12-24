//! A dynamic operand in upper case.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicUpperCase.php

use super::operand_dynamic_factory::OperandDynamicMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicUpperCase`.
    OperandDynamicUpperCase
}

impl<P: QueryNode> OperandDynamicMethods for OperandDynamicUpperCase<P> {}
