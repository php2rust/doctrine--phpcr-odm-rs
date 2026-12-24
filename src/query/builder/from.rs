//! The source of a query.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/From.php

use super::query_node::{QueryNode, node_type};
use super::source_factory::SourceFactory;

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\From`.
    From
}

impl<P: QueryNode> SourceFactory for From<P> {}
