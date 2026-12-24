//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Hierarchy/ChildrenTest.php

use crate::support::prelude::*;

const CHILDREN_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenTestObj";
const PERSISTENT_COLLECTION: &str = "Doctrine\\ODM\\PHPCR\\PersistentCollection";
const CHILDREN_REFERRER_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenReferrerTestObj";
const CHILDREN_REFERENCEABLE_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenReferenceableTestObj";
const CHILDREN_PARENT_AND_NAME_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenParentAndNameTestObj";
const CHILDREN_AUTONAME_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenAutonameTestObj";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const TEST_RESET_REORDERING_LISTENER: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\TestResetReorderingListener";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = CHILDREN_TEST_OBJ;
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let parent = new(CHILDREN_TEST_OBJ, &[])?;
    parent.assign("id", "/functional/parent")?;
    parent.assign("name", "Parent")?;
    dm.persist(&parent)?;
    dm.flush()?;
    dm.clear()?;
    Ok(Fixture { r#type, dm })
}

#[test]
fn testChildrenCollection() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let col = t.dm.get_children(&parent, None, -1, None)?;
    assert_count(4, &col)?;
    let child_a = col.at("Child A")?;
    assert_equals("Child A", child_a.read("name")?);
    assert_equals("Child A", col.invoke("key", &[])?);
    let col = t.dm.get_children(&parent, Some("Child*"), -1, None)?;
    assert_count(4, &col)?;
    let col = t.dm.get_children(&parent, Some("*A"), -1, None)?;
    assert_count(1, &col)?;
    assert_same(&child_a, col.invoke("first", &[])?);
    t.dm.clear()?;
    t.dm.find(t.r#type, "/functional/parent/Child D")?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(CHILDREN_TEST_OBJ, &parent);
    let col = t.dm.get_children(&parent, None, -1, None)?;
    assert_equals("Child A", col.invoke("key", &[])?);
    t.dm.clear()?;
    t.dm.find(t.r#type, "/functional/parent/Child D")?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(CHILDREN_TEST_OBJ, &parent);
    assert_equals("Child A", parent.read("allChildren")?.invoke("key", &[])?);
    Ok(())
}

#[test]
fn testSliceChildrenCollection() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let collection = parent.read("allChildren")?.invoke(
        "sliceByChildName",
        &[Value::from("Child B"), Value::from(2)],
    )?;
    assert_equals(list(["Child B", "Child C"]), keys(&collection)?);
    parent.read("allChildren")?.invoke("initialize", &[])?;
    let collection = parent.read("allChildren")?.invoke(
        "sliceByChildName",
        &[Value::from("Child B"), Value::from(2)],
    )?;
    assert_equals(list(["Child B", "Child C"]), keys(&collection)?);
    Ok(())
}

#[test]
fn testNoChildrenInitOnFlush() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    t.dm.flush()?;
    assert_same(
        false,
        parent.read("allChildren")?.invoke("isInitialized", &[])?,
    );
    Ok(())
}

#[test]
fn testLazyLoading() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    // lazy loaded
    assert_count(0, parent.read("aChildren")?.invoke("unwrap", &[])?)?;
    assert_count(0, parent.read("allChildren")?.invoke("unwrap", &[])?)?;
    assert_count(1, parent.read("aChildren")?)?;
    assert_count(4, parent.read("allChildren")?)?;
    assert_same(
        false,
        parent
            .read("aChildren")?
            .invoke("contains", &[new(CHILDREN_TEST_OBJ, &[])?])?,
    );
    assert_same(
        true,
        parent
            .read("allChildren")?
            .invoke("containsKey", &[Value::from("Child D")])?,
    );
    let slice = persistent(&parent.read("allChildren")?).slice_by_child_name("Child B", Some(2))?;
    assert_equals("Child B", keys(&Value::Array(slice))?.at(0)?);
    assert_count(
        2,
        parent.read("allChildren")?.invoke(
            "sliceByChildName",
            &[Value::from("Child B"), Value::from(2)],
        )?,
    )?;
    assert_same(
        false,
        parent.read("aChildren")?.invoke("isInitialized", &[])?,
    );
    assert_same(
        false,
        parent.read("allChildren")?.invoke("isInitialized", &[])?,
    );
    // loaded
    parent.push("aChildren", new(CHILDREN_TEST_OBJ, &[])?)?;
    assert_count(2, parent.read("aChildren")?)?;
    assert_instance_of(PERSISTENT_COLLECTION, parent.read("aChildren")?);
    assert_same(
        true,
        parent.read("aChildren")?.invoke("isInitialized", &[])?,
    );
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child C")])?;
    assert_count(3, parent.read("allChildren")?)?;
    assert_same(
        true,
        parent.read("allChildren")?.invoke("isInitialized", &[])?,
    );
    Ok(())
}

