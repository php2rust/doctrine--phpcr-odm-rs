//! Queries for documents.
//!
//! Upstream: none

pub mod builder;
pub mod expression;
mod no_result_exception;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its namespace"
)]
mod query;
mod query_exception;

pub use no_result_exception::NoResultException;
pub use query::{HYDRATE_DOCUMENT, HYDRATE_PHPCR, Query, QueryResult};
pub use query_exception::QueryException;
