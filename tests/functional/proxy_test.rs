//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ProxyTest.php

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const PARENT_DOC: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ParentDoc";
const DOC_WITHOUT_ID: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\DocWithoutId";
const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";
const CHILD_WITH_FIELDS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ChildWithFields";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture { dm })
}

#[test]
fn testProxyProperty() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user =
        t.dm.get_reference(&class_of(&user), &text(&user.read("id")?))?;
    assert_object_has_property("name", &user, true);
    assert_equals("Dominik", user.read("name")?);
    Ok(())
}

#[test]
fn testProxyUniqueness() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user =
        t.dm.get_reference(&class_of(&user), &text(&user.read("id")?))?;
    assert_equals("Dominik", user.read("name")?);
    assert_same(
        t.dm.get_reference(&class_of(&user), &text(&user.read("id")?))?,
        &user,
    );
    Ok(())
}

#[test]
fn testProxyImplicit() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    let assistant = new(CMS_USER, &[])?;
    assistant.assign("username", "bimbo")?;
    user.assign("child", &assistant)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, &text(&user.read("id")?))?;
    let assistant =
        t.dm.find(None, &format!("{}/assistant", text(&user.read("id")?)))?;
    assert_same(&assistant, user.read("child")?);
    Ok(())
}

#[test]
fn testChildWithoutId() -> TestResult {
    let t = set_up()?;
    let node = reset_functional_node(&t.dm)?;
    let parent_id = format!("{}/parent", node.get_path()?);
    let parent = new(PARENT_DOC, &[])?;
    parent.assign("id", &parent_id)?;
    let doc = new(DOC_WITHOUT_ID, &[])?;
    doc.assign("parent", &parent)?;
    doc.assign("nodename", "foo")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, &parent_id)?;
    let doc = parent.read("children")?.invoke("current", &[])?;
    assert_instance_of(PROXY, &doc);
    assert_instance_of(DOC_WITHOUT_ID, &doc);
    assert_equals("foo", doc.read("nodename")?);
    assert_instance_of(PARENT_DOC, doc.read("parent")?);
    Ok(())
}

#[test]
fn testProxyAwakesOnFields() -> TestResult {
    let t = set_up()?;
    let node = reset_functional_node(&t.dm)?;
    let parent_id = format!("{}/parent", node.get_path()?);
    let parent = new(PARENT_DOC, &[])?;
    parent.assign("id", &parent_id)?;
    let child = new(CHILD_WITH_FIELDS, &[])?;
    child.assign("parent", &parent)?;
    child.assign("nodename", "foo")?;
    child.assign("title", "child")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, &parent_id)?;
    let child = parent.read("children")?.invoke("current", &[])?;
    assert_same(false, child.read("__isInitialized__")?);
    assert_equals("child", child.read("title")?);
    Ok(())
}

#[test]
fn testProxyAwakesOnNodeName() -> TestResult {
    let t = set_up()?;
    let node = reset_functional_node(&t.dm)?;
    let parent_id = format!("{}/parent", node.get_path()?);
    let parent = new(PARENT_DOC, &[])?;
    parent.assign("id", &parent_id)?;
    let child = new(CHILD_WITH_FIELDS, &[])?;
    child.assign("parent", &parent)?;
    child.assign("nodename", "foo")?;
    child.assign("title", "child")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, &parent_id)?;
    let child = parent.read("children")?.invoke("current", &[])?;
    assert_same(false, child.read("__isInitialized__")?);
    assert_equals("foo", child.read("nodename")?);
    Ok(())
}
