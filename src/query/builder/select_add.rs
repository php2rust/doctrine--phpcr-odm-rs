//! More fields of a query.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/SelectAdd.php

use super::query_node::{QueryNode, node_type};
use super::select::SelectMethods;

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\SelectAdd`.
    SelectAdd
}

impl<P: QueryNode> SelectMethods for SelectAdd<P> {}
