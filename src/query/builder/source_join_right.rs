//! The right source of a join.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinRight.php

use super::query_node::{QueryNode, node_type};
use super::source_factory::SourceFactory;

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinRight`.
    SourceJoinRight
}

impl<P: QueryNode> SourceFactory for SourceJoinRight<P> {}
