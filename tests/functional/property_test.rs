//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/PropertyTest.php

use crate::support::prelude::*;

const PROPERTY_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\PropertyTestObj";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = PROPERTY_TEST_OBJ;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testPropertyname() -> TestResult {
    let t = set_up()?;
    let doc = new(PROPERTY_TEST_OBJ, &[])?;
    doc.assign("id", "/functional/p")?;
    doc.assign("string", "astring")?;
    doc.assign("long", 123)?;
    doc.assign("int", 321)?;
    doc.assign("decimal", "343")?;
    doc.assign("double", 3.14)?;
    doc.assign("float", 2.8)?;
    let date = date_time("now")?;
    doc.assign("date", &date)?;
    doc.assign("boolean", true)?;
    doc.assign("name", "aname")?;
    doc.assign("path", "../a")?;
    doc.assign("uri", "http://cmf.symfony.com:8080/about.html#there")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.node.get_node("p")?.has_property("string")?);
    assert_equals(
        PropertyType::STRING,
        t.node.get_node("p")?.get_property("string")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("long")?);
    assert_equals(
        PropertyType::LONG,
        t.node.get_node("p")?.get_property("long")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("int")?);
    assert_equals(
        PropertyType::LONG,
        t.node.get_node("p")?.get_property("int")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("decimal")?);
    assert_equals(
        PropertyType::DECIMAL,
        t.node.get_node("p")?.get_property("decimal")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("double")?);
    assert_equals(
        PropertyType::DOUBLE,
        t.node.get_node("p")?.get_property("double")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("float")?);
    assert_equals(
        PropertyType::DOUBLE,
        t.node.get_node("p")?.get_property("float")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("date")?);
    assert_equals(
        PropertyType::DATE,
        t.node.get_node("p")?.get_property("date")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("boolean")?);
    assert_equals(
        PropertyType::BOOLEAN,
        t.node.get_node("p")?.get_property("boolean")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("name")?);
    assert_equals(
        PropertyType::NAME,
        t.node.get_node("p")?.get_property("name")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("path")?);
    assert_equals(
        PropertyType::PATH,
        t.node.get_node("p")?.get_property("path")?.get_type()?,
    );
    assert!(t.node.get_node("p")?.has_property("uri")?);
    assert_equals(
        PropertyType::URI,
        t.node.get_node("p")?.get_property("uri")?.get_type()?,
    );
    let doc = t.dm.find(t.r#type, "/functional/p")?;
    assert!(!doc.read("string")?.is_null());
    assert_equals("astring", doc.read("string")?);
    assert!(!doc.read("long")?.is_null());
    assert_equals(123, doc.read("long")?);
    assert!(!doc.read("int")?.is_null());
    assert_equals(321, doc.read("int")?);
    assert!(!doc.read("decimal")?.is_null());
    assert_equals("343", doc.read("decimal")?);
    assert!(!doc.read("double")?.is_null());
    assert_equals(3.14, doc.read("double")?);
    assert!(!doc.read("float")?.is_null());
    assert_equals(2.8, doc.read("float")?);
    assert!(!doc.read("date")?.is_null());
    assert_equals(timestamp(&date), timestamp(&doc.read("date")?));
    assert!(!doc.read("boolean")?.is_null());
    assert_same(true, doc.read("boolean")?);
    assert!(!doc.read("name")?.is_null());
    assert_equals("aname", doc.read("name")?);
    assert!(!doc.read("path")?.is_null());
    assert_equals("../a", doc.read("path")?);
    assert!(!doc.read("uri")?.is_null());
    assert_equals(
        "http://cmf.symfony.com:8080/about.html#there",
        doc.read("uri")?,
    );
    Ok(())
}
