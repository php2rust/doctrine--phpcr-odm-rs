//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Hierarchy/ParentTest.php

use crate::support::prelude::*;

const NAME_DOC: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\NameDoc";
const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const NAME_DOC_WITH_REF: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\NameDocWithRef";
const GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
const ID_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Id\\IdException";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = NAME_DOC;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    let root = dm.get_phpcr_session().get_node("/", -1)?;
    if root.has_node("childOfRoot")? {
        root.get_node("childOfRoot")?.remove()?;
    }
    let user = node.add_node("thename", None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testChildMapsParent() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    assert_instance_of(t.r#type, &doc);
    assert_equals("/functional/thename", doc.read("id")?);
    assert_equals("thename", doc.read("nodename")?);
    assert_instance_of(PROXY, doc.read("parent")?);
    assert_instance_of(t.r#type, &doc);
    assert_equals("/functional", doc.read("parent")?.invoke("getId", &[])?);
    Ok(())
}

#[test]
fn testInsert() -> TestResult {
    let t = set_up()?;
    let doc = new(NAME_DOC, &[])?;
    doc.assign("id", "/functional/test")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    assert_equals("test", doc.read("nodename")?);
    assert!(!doc.read("parent")?.is_null());
    assert_equals(
        "functional",
        doc.read("parent")?.invoke("getNodename", &[])?,
    );
    t.dm.clear()?;
    let doc_new = t.dm.find(t.r#type, "/functional/test")?;
    assert!(!doc_new.is_null());
    assert_equals(doc.read("nodename")?, doc_new.read("nodename")?);
    Ok(())
}

#[test]
fn testParentChangeException() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    doc.assign("parent", new(NAME_DOC, &[])?)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testIdChangeException() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    doc.assign("id", "/different")?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testInsertChildWithManualPath() -> TestResult {
    let t = set_up()?;
    let parent = new(NAME_DOC, &[])?;
    parent.assign("id", "/functional/parent")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    let child = new(NAME_DOC, &[])?;
    child.assign("id", "/functional/parent/child")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    Ok(())
}

#[test]
fn testInsertWithParentIdStrategy() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("parent", &doc)?;
    child.assign("nodename", "child")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    assert!(t.node.get_node("thename")?.has_node("child")?);
    assert_equals("/functional/thename/child", child.read("id")?);
    Ok(())
}

#[test]
fn testInsertGrandchildWithParentIdStrategy() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("parent", &doc)?;
    child.assign("nodename", "child")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    let doc = t.dm.find(t.r#type, "/functional/thename/child")?;
    let grandchild = new(NAME_DOC, &[])?;
    grandchild.assign("parent", &doc)?;
    grandchild.assign("nodename", "grandchild")?;
    doc.assign("children", list([grandchild.clone()]))?;
    t.dm.persist(&grandchild)?;
    t.dm.flush()?;
    assert!(
        t.node
            .get_node("thename")?
            .get_node("child")?
            .has_node("grandchild")?
    );
    assert_equals(
        "/functional/thename/child/grandchild",
        grandchild.read("id")?,
    );
    Ok(())
}

#[test]
fn testInsertChildWithNewParent() -> TestResult {
    let t = set_up()?;
    let parent = new(NAME_DOC, &[])?;
    parent.assign("id", "/functional/parent")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("parent", &parent)?;
    child.assign("nodename", "child")?;
    parent.assign("children", list([child.clone()]))?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    assert!(t.node.get_node("parent")?.has_node("child")?);
    assert_equals("/functional/parent/child", child.read("id")?);
    Ok(())
}

#[test]
fn testInsertGrandchildWithNewParent() -> TestResult {
    let t = set_up()?;
    let parent = new(NAME_DOC, &[])?;
    parent.assign("id", "/functional/parent")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("parent", &parent)?;
    child.assign("nodename", "child")?;
    parent.assign("children", list([child.clone()]))?;
    // the grand child document
    let grandchild = new(NAME_DOC, &[])?;
    grandchild.assign("parent", &child)?;
    grandchild.assign("nodename", "grandchild")?;
    child.assign("children", list([grandchild.clone()]))?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    assert!(t.node.get_node("parent")?.has_node("child")?);
    assert_equals("/functional/parent/child", child.read("id")?);
    assert!(
        t.node
            .get_node("parent")?
            .get_node("child")?
            .has_node("grandchild")?
    );
    assert_equals(
        "/functional/parent/child/grandchild",
        grandchild.read("id")?,
    );
    Ok(())
}

#[test]
fn testChildOfRoot() -> TestResult {
    let t = set_up()?;
    let root = t.dm.find(None, "/")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("parent", &root)?;
    child.assign("nodename", "childOfRoot")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    assert_equals("/childOfRoot", child.read("id")?);
    Ok(())
}

#[test]
fn testParentOfReference() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    node(&doc.read("node")?).add_mixin("mix:referenceable")?;
    t.dm.get_phpcr_session().save()?;
    let referrer = new(NAME_DOC_WITH_REF, &[])?;
    referrer.assign("id", "/functional/referrer")?;
    referrer.assign("ref", &doc)?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(None, "/functional/referrer")?;
    assert_instance_of(GENERIC, referrer.read("ref")?.read("parent")?);
    Ok(())
}

/// Create a node with a bad name and allow it to be discovered
/// among its parent node's children without explicity persisting it.
#[test]
fn testIllegalNameNewChild() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/thename")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("nodename", "bad/name")?;
    child.assign("parent", &parent)?;
    parent
        .read("children")?
        .invoke("add", slice::from_ref(&child))?;
    expect_exception(ID_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

/// Create a node with a bad name and allow it to be discovered
/// among its parent node's children while also explicitly
/// persisting it.
#[test]
fn testIllegalNameManagedChild() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/thename")?;
    let child = new(NAME_DOC, &[])?;
    child.assign("nodename", "bad/name")?;
    child.assign("parent", &parent)?;
    parent
        .read("children")?
        .invoke("add", slice::from_ref(&child))?;
    expect_exception(
        ID_EXCEPTION,
        Some(
            "Nodename property \"nodename\" of document \"Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\NameDoc\" contains the illegal PHPCR value \"bad/name\"",
        ),
        || {
            t.dm.persist(&child)?;
            Ok(())
        },
    )?;
    Ok(())
}
