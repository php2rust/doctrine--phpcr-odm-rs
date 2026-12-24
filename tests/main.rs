//! The integration tests, built as one binary.
//!
//! All tests share one process, and the class table of PHP is process-wide.
//! So every test class has one definition, in `tests/data/models.json`.
//!
//! Upstream: none

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; a panic is a test failure"
)]
#![allow(non_snake_case, reason = "the tests keep the names of upstream")]
#![allow(
    clippy::approx_constant,
    clippy::assertions_on_constants,
    clippy::doc_markdown,
    clippy::explicit_counter_loop,
    clippy::similar_names,
    clippy::too_many_lines,
    clippy::unnecessary_wraps,
    reason = "the tests keep the values, assertions, comments and names of upstream"
)]

mod document_class_mapper_test;
mod document_manager_decorator_test;
mod document_manager_test;
mod event_test;
mod functional;
mod id;
mod insert_performance_test;
mod mapping;
mod query;
mod recorded_test;
mod support;
mod tools;
mod translation;
mod unit_of_work_test;
