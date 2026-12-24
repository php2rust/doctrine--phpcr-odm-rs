//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/RefreshTest.php

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_GROUP: &str = "Doctrine\\Tests\\Models\\CMS\\CmsGroup";
const PARENT_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\ParentTestObj";
const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { dm })
}

#[test]
fn testBasicRefresh() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("id", "/functional/Guilherme")?;
    user.assign("username", "gblanco")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    user.assign("username", "mascot")?;
    assert_equals("mascot", user.read("username")?);
    t.dm.refresh(&user)?;
    assert_equals("gblanco", user.read("username")?);
    Ok(())
}

#[test]
fn testRefreshResetsCollection() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("id", "/functional/Guilherme")?;
    user.assign("username", "gblanco")?;
    // Add a group
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "12345")?;
    group1.assign("id", "/functional/group1")?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    // Add a group
    let group2 = new(CMS_GROUP, &[])?;
    group2.assign("name", "54321")?;
    group2.assign("id", "/functional/group2")?;
    t.dm.persist(&user)?;
    t.dm.persist(&group1)?;
    t.dm.persist(&group2)?;
    t.dm.flush()?;
    user.invoke("addGroup", slice::from_ref(&group2))?;
    assert_count(2, user.read("groups")?)?;
    t.dm.refresh(&user)?;
    assert_count(1, user.read("groups")?)?;
    Ok(())
}

#[test]
fn testRefreshProxy() -> TestResult {
    let t = set_up()?;
    let parent = new(PARENT_TEST_OBJ, &[])?;
    parent.assign("id", "/functional/parent")?;
    parent.assign("name", "parent")?;
    let child = new(PARENT_TEST_OBJ, &[])?;
    child.assign("id", "/functional/parent/child")?;
    child.assign("name", "child")?;
    t.dm.persist(&parent)?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let child = t.dm.find(None, "/functional/parent/child")?;
    assert_instance_of(PROXY, child.read("parent")?);
    assert_instance_of(PARENT_TEST_OBJ, child.read("parent")?);
    child.read("parent")?.assign("name", "x")?;
    t.dm.refresh(&child.read("parent")?)?;
    assert_equals("parent", child.read("parent")?.read("name")?);
    Ok(())
}

#[test]
fn testRefreshDetached() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("id", "/functional/Guilherme")?;
    user.assign("username", "gblanco")?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.refresh(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testRefreshCollection() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("id", "/functional/Guilherme")?;
    user.assign("username", "gblanco")?;
    // Add a group
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "12345")?;
    group1.assign("id", "/functional/group1")?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    // Add a group
    let group2 = new(CMS_GROUP, &[])?;
    group2.assign("name", "54321")?;
    group2.assign("id", "/functional/group2")?;
    t.dm.persist(&user)?;
    t.dm.persist(&group1)?;
    t.dm.persist(&group2)?;
    t.dm.flush()?;
    user.invoke("addGroup", slice::from_ref(&group2))?;
    assert_count(2, user.read("groups")?)?;
    user.read("groups")?.invoke("refresh", &[])?;
    assert_count(1, user.read("groups")?)?;
    Ok(())
}
