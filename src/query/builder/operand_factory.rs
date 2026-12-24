//! The methods that add static operands.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandFactory.php

use php2rs_compatibility_tools::value::{Thrown, Value};

use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::operand_dynamic_factory::OperandDynamicMethods;
use super::query_node::{QueryNode, node_type};
use super::{OperandStaticLiteral, OperandStaticParameter};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OperandFactory`.
    OperandFactory
}

impl<P: QueryNode> OperandDynamicMethods for OperandFactory<P> {}
impl<P: QueryNode> OperandMethods for OperandFactory<P> {}

/// The methods of `OperandFactory`, for the classes that extend it.
pub trait OperandMethods: OperandDynamicMethods {
    /// `parameter()`: the parameter that `Query::setParameter()` sets.
    fn parameter(&self, name: &str) -> Result<Self, Thrown> {
        let operand = OperandStaticParameter::new(name);
        child(self, NodeKind::OperandStaticParameter(operand))
    }

    /// `literal()`: a value.
    fn literal(&self, value: impl Into<Value>) -> Result<Self, Thrown> {
        let operand = OperandStaticLiteral::new(value);
        child(self, NodeKind::OperandStaticLiteral(operand))
    }
}
