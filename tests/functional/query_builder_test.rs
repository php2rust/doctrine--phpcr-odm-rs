//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/QueryBuilderTest.php

use crate::support::prelude::*;

const USER: &str = "Doctrine\\Tests\\Models\\Blog\\User";
const POST: &str = "Doctrine\\Tests\\Models\\Blog\\Post";
const COMMENT: &str = "Doctrine\\Tests\\Models\\Blog\\Comment";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let session = dm.get_phpcr_session();
    // comment
    // post
    // user
    NodeHelper::create_path(&*session, "/functional/user")?;
    NodeHelper::create_path(&*session, "/functional/post")?;
    let user = new(USER, &[])?;
    user.assign("id", "/functional/user/dtl")?;
    user.assign("name", "daniel")?;
    user.assign("username", "dtl")?;
    user.assign("status", "query_builder")?;
    dm.persist(&user)?;
    let user = new(USER, &[])?;
    user.assign("id", "/functional/user/js")?;
    user.assign("username", "js")?;
    user.assign("name", "johnsmith")?;
    user.assign("status", "query_builder")?;
    dm.persist(&user)?;
    let user = new(USER, &[])?;
    user.assign("id", "/functional/user/js2")?;
    user.assign("name", "johnsmith")?;
    user.assign("username", "js2")?;
    user.assign("status", "another_johnsmith")?;
    dm.persist(&user)?;
    let post = new(POST, &[])?;
    post.assign("id", "/functional/post/post_1")?;
    post.assign("title", "Post 2")?;
    post.assign("username", "dtl")?;
    dm.persist(&post)?;
    let comment1 = new(COMMENT, &[])?;
    comment1.assign("id", "/functional/post/post_1/comment_1")?;
    comment1.assign("title", "Comment 1")?;
    dm.persist(&comment1)?;
    let comment2 = new(COMMENT, &[])?;
    comment2.assign("id", "/functional/post/post_1/comment_2")?;
    comment2.assign("title", "Comment 1")?;
    dm.persist(&comment2)?;
    let reply1 = new(COMMENT, &[])?;
    reply1.assign("id", "/functional/post/post_1/comment_1/reply_1")?;
    reply1.assign("title", "Reply to Comment 1")?;
    dm.persist(&reply1)?;
    let post = new(POST, &[])?;
    post.assign("id", "/functional/post/post_2")?;
    post.assign("title", "Post 2")?;
    post.assign("username", "dtl")?;
    dm.persist(&post)?;
    let comment3 = new(COMMENT, &[])?;
    comment3.assign("id", "/functional/post/post_2/comment_3")?;
    comment3.assign("title", "Comment 3")?;
    dm.persist(&comment3)?;
    let post3 = new(POST, &[])?;
    post3.assign("id", "/functional/post/post_3")?;
    post3.assign("title", "Post 3")?;
    post3.assign("username", "js")?;
    dm.persist(&post3)?;
    dm.flush()?;
    Ok(Fixture { dm })
}

