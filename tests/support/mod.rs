//! What the tests share: the models, a document manager on SQLite in memory,
//! and the PHP operations on values that the tests of upstream use.
//!
//! Upstream: none

pub mod assertions;
pub mod manager;
pub mod mocks;
pub mod model_methods;
pub mod models;
pub mod php;
pub mod prelude;
pub mod repositories;

use php2rs_compatibility_tools::value::Thrown;

/// What a test gives: an unexpected exception makes it fail.
pub type TestResult<T = ()> = Result<T, Thrown>;
