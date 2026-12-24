//! The methods that add the source of a query.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceFactory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_JOIN_TYPE_INNER, JCR_JOIN_TYPE_LEFT_OUTER, JCR_JOIN_TYPE_RIGHT_OUTER,
};

use super::constraint_factory::child;
use super::node_kind::NodeKind;
use super::query_node::QueryNode;
use super::{SourceDocument, SourceJoin};

/// `Doctrine\ODM\PHPCR\Query\Builder\SourceFactory`: the methods for the
/// classes that extend it.
pub trait SourceFactory: QueryNode {
    /// `document()`: the documents of a class, with an alias.
    fn document(&self, document_fqn: &str, alias: &str) -> Result<Self, Thrown> {
        let source = SourceDocument::new(document_fqn, alias)?;
        child(self, NodeKind::SourceDocument(source))
    }

    /// `joinInner()`: the pairs of documents of two sources.
    fn join_inner(&self) -> Result<SourceJoin<Self>, Thrown> {
        join(self, JCR_JOIN_TYPE_INNER)
    }

    /// `joinLeftOuter()`: the same, with each document of the left source.
    fn join_left_outer(&self) -> Result<SourceJoin<Self>, Thrown> {
        join(self, JCR_JOIN_TYPE_LEFT_OUTER)
    }

    /// `joinRightOuter()`: the same, with each document of the right
    /// source.
    fn join_right_outer(&self) -> Result<SourceJoin<Self>, Thrown> {
        join(self, JCR_JOIN_TYPE_RIGHT_OUTER)
    }
}

fn join<S: QueryNode>(node: &S, join_type: &str) -> Result<SourceJoin<S>, Thrown> {
    child(node, NodeKind::SourceJoin(join_type.to_owned()))
}
