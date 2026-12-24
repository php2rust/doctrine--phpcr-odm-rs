//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/QueryBuilderTest.php

use php2rs_doctrine_phpcr_odm::query::Query;
use php2rs_doctrine_phpcr_odm::query::builder::ConverterInterface;

use super::assert_interface;
use crate::support::prelude::*;

const BAD_METHOD_CALL_EXCEPTION: &str = "BadMethodCallException";

#[test]
fn testInterface() -> TestResult {
    let node = QueryBuilder::new;
    assert_interface(&node(), QueryBuilder::r#where, "Where")?;
    // andWhere adds Where if no existing Where
    assert_interface(&node(), QueryBuilder::and_where, "WhereAnd")?;
    assert_interface(&node(), QueryBuilder::or_where, "WhereOr")?;
    assert_interface(&node(), |node| node.from(Some("a")), "From")?;
    assert_interface(&node(), QueryBuilder::order_by, "OrderBy")?;
    assert_interface(&node(), QueryBuilder::select, "Select")
}

/// Rust has no `__call()`: the node makes its error.
#[test]
fn testNonExistentMethod() -> TestResult {
    let message = "Unknown method \"foobar\" called on node";
    expect_exception(BAD_METHOD_CALL_EXCEPTION, Some(message), || {
        Err(QueryBuilder::new().unknown_method("foobar"))
    })
}

/// this test serves no other purpose than to demonstrate the API.
#[test]
fn testApi1() -> TestResult {
    #[rustfmt::skip]
    QueryBuilder::new()
        .select()?
            .field("a.prop_1")?
            .field("a.prop_2")?
        .end()?
        .add_select()?
            .field("a.prop_3")?
            .field("a.prop_4")?
        .end()?
        .from_document("foobar", "a")?
        .from(Some("a"))?
            .join_inner()?
                .left()?.document("foobar", "a")?.end()?
                .right()?.document("barfoo", "b")?.end()?
                .condition()?.equi("a.prop_1", "b.prop_2")?.end()?
            .end()?
        .end()?
        .add_join_inner()?
            .right()?.document("foobar", "a")?.end()?
            .condition()?.equi("a.prop_1", "b.prop_2")?.end()?
        .end()?
        .add_join_left_outer()?
            .right()?.document("foobar", "a")?.end()?
            .condition()?.equi("a.prop_1", "b.prop_2")?.end()?
        .end()?
        .add_join_right_outer()?
            .right()?.document("foobar", "a")?.end()?
            .condition()?.equi("a.prop_1", "b.prop_2")?.end()?
        .end()?
        .r#where()?
            .and_x()?
                .eq()?
                    .field("a.foobar")?
                    .literal("foo_value")?
                .end()?
                .like()?
                    .name("my_doc")?
                    .parameter("my_var")?
                .end()?
                .field_isset("a.foo")? // we can more than two arguments
                .field_isset("a.foo")?
                .and_x()?
                    .eq()?.field("f.foo")?.literal("bar")?.end()? // andX works with a single constraint also
                .end()?
            .end()?
        .end()?
        .and_where()?
            .field_isset("alias_1.foobar")?
        .end()?
        .or_where()?
            .field_isset("alias_1.foobar")?
        .end()?
        .order_by()?
            .asc()?.name("a")?.end()?
            .desc()?.name("b")?.end()?
        .end()?
        .add_order_by()?
            .asc()?.name("c")?.end()?
        .end()?;
    Ok(())
}

#[test]
fn testPrimaryAlias() -> TestResult {
    let node = QueryBuilder::new();
    node.from(Some("f"))?;
    assert_eq!(node.get_primary_alias().as_deref(), Some("f"));
    node.from_document("Foobar", "f")?;
    assert_eq!(node.get_primary_alias().as_deref(), Some("f"));
    Ok(())
}

/// A converter whose error has its number. A clone has the next one.
struct Numbered(i64);

impl ConverterInterface for Numbered {
    fn get_query(&self, _query_builder: &QueryBuilder) -> TestResult<Query> {
        Err(Thrown::new("Exception", "", self.0))
    }

    fn clone_converter(&self) -> Arc<dyn ConverterInterface> {
        Arc::new(Self(self.0 + 1))
    }
}

#[test]
fn testCloningQueryBuilderUniqueConverterInstance() {
    let node = QueryBuilder::new();
    node.set_converter(Arc::new(Numbered(1)));
    let clone = node.duplicate();
    let converter = |builder: &QueryBuilder| builder.get_query().unwrap_err().code;
    assert_ne!(
        converter(&node),
        converter(&clone),
        "Cloned instance of QueryBuilder does not have an unique Converter instance."
    );
}
