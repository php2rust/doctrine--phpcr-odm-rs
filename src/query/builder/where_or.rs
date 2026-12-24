//! One more constraint, joined with OR.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/WhereOr.php

use super::constraint_factory::ConstraintMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\WhereOr`.
    WhereOr
}

impl<P: QueryNode> ConstraintMethods for WhereOr<P> {}
