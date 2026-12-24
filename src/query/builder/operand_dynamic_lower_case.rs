//! A dynamic operand in lower case.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicLowerCase.php

use super::operand_dynamic_factory::OperandDynamicMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicLowerCase`.
    OperandDynamicLowerCase
}

impl<P: QueryNode> OperandDynamicMethods for OperandDynamicLowerCase<P> {}
