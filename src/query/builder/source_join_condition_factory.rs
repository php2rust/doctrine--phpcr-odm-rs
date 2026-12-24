//! The methods that add the condition of a join.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinConditionFactory.php

use php2rs_compatibility_tools::value::Thrown;

use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};
use super::{
    SourceJoinConditionChildDocument, SourceJoinConditionDescendant, SourceJoinConditionEqui,
    SourceJoinConditionSameDocument,
};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinConditionFactory`.
    SourceJoinConditionFactory
}

impl<P: QueryNode> SourceJoinConditionFactory<P> {
    /// `descendant()`: the first is a descendant of the second.
    pub fn descendant(&self, descendant_alias: &str, ancestor_alias: &str) -> Result<Self, Thrown> {
        let condition = SourceJoinConditionDescendant::new(descendant_alias, ancestor_alias);
        child(self, NodeKind::SourceJoinConditionDescendant(condition))
    }

    /// `equi()`: the two fields (`alias.field`) have the same value.
    pub fn equi(&self, field1: &str, field2: &str) -> Result<Self, Thrown> {
        let condition = SourceJoinConditionEqui::new(field1, field2)?;
        child(self, NodeKind::SourceJoinConditionEqui(condition))
    }

    /// `child()`: the first is a child of the second.
    pub fn child(&self, child_alias: &str, parent_alias: &str) -> Result<Self, Thrown> {
        let condition = SourceJoinConditionChildDocument::new(child_alias, parent_alias);
        child(self, NodeKind::SourceJoinConditionChildDocument(condition))
    }

    /// `same()`: the first is at a path from the second.
    pub fn same(&self, alias1: &str, alias2: &str, alias2_path: &str) -> Result<Self, Thrown> {
        let condition = SourceJoinConditionSameDocument::new(alias1, alias2, alias2_path);
        child(self, NodeKind::SourceJoinConditionSameDocument(condition))
    }
}
