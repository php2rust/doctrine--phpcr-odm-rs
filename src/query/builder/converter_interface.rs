//! Makes a query from the tree of a query builder.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConverterInterface.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use super::QueryBuilder;
use crate::query::Query;

/// `Doctrine\ODM\PHPCR\Query\Builder\ConverterInterface`.
pub trait ConverterInterface: Send + Sync {
    /// The query for the tree.
    fn get_query(&self, query_builder: &QueryBuilder) -> Result<Query, Thrown>;

    /// `clone $converter`.
    fn clone_converter(&self) -> Arc<dyn ConverterInterface>;
}
