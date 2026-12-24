//! The left source of a join.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SourceJoinLeft.php

use super::query_node::{QueryNode, node_type};
use super::source_factory::SourceFactory;

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\SourceJoinLeft`.
    SourceJoinLeft
}

impl<P: QueryNode> SourceFactory for SourceJoinLeft<P> {}
