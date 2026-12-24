//! One more constraint, joined with AND.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/WhereAnd.php

use super::constraint_factory::ConstraintMethods;
use super::query_node::{QueryNode, node_type};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\WhereAnd`.
    WhereAnd
}

impl<P: QueryNode> ConstraintMethods for WhereAnd<P> {}