#[test]
fn testChildrenOfReference() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(CHILDREN_REFERRER_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrerTestObj")?;
    let refererenceable_test_obj = new(CHILDREN_REFERENCEABLE_TEST_OBJ, &[])?;
    refererenceable_test_obj.assign("id", "/functional/referenceableTestObj")?;
    refererenceable_test_obj.assign("name", "referenceableTestObj")?;
    referrer_test_obj.assign("reference", &refererenceable_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    let children_test_obj = new(CHILDREN_TEST_OBJ, &[])?;
    children_test_obj.assign("id", "/functional/referenceableTestObj/childrenTestObj")?;
    children_test_obj.assign("name", "childrenTestObj")?;
    t.dm.persist(&children_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    assert_count(1, referrer.read("reference")?.read("allChildren")?)?;
    assert_equals(
        "childrenTestObj",
        referrer
            .read("reference")?
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    Ok(())
}

/// New parent, insert an array of children with an assigned id.
#[test]
fn testInsertNewAssignedId() -> TestResult {
    let t = set_up()?;
    t.dm.find(t.r#type, "/functional/parent")?;
    let new_parent = new(CHILDREN_TEST_OBJ, &[])?;
    new_parent.assign("id", "/functional/parent/new")?;
    let mut children = Value::Array(PhpArray::new());
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/new/Child Create-1")?;
    child.assign("name", "Child A")?;
    push_to(&mut children, &child);
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/new/Child Create-2")?;
    child.assign("name", "Child B")?;
    push_to(&mut children, &child);
    new_parent.assign("allChildren", &children)?;
    t.dm.persist(&new_parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let new_parent = t.dm.find(t.r#type, "/functional/parent/new")?;
    assert_count(2, new_parent.read("allChildren")?)?;
    Ok(())
}

/// Existing parent without children, insert an array of children with an assigned id.
#[test]
fn testInsertExistingAssignedId() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let mut children = Value::Array(PhpArray::new());
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child Create-1")?;
    child.assign("name", "Child A")?;
    push_to(&mut children, &child);
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child Create-2")?;
    child.assign("name", "Child B")?;
    push_to(&mut children, &child);
    parent.assign("allChildren", &children)?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(2, parent.read("allChildren")?)?;
    Ok(())
}

/// Existing parent without children, insert children with parent and name strategy.
#[test]
fn testInsertExistingNamedChild() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/parent")?;
    let child = new(CHILDREN_PARENT_AND_NAME_TEST_OBJ, &[])?;
    child.assign("name", "explicit")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    assert_equals("/functional/parent/explicit", child.read("id")?);
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/parent")?;
    assert_count(1, parent.read("allChildren")?)?;
    Ok(())
}

/// New parent, insert children with parent and name strategy.
#[test]
fn testInsertNewNamedChild() -> TestResult {
    let t = set_up()?;
    let new_parent = new(CHILDREN_TEST_OBJ, &[])?;
    new_parent.assign("id", "/functional/parent/new")?;
    let child = new(CHILDREN_PARENT_AND_NAME_TEST_OBJ, &[])?;
    child.assign("name", "explicit")?;
    new_parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    t.dm.persist(&new_parent)?;
    t.dm.flush()?;
    assert_equals("/functional/parent/new/explicit", child.read("id")?);
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/parent/new")?;
    assert_count(1, parent.read("allChildren")?)?;
    Ok(())
}

/// Insert children at existing parent with custom id strategy.
#[test]
fn testInsertExistingCustomIdStrategy() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let mut children = Value::Array(PhpArray::new());
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("name", "ChildA")?;
    push_to(&mut children, &child);
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("name", "ChildB")?;
    push_to(&mut children, &child);
    parent.assign("allChildren", &children)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(2, parent.read("allChildren")?)?;
    Ok(())
}

/// Insert child at existing parent, with autoname strategy.
#[test]
fn testInsertExistingAutoname() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/parent")?;
    assert_instance_of(CHILDREN_TEST_OBJ, &parent);
    parent
        .read("allChildren")?
        .invoke("add", &[new(CHILDREN_AUTONAME_TEST_OBJ, &[])?])?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/parent")?;
    assert_count(1, parent.read("allChildren")?)?;
    Ok(())
}

/// Insert the parent and children at the same time, autoname strategy.
#[test]
fn testInsertNewAutoname() -> TestResult {
    let t = set_up()?;
    let new_parent = new(CHILDREN_TEST_OBJ, &[])?;
    new_parent.assign("id", "/functional/parent/new")?;
    new_parent
        .read("allChildren")?
        .invoke("add", &[new(CHILDREN_AUTONAME_TEST_OBJ, &[])?])?;
    t.dm.persist(&new_parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/parent/new")?;
    assert_instance_of(CHILDREN_TEST_OBJ, &parent);
    assert_count(1, parent.read("allChildren")?)?;
    Ok(())
}

/// A children field must always be a collection/array. It can't be a single document.
#[test]
fn testInsertNoArray() -> TestResult {
    let t = set_up()?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child Create-1")?;
    child.assign("name", "Child A")?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    parent.assign("allChildren", &child)?;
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
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    parent.assign("allChildren", list(["This is not an object"]))?;
    t.dm.persist(&parent)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testRemoveChildParent() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(4, parent.read("allChildren")?)?;
    t.dm.remove(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert!(parent.is_null());
    Ok(())
}

#[test]
fn testModifyChildren() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(4, parent.read("allChildren")?)?;
    let child = parent.read("allChildren")?.invoke("first", &[])?;
    child.assign("name", "New name")?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child B")])?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child C")])?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child E")?;
    child.assign("name", "Child E")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    assert_count(3, parent.read("allChildren")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_equals(
        "New name",
        parent
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    assert_count(3, parent.read("allChildren")?)?;
    parent.read("allChildren")?.invoke("clear", &[])?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(0, parent.read("allChildren")?)?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child F")?;
    child.assign("name", "Child F")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child G")?;
    child.assign("name", "Child G")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(2, parent.read("allChildren")?)?;
    Ok(())
}

#[test]
fn testReplaceChildren() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    assert_count(4, parent.read("allChildren")?)?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child A")])?;
    let new_child = new(CHILDREN_TEST_OBJ, &[])?;
    new_child.assign("name", "Child A")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&new_child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_same(
        true,
        parent
            .read("allChildren")?
            .invoke("containsKey", &[Value::from("Child A")])?,
    );
    assert_same(
        false,
        parent
            .read("allChildren")?
            .invoke("containsKey", &[Value::from("0")])?,
    );
    assert_equals(
        "Child A",
        parent.read("allChildren")?.at("Child A")?.read("name")?,
    );
    Ok(())
}

#[test]
fn testReorderChildren() -> TestResult {
    let t = set_up()?;
    if !t
        .dm
        .get_phpcr_session()
        .get_repository()?
        .get_descriptor("node.type.management.orderable.child.nodes.supported")?
        .is_truthy()
    {
        panic!("skipped");
    }
    // run this test again to prepare the database
    test_modify_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(2, parent.read("allChildren")?)?;
    let data = map([
        ("Child G", parent.read("allChildren")?.invoke("last", &[])?),
        ("Child F", parent.read("allChildren")?.invoke("first", &[])?),
    ]);
    let first = parent.read("allChildren")?.invoke("first", &[])?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child F")])?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&first))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(count(&data)?, parent.read("allChildren")?)?;
    assert_equals(
        keys(&data)?,
        parent.read("allChildren")?.invoke("getKeys", &[])?,
    );
    let child1 = new(CHILDREN_TEST_OBJ, &[])?;
    child1.assign("name", "Child H")?;
    let child2 = new(CHILDREN_TEST_OBJ, &[])?;
    child2.assign("name", "Child I")?;
    let child3 = new(CHILDREN_TEST_OBJ, &[])?;
    child3.assign("name", "Child J")?;
    let data = map([
        ("Child I", child2),
        ("Child H", child1),
        ("Child F", parent.read("allChildren")?.invoke("last", &[])?),
        ("Child G", parent.read("allChildren")?.invoke("first", &[])?),
        ("Child J", child3),
    ]);
    parent.assign("allChildren", array_collection(data.clone()))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(count(&data)?, parent.read("allChildren")?)?;
    assert_equals(
        keys(&data)?,
        parent.read("allChildren")?.invoke("getKeys", &[])?,
    );
    let last = parent.read("allChildren")?.invoke("last", &[])?;
    parent
        .read("allChildren")?
        .invoke("remove", &[parent.read("allChildren")?.invoke("key", &[])?])?;
    let secondlast = parent.read("allChildren")?.invoke("last", &[])?;
    parent
        .read("allChildren")?
        .invoke("remove", &[parent.read("allChildren")?.invoke("key", &[])?])?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&last))?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&secondlast))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let keys = list(["Child I", "Child H", "Child F", "Child J", "Child G"]);
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(count(&keys)?, parent.read("allChildren")?)?;
    assert_equals(&keys, parent.read("allChildren")?.invoke("getKeys", &[])?);
    Ok(())
}

