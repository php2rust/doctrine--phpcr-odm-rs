//! The methods that add dynamic operands.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/OperandDynamicFactory.php

use php2rs_compatibility_tools::value::Thrown;

use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};
use super::{
    OperandDynamicField, OperandDynamicFullTextSearchScore, OperandDynamicLength,
    OperandDynamicLocalName, OperandDynamicLowerCase, OperandDynamicName, OperandDynamicUpperCase,
};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\OperandDynamicFactory`: a place
    /// for one dynamic operand.
    OperandDynamicFactory
}

impl<P: QueryNode> OperandDynamicMethods for OperandDynamicFactory<P> {}

/// The methods of `OperandDynamicFactory`, for the classes that extend it.
pub trait OperandDynamicMethods: QueryNode {
    /// `fullTextSearchScore()`: the score of the full text search.
    fn full_text_search_score(&self, alias: &str) -> Result<Self, Thrown> {
        let operand = OperandDynamicFullTextSearchScore::new(alias);
        child(self, NodeKind::OperandDynamicFullTextSearchScore(operand))
    }

    /// `length()`: the length of the field `alias.field`.
    fn length(&self, field: &str) -> Result<Self, Thrown> {
        let operand = OperandDynamicLength::new(field)?;
        child(self, NodeKind::OperandDynamicLength(operand))
    }

    /// `lowerCase()`: another operand in lower case.
    fn lower_case(&self) -> Result<OperandDynamicLowerCase<Self>, Thrown> {
        child(self, NodeKind::OperandDynamicLowerCase)
    }

    /// `upperCase()`: another operand in upper case.
    fn upper_case(&self) -> Result<OperandDynamicUpperCase<Self>, Thrown> {
        child(self, NodeKind::OperandDynamicUpperCase)
    }

    /// `localName()`: the node name without its namespace.
    fn local_name(&self, alias: &str) -> Result<Self, Thrown> {
        let operand = OperandDynamicLocalName::new(alias);
        child(self, NodeKind::OperandDynamicLocalName(operand))
    }

    /// `name()`: the node name with its namespace.
    fn name(&self, alias: &str) -> Result<Self, Thrown> {
        let operand = OperandDynamicName::new(alias);
        child(self, NodeKind::OperandDynamicName(operand))
    }

    /// `field()`: the value of the field `alias.field`.
    fn field(&self, field: &str) -> Result<Self, Thrown> {
        let operand = OperandDynamicField::new(field)?;
        child(self, NodeKind::OperandDynamicField(operand))
    }
}
