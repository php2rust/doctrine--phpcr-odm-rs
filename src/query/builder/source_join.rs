//! A join of two sources.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoin.php

use php2rs_compatibility_tools::value::Thrown;

use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};
use super::{SourceJoinConditionFactory, SourceJoinLeft, SourceJoinRight};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoin`.
    SourceJoin(join_type: &str)
}

impl<P: QueryNode> SourceJoin<P> {
    /// `left()`: the left source.
    pub fn left(&self) -> Result<SourceJoinLeft<Self>, Thrown> {
        child(self, NodeKind::SourceJoinLeft)
    }

    /// `right()`: the right source.
    pub fn right(&self) -> Result<SourceJoinRight<Self>, Thrown> {
        child(self, NodeKind::SourceJoinRight)
    }

    /// `condition()`: which documents make a pair.
    pub fn condition(&self) -> Result<SourceJoinConditionFactory<Self>, Thrown> {
        child(self, NodeKind::SourceJoinConditionFactory)
    }

    /// The type of the join: one of the `JCR_JOIN_TYPE_` constants.
    pub fn get_join_type(&self) -> &str {
        self.kind().text()
    }
}
