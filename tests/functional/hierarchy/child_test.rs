//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Hierarchy/ChildTest.php

use crate::support::prelude::*;

const CHILD_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildTestObj";
const CHILD_CHILD_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildChildTestObj";
const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";
const ID_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Id\\IdException";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const CHILD_REFERENCEABLE_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildReferenceableTestObj";
const CHILD_REFERRER_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildReferrerTestObj";

struct Fixture {
    r#type: &'static str,
    child_type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = CHILD_TEST_OBJ;
    let child_type = CHILD_CHILD_TEST_OBJ;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    Ok(Fixture {
        r#type,
        child_type,
        dm,
        node,
    })
}

#[test]
fn testInsertWithoutChild() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(!t.node.get_node("childtest")?.has_node("test")?);
    Ok(())
}

#[test]
fn testInsertWithUnnamedChild() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.node.get_node("childtest")?.has_node("test")?);
    assert_equals(
        "Child",
        one_or_many(
            t.node
                .get_node("childtest")?
                .get_node("test")?
                .get_property("name")?
                .get_string()?,
        ),
    );
    Ok(())
}

#[test]
fn testProxyForChildIsUsed() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let doc = t.dm.find(None, "/functional/childtest")?;
    assert_instance_of(t.r#type, &doc);
    assert_instance_of(PROXY, doc.read("child")?);
    Ok(())
}

#[test]
fn testInsertAddUnnamedChildLater() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(!t.node.get_node("childtest")?.has_node("test")?);
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    parent.assign("child", new(CHILD_CHILD_TEST_OBJ, &[])?)?;
    parent.read("child")?.assign("name", "Child")?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.node.get_node("childtest")?.has_node("test")?);
    assert_equals(
        "Child",
        one_or_many(
            t.node
                .get_node("childtest")?
                .get_node("test")?
                .get_property("name")?
                .get_string()?,
        ),
    );
    Ok(())
}

#[test]
fn testCreateConflictingName() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    child.assign("nodename", "different")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    expect_exception(ID_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

/// On creation, a conflicting child name is not ok. On update it is
/// allowed, so that a node can be moved away.
#[test]
fn testMoveAwayChild() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/childtest")?;
    assert_instance_of(t.r#type, &parent);
    assert_instance_of(t.child_type, parent.read("child")?);
    parent.read("child")?.assign("nodename", "different")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/childtest")?;
    assert_instance_of(t.r#type, &parent);
    assert!(parent.read("child")?.is_null());
    Ok(())
}

#[test]
fn testInsertArray() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", list([child.clone()]))?;
    child.assign("name", "Child")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testInsertNoObject() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("child", "This is not an object")?;
    child.assign("name", "Child")?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testUpdate() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    parent.read("child")?.assign("name", "Child changed")?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert_not_equals(
        "Child",
        one_or_many(
            t.node
                .get_node("childtest")?
                .get_node("test")?
                .get_property("name")?
                .get_string()?,
        ),
    );
    assert_equals(
        "Child changed",
        one_or_many(
            t.node
                .get_node("childtest")?
                .get_node("test")?
                .get_property("name")?
                .get_string()?,
        ),
    );
    Ok(())
}

/// Remove the parent node, even when children are modified.
#[test]
fn testRemove1() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    parent.read("child")?.assign("name", "Child changed")?;
    t.dm.remove(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(parent.is_null());
    Ok(())
}

/// Remove the child, check that parent->child is not set afterwards.
#[test]
fn testRemove2() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let child = t.dm.find(t.child_type, "/functional/childtest/test")?;
    t.dm.remove(&child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(parent.read("child")?.is_null());
    assert!(t.node.has_node("childtest")?);
    assert!(!t.node.get_node("childtest")?.has_node("test")?);
    Ok(())
}

/// Remove the parent node of multiple child level.
#[test]
fn testRemove3() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    // Lv1
    let child_lv1 = new(CHILD_REFERENCEABLE_TEST_OBJ, &[])?;
    child_lv1.assign("name", "Child-Lv1")?;
    parent.assign("child", &child_lv1)?;
    // Lv2
    let child_lv2 = new(CHILD_CHILD_TEST_OBJ, &[])?;
    child_lv2.assign("name", "Child-Lv2")?;
    child_lv1.assign("aChild", &child_lv2)?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(t.node.has_node("childtest")?);
    assert!(t.node.get_node("childtest")?.has_node("test")?);
    assert!(
        t.node
            .get_node("childtest")?
            .get_node("test")?
            .has_node("test")?
    );
    t.dm.remove(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(parent.is_null());
    Ok(())
}

#[test]
fn testChildSetNull() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    parent.read("child")?.assign("name", "new name")?;
    parent.assign("child", Value::Null)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(parent.read("child")?.is_null());
    Ok(())
}

#[test]
fn testMoveByAssignment() -> TestResult {
    let t = set_up()?;
    let original = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    original.assign("name", "Parent")?;
    original.assign("id", "/functional/original")?;
    original.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&original)?;
    let other = new(CHILD_TEST_OBJ, &[])?;
    other.assign("name", "newparent")?;
    other.assign("id", "/functional/newlocation")?;
    t.dm.persist(&other)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let original = t.dm.find(t.r#type, "/functional/original")?;
    let other = t.dm.find(t.r#type, "/functional/newlocation")?;
    other.assign("child", original.read("child")?)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testChildReplace() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("name", "Parent")?;
    parent.assign("id", "/functional/childtest")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    let new_child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    new_child.assign("name", "new name")?;
    parent.assign("child", &new_child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert_equals("new name", parent.read("child")?.read("name")?);
    Ok(())
}

#[test]
fn testModificationAfterPersist() -> TestResult {
    let t = set_up()?;
    let parent = new(CHILD_TEST_OBJ, &[])?;
    let child = new(CHILD_CHILD_TEST_OBJ, &[])?;
    parent.assign("id", "/functional/childtest")?;
    t.dm.persist(&parent)?;
    parent.assign("name", "Parent")?;
    parent.assign("child", &child)?;
    child.assign("name", "Child")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(!parent.read("child")?.is_null());
    assert_equals("Child", parent.read("child")?.read("name")?);
    parent.read("child")?.assign("name", "Changed")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/childtest")?;
    assert!(!parent.read("child")?.is_null());
    assert_equals("Changed", parent.read("child")?.read("name")?);
    Ok(())
}

#[test]
fn testChildOfReference() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(CHILD_REFERRER_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrerTestObj")?;
    let refererenceable_test_obj = new(CHILD_REFERENCEABLE_TEST_OBJ, &[])?;
    refererenceable_test_obj.assign("id", "/functional/referenceableTestObj")?;
    refererenceable_test_obj.assign("name", "referenceableTestObj")?;
    referrer_test_obj.assign("reference", &refererenceable_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    let child_test_obj = new(CHILD_TEST_OBJ, &[])?;
    child_test_obj.assign("id", "/functional/referenceableTestObj/test")?;
    child_test_obj.assign("name", "childTestObj")?;
    t.dm.persist(&child_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    assert_equals(
        "childTestObj",
        referrer.read("reference")?.read("aChild")?.read("name")?,
    );
    Ok(())
}