#[test]
fn testFrom() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(None)?.document(USER, "a")?;
    // add where to stop rouge documents that havn't been stored in /functional/ from appearing.
    qb.r#where()?
        .eq()?
        .field("a.status")?
        .literal(Value::from("query_builder"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(2, &res)?;
    Ok(())
}

#[test]
fn testFromWithAlias() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(None)?.document(USER, "a")?;
    // add where to stop rouge documents that haven't been stored in /functional/ from appearing.
    qb.r#where()?
        .eq()?
        .field("a.status")?
        .literal(Value::from("query_builder"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(2, &res)?;
    Ok(())
}

#[test]
fn testComparison() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.username")?
        .literal(Value::from("Not Exist"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.username")?
        .literal(Value::from("dtl"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(1, &res)?;
    Ok(())
}

#[test]
fn testComposite() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .or_x()?
        .eq()?
        .field("a.username")?
        .literal(Value::from("dtl"))?
        .end()?
        .eq()?
        .field("a.username")?
        .literal(Value::from("js"))?
        .end()?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    let query = "SELECT * FROM [nt:unstructured] AS a WHERE ((a.[username] = 'dtl' OR a.[username] = 'js') AND (a.[phpcr:class] = 'Doctrine\\Tests\\Models\\Blog\\User' OR a.[phpcr:classparents] = 'Doctrine\\Tests\\Models\\Blog\\User'))";
    assert_equals(query, qb.to_php_string()?.to_string_lossy().into_owned());
    assert_count(2, &res)?;
    qb.and_where()?
        .eq()?
        .field("a.name")?
        .literal(Value::from("foobar"))?;
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    let query = "SELECT * FROM [nt:unstructured] AS a WHERE (((a.[username] = 'dtl' OR a.[username] = 'js') AND a.[name] = 'foobar') AND (a.[phpcr:class] = 'Doctrine\\Tests\\Models\\Blog\\User' OR a.[phpcr:classparents] = 'Doctrine\\Tests\\Models\\Blog\\User'))";
    assert_equals(query, qb.to_php_string()?.to_string_lossy().into_owned());
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    qb.or_where()?
        .eq()?
        .field("a.name")?
        .literal(Value::from("johnsmith"))?;
    let res = documents(&qb.get_query()?)?;
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    let query = "SELECT * FROM [nt:unstructured] AS a WHERE ((((a.[username] = 'dtl' OR a.[username] = 'js') AND a.[name] = 'foobar') OR a.[name] = 'johnsmith') AND (a.[phpcr:class] = 'Doctrine\\Tests\\Models\\Blog\\User' OR a.[phpcr:classparents] = 'Doctrine\\Tests\\Models\\Blog\\User'))";
    assert_equals(query, qb.to_php_string()?.to_string_lossy().into_owned());
    assert_count(2, &res)?;
    Ok(())
}

#[test]
fn testOrderBy() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.status")?
        .literal(Value::from("query_builder"))?
        .end()?;
    qb.order_by()?.asc()?.field("a.username")?.end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(2, &res)?;
    assert_equals("dtl", res.invoke("first", &[])?.read("username")?);
    qb.order_by()?.desc()?.field("a.username")?.end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(2, &res)?;
    assert_equals("js", res.invoke("first", &[])?.read("username")?);
    Ok(())
}

#[test]
fn testOrderByNonSimpleField() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.order_by()?.asc()?.local_name("a.username")?.end()?;
    expect_exception(
        INVALID_ARGUMENT_EXCEPTION,
        Some("Alias name \"a.username\" is not known. The following aliases are valid: \"a\""),
        || {
            qb.get_query()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testSelect() -> TestResult {
    let t = set_up()?;
    // select one property
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.select()?.field("a.username")?;
    qb.r#where()?
        .eq()?
        .field("a.username")?
        .literal(Value::from("dtl"))?
        .end()?;
    let result = qb.get_query()?.get_phpcr_node_result()?;
    let rows = result.get_rows()?.collect::<Result<Vec<_>, _>>()?;
    let values = Value::Array(rows[0].get_values()?);
    let values = clean_values(&values)?;
    assert_eq!(rows.len(), 1);
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    assert_eq!(result.get_selector_names()?, ["a"]);
    assert_equals(map([("a.username", Value::from("dtl"))]), &values);
    qb.add_select()?.field("a.name")?;
    let result = qb.get_query()?.get_phpcr_node_result()?;
    let rows = result.get_rows()?.collect::<Result<Vec<_>, _>>()?;
    let values = Value::Array(rows[0].get_values()?);
    let values = clean_values(&values)?;
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    assert_eq!(result.get_selector_names()?, ["a"]);
    assert_equals(
        map([
            ("a.username", Value::from("dtl")),
            ("a.name", Value::from("daniel")),
        ]),
        &values,
    );
    // select overwrite
    qb.select()?.field("a.status")?;
    let rows = qb
        .get_query()?
        .get_phpcr_node_result()?
        .get_rows()?
        .collect::<Result<Vec<_>, _>>()?;
    let values = Value::Array(rows[0].get_values()?);
    let values = clean_values(&values)?;
    assert_eq!(qb.get_query()?.get_language()?, "JCR-SQL2");
    assert_equals(map([("a.status", Value::from("query_builder"))]), &values);
    Ok(())
}

#[rstest]
#[case("name", "johnsmith", 2)]
#[case("username", "dtl", 1)]
fn testTextSearch(
    #[case] field: &str,
    #[case] search: &str,
    #[case] res_count: usize,
) -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .full_text_search(&format!("a.{field}"), search)?;
    let q = qb.get_query()?;
    let res = documents(&q)?;
    assert_count(res_count, &res)?;
    Ok(())
}

#[test]
fn testDescendant() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?.descendant("/functional", "a")?.end()?;
    let q = qb.get_query()?;
    let res = documents(&q)?;
    assert_count(3, &res)?;
    Ok(())
}

#[test]
fn testSameNode() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?.same("/functional/user/dtl", "a")?;
    let q = qb.get_query()?;
    let res = documents(&q)?;
    assert_count(1, &res)?;
    Ok(())
}

#[test]
fn testConditionWithNonExistingAlias() -> TestResult {
    let t = set_up()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "b")?;
    qb.r#where()?.descendant("/functional", "a")?.end()?;
    expect_exception(
        INVALID_ARGUMENT_EXCEPTION,
        Some("Alias name \"a\" is not known. The following aliases are valid: \"b\""),
        || {
            qb.get_query()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testConditionWithStaticLiteralOfDifferentType() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("id", "/functional/user/old")?;
    user.assign("name", "I am old")?;
    user.assign("username", "old")?;
    user.assign("status", "query_builder")?;
    user.assign("age", 99)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let qb = create_qb(&t)?;
    qb.from(Some("a"))?.document(USER, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.age")?
        .literal(Value::from("99"))?;
    let q = qb.get_query()?;
    let res = documents(&q)?;
    assert_count(1, &res)?;
    Ok(())
}

fn create_qb(t: &Fixture) -> TestResult<QueryBuilder> {
    t.dm.create_query_builder()
}

fn clean_values(values: &Value) -> TestResult<Value> {
    let mut values = values.clone();
    unset_key(&mut values, "a.jcr:primaryType");
    Ok(values)
}
