//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/QuerySql2Test.php

use php2rs_phpcr_phpcr::query::query_interface::JCR_SQL2;

use crate::support::prelude::*;

const QUERY_SQL2_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\QuerySql2TestObj";
const INVALID_QUERY_EXCEPTION: &str = "PHPCR\\Query\\InvalidQueryException";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = QUERY_SQL2_TEST_OBJ;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    let version_node = node.add_node("node1", Some("nt:unstructured"))?;
    version_node.set_property("username", &Value::from("dbu"), None)?;
    version_node.set_property("numbers", &list([3, 1, 2]), None)?;
    version_node.set_property("phpcr:class", &Value::from(r#type), None)?;
    let version_node = node.add_node("node2", Some("nt:unstructured"))?;
    version_node.set_property("username", &Value::from("johannes"), None)?;
    version_node.set_property("numbers", &list([3, 1, 2]), None)?;
    version_node.set_property("phpcr:class", &Value::from(r#type), None)?;
    let version_node = node.add_node("node3", Some("nt:unstructured"))?;
    version_node.set_property("username", &Value::from("lsmith"), None)?;
    version_node.set_property("numbers", &list([3, 1, 2]), None)?;
    version_node.set_property("phpcr:class", &Value::from(r#type), None)?;
    let version_node = node.add_node("node4", Some("nt:unstructured"))?;
    version_node.set_property("username", &Value::from("uwe"), None)?;
    version_node.set_property("numbers", &list([3, 1, 2]), None)?;
    version_node.set_property("phpcr:class", &Value::from(r#type), None)?;
    let version_node = node.add_node("node5", Some("nt:unstructured"))?;
    version_node.set_property("numbers", &list([3, 1, 2]), None)?;
    dm.get_phpcr_session().save()?;
    let dm = create_document_manager()?;
    Ok(Fixture { r#type, dm })
}

#[rstest]
#[case(
    "SELECT username FROM [nt:unstructured] WHERE ISCHILDNODE(\"/functional\")",
    5
)]
#[case(
    "SELECT username FROM [nt:unstructured] WHERE ISCHILDNODE(\"/functional\") ORDER BY username",
    5
)]
#[case(
    "SELECT username FROM [nt:unstructured] WHERE ISCHILDNODE(\"/functional\") AND username=\"dbu\"",
    1
)]
#[case(
    "SELECT username FROM [nt:unstructured] WHERE ISCHILDNODE(\"/functional\") AND username=\"notexisting\"",
    0
)]
#[case("invalidstatement", -1)]
fn testQuery(#[case] statement: &str, #[case] row_count: i64) -> TestResult {
    let t = set_up()?;
    let result = (|| documents(&t.dm.create_query(statement, JCR_SQL2)?))();
    if row_count == -1 {
        return expect_exception(INVALID_QUERY_EXCEPTION, None, || result.map(drop));
    }
    assert_count(usize::try_from(row_count).unwrap(), result?)?;
    Ok(())
}

#[rstest]
#[case(
    "SELECT username FROM [nt:unstructured] AS a WHERE ISCHILDNODE(a, \"/functional\")",
    4
)]
#[case(
    "SELECT username FROM [nt:unstructured] AS a WHERE ISCHILDNODE(a, \"/functional\") ORDER BY username",
    4
)]
#[case(
    "SELECT username FROM [nt:unstructured] AS a WHERE ISCHILDNODE(a, \"/functional\") AND username=\"dbu\"",
    1
)]
#[case(
    "SELECT username FROM [nt:unstructured] AS a WHERE ISCHILDNODE(a, \"/functional\") AND username=\"notexisting\"",
    0
)]
#[case("invalidstatement", -1)]
fn testRepositoryQuery(#[case] statement: &str, #[case] row_count: i64) -> TestResult {
    let t = set_up()?;
    let result = (|| {
        documents(
            &t.dm
                .get_repository(t.r#type)?
                .0
                .base()
                .expect("a DocumentRepository")
                .create_query(statement, JCR_SQL2, 0)?,
        )
    })();
    if row_count == -1 {
        return expect_exception(INVALID_QUERY_EXCEPTION, None, || result.map(drop));
    }
    assert_count(usize::try_from(row_count).unwrap(), result?)?;
    Ok(())
}

#[test]
fn testQueryLimit() -> TestResult {
    let t = set_up()?;
    let query = t.dm.create_phpcr_query(
        "SELECT * FROM [nt:unstructured] WHERE ISCHILDNODE(\"/functional\") ORDER BY username",
        JCR_SQL2,
    )?;
    query.set_limit(2)?;
    let result = many(t.dm.get_documents_by_phpcr_query(&query, Some(t.r#type), None)?);
    assert_count(2, &result)?;
    let mut ids = Value::Array(PhpArray::new());
    let mut vals = Value::Array(PhpArray::new());
    let mut nums = Value::Array(PhpArray::new());
    for (_, obj) in entries(&result)? {
        assert_instance_of(QUERY_SQL2_TEST_OBJ, &obj);
        push_to(&mut ids, obj.read("id")?);
        push_to(&mut vals, obj.read("username")?);
        push_to(&mut nums, obj.read("numbers")?);
    }
    assert_equals(list(["/functional/node5", "/functional/node1"]), &ids);
    assert_equals(list([Value::Null, Value::from("dbu")]), &vals);
    assert_equals(list([list([3, 1, 2]), list([3, 1, 2])]), &nums);
    Ok(())
}
