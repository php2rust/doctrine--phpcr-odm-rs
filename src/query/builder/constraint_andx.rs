//! Constraints joined with AND.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintAndx.php

use super::constraint_factory::ConstraintMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintAndx`.
    ConstraintAndx
}

impl<P: QueryNode> ConstraintMethods for ConstraintAndx<P> {}