#[test]
fn testReorderChildrenLast() -> TestResult {
    let t = set_up()?;
    if !t
        .dm
        .get_phpcr_session()
        .get_repository()?
        .get_descriptor("node.type.management.orderable.child.nodes.supported")?
        .is_truthy()
    {
        panic!("skipped");
    }
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    assert_count(4, parent.read("allChildren")?)?;
    let children_collection = parent.read("allChildren")?;
    let children = children_collection.invoke("toArray", &[])?;
    children_collection.invoke("clear", &[])?;
    let expected_order = list(["Child A", "Child D", "Child C", "Child B"]);
    for (_, name) in entries(&expected_order)? {
        children_collection.invoke("set", &[name.clone(), children.at(to_key(&name))?])?;
    }
    assert_equals(
        &expected_order,
        parent.read("allChildren")?.invoke("getKeys", &[])?,
    );
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(4, parent.read("allChildren")?)?;
    assert_equals(
        &expected_order,
        parent.read("allChildren")?.invoke("getKeys", &[])?,
    );
    Ok(())
}

/// Reorder the children but reset the order in the preUpdate event
/// Tests that the previously compute document change set gets overwritten.
#[test]
fn testResetReorderChildren() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let listener = object_listener(&new(TEST_RESET_REORDERING_LISTENER, &[])?);
    t.dm.get_event_manager()
        .add_event_listener(&["preUpdate"], Arc::clone(&listener));
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    assert_equals(
        "Child A",
        parent
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child A")])?;
    let new_child = new(CHILDREN_TEST_OBJ, &[])?;
    new_child.assign("name", "Child A")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&new_child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_equals(
        "Child A",
        parent
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    t.dm.get_event_manager()
        .remove_event_listener(&["preUpdate"], &listener);
    Ok(())
}

/// Rename the nodename of a child.
#[test]
fn testRenameChildren() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let child = new(CHILDREN_PARENT_AND_NAME_TEST_OBJ, &[])?;
    child.assign("name", "original")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let child = parent.read("allChildren")?.invoke("first", &[])?;
    assert_instance_of(CHILDREN_PARENT_AND_NAME_TEST_OBJ, &child);
    assert_equals("original", child.read("name")?);
    child.assign("name", "different")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(1, parent.read("allChildren")?)?;
    assert_equals(
        "different",
        parent
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    Ok(())
}

/// Move a child out of the children collection.
#[test]
fn testMoveChildren() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let child = parent.read("allChildren")?.invoke("first", &[])?;
    t.dm.move_to(&child, "/functional/elsewhere")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let child = t.dm.find(None, "/functional/elsewhere")?;
    assert_instance_of(t.r#type, &child);
    let parent = t.dm.find(None, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    assert_count(3, parent.read("allChildren")?)?;
    Ok(())
}

#[test]
fn testMoveByAssignment() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let other = new(CHILDREN_TEST_OBJ, &[])?;
    other.assign("id", "/functional/other")?;
    t.dm.persist(&other)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_instance_of(t.r#type, &parent);
    assert_count(4, parent.read("allChildren")?)?;
    let other = t.dm.find(t.r#type, "/functional/other")?;
    other
        .read("allChildren")?
        .invoke("add", &[parent.read("allChildren")?.at("Child A")?])?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testMoveByUpdateId() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let child = parent.read("allChildren")?.invoke("first", &[])?;
    child.assign("id", "/functional/elsewhere")?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

fn create_children(t: &Fixture) -> TestResult {
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child A")?;
    child.assign("name", "Child A")?;
    t.dm.persist(&child)?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child B")?;
    child.assign("name", "Child B")?;
    t.dm.persist(&child)?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child C")?;
    child.assign("name", "Child C")?;
    t.dm.persist(&child)?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child D")?;
    child.assign("name", "Child D")?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    Ok(())
}

fn test_modify_children(t: &Fixture) -> TestResult {
    create_children(t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(4, parent.read("allChildren")?)?;
    let child = parent.read("allChildren")?.invoke("first", &[])?;
    child.assign("name", "New name")?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child B")])?;
    parent
        .read("allChildren")?
        .invoke("remove", &[Value::from("Child C")])?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child E")?;
    child.assign("name", "Child E")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    assert_count(3, parent.read("allChildren")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_equals(
        "New name",
        parent
            .read("allChildren")?
            .invoke("first", &[])?
            .read("name")?,
    );
    assert_count(3, parent.read("allChildren")?)?;
    parent.read("allChildren")?.invoke("clear", &[])?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(0, parent.read("allChildren")?)?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child F")?;
    child.assign("name", "Child F")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    let child = new(CHILDREN_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/Child G")?;
    child.assign("name", "Child G")?;
    parent
        .read("allChildren")?
        .invoke("add", slice::from_ref(&child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    assert_count(2, parent.read("allChildren")?)?;
    Ok(())
}

/// The methods as a template or a form calls them. Upstream: none.
#[test]
fn call_methods_of_the_collection_by_name() -> TestResult {
    let t = set_up()?;
    create_children(&t)?;
    let parent = t.dm.find(t.r#type, "/functional/parent")?;
    let Value::Object(children) = parent.read("allChildren")? else {
        panic!("a collection");
    };
    assert!(children.methods().iter().any(|name| name == "isEmpty"));
    let call = |name: &str, arguments: &[Value]| {
        children
            .call_method(name, arguments)
            .expect("a method of the collection")
    };
    assert_equals(4, call("count", &[])?);
    assert_equals(false, call("isEmpty", &[])?);
    assert_equals("Child A", call("key", &[])?);
    let first = call("first", &[])?;
    assert_equals("Child A", first.read("name")?);
    assert_equals(true, call("contains", slice::from_ref(&first))?);
    assert_equals(true, call("removeElement", &[first])?);
    assert_equals(3, call("count", &[])?);
    assert!(children.call_method("noMethod", &[]).is_none());
    let error = call("get", &[Value::Array(PhpArray::new())]).expect_err("a TypeError");
    assert_eq!("TypeError", error.class);
    Ok(())
}
