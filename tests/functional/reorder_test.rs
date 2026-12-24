//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ReorderTest.php

use crate::support::prelude::*;

const GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    dm: Dm,
    children_names: Value,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let repository = dm.get_phpcr_session().get_repository()?;
    if !repository
        .get_descriptor("node.type.management.orderable.child.nodes.supported")?
        .is_truthy()
    {
        panic!("skipped");
    }
    let node = reset_functional_node(&dm)?;
    let parent = dm.find(None, &node.get_path()?)?;
    let node1 = new(GENERIC, &[])?;
    node1.invoke("setParentDocument", slice::from_ref(&parent))?;
    node1.invoke("setNodename", &[Value::from("source")])?;
    dm.persist(&node1)?;
    let children_names = list(["first", "second", "third", "fourth"]);
    for (_, child_name) in entries(&children_names)? {
        let child = new(GENERIC, &[])?;
        child.invoke("setNodename", slice::from_ref(&child_name))?;
        child.invoke("setParentDocument", slice::from_ref(&node1))?;
        dm.persist(&child)?;
    }
    let node2 = new(GENERIC, &[])?;
    node2.invoke("setNodename", &[Value::from("target")])?;
    node2.invoke("setParentDocument", slice::from_ref(&parent))?;
    dm.persist(&node2)?;
    dm.flush()?;
    dm.clear()?;
    Ok(Fixture { dm, children_names })
}

#[test]
fn testReorder() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderMultiple() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.reorder(&parent, "third", "fourth", false)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert_same(
        list(["second", "first", "fourth", "third"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderNoop() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "first", "second", true)?;
    t.dm.flush()?;
    assert_same(&t.children_names, get_children_names(&children)?);
    Ok(())
}

#[test]
fn testReorderBeforeFirst() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "second", "first", true)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderAfterLast() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "first", "fourth", false)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert_same(
        list(["second", "third", "fourth", "first"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderUpdatesChildren() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    let children = parent.invoke("getChildren", &[])?;
    assert_same(&t.children_names, get_children_names(&children)?);
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderBeforeMove() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.move_to(&parent, "/functional/target/new")?;
    t.dm.flush()?;
    let parent = t.dm.find(None, "/functional/target/new")?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testReorderAfterMove() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    t.dm.move_to(&parent, "/functional/target/new")?;
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.flush()?;
    let parent = t.dm.find(None, "/functional/target/new")?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testRemoveAfterReorder() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.remove(&parent)?;
    t.dm.flush()?;
    let parent = t.dm.find(None, "/functional/source")?;
    assert!(parent.is_null());
    Ok(())
}

#[test]
fn testReorderAfterRemove() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    t.dm.remove(&parent)?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.reorder(&parent, "first", "second", false)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testReorderParentProxy() -> TestResult {
    let t = set_up()?;
    let first = t.dm.find(None, "/functional/source/first")?;
    let parent = first.invoke("getParentDocument", &[])?;
    t.dm.reorder(&parent, "first", "second", false)?;
    t.dm.flush()?;
    assert_same(
        list(["second", "first", "third", "fourth"]),
        get_children_names(&parent.invoke("getChildren", &[])?)?,
    );
    Ok(())
}

#[test]
fn testNumericNodes() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional/source")?;
    // The ChildrenCollection calls getKeys when taking a snapshot, and that can convert numeric string
    // node names into integer node names
    let numeric_nodes = list(["2017", "2018"]);
    for (_, numeric_node) in entries(&numeric_nodes)? {
        let child = new(GENERIC, &[])?;
        child.invoke("setNodename", slice::from_ref(&numeric_node))?;
        child.invoke("setParentDocument", slice::from_ref(&parent))?;
        t.dm.persist(&child)?;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    // Force the numeric children to load and take a snapshot.
    let parent = t.dm.find(None, "/functional/source")?;
    parent
        .invoke("getChildren", &[])?
        .invoke("initialize", &[])?;
    parent
        .invoke("getChildren", &[])?
        .invoke("takeSnapshot", &[])?;
    // Assert that no changesets are created, as nothing has changed.
    t.dm.get_unit_of_work().compute_change_sets()?;
    assert!(t.dm.get_unit_of_work().get_scheduled_updates().is_empty());
    Ok(())
}

fn get_children_names(children: &Value) -> TestResult<Value> {
    let mut result = Value::Array(PhpArray::new());
    for (name, _) in entries(children)? {
        push_to(&mut result, &name);
    }
    Ok(result.clone())
}
