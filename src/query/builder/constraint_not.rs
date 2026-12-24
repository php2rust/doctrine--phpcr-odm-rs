//! The negation of a constraint.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintNot.php

use super::constraint_factory::ConstraintMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintNot`.
    ConstraintNot
}

impl<P: QueryNode> ConstraintMethods for ConstraintNot<P> {}
