//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/DetachTest.php

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = CMS_USER;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    let user = node.add_node("lsmith", None)?;
    user.set_property("username", &Value::from("lsmith"), None)?;
    user.set_property("numbers", &list([3, 1, 2]), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { r#type, dm })
}

#[test]
fn testDetachNewObject() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    t.dm.detach(&user)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let check = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_equals("beberlei", check.read("username")?);
    Ok(())
}

#[test]
fn testDetachedKnownObject() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.detach(&user)?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.persist(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testDetach() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    user.assign("username", "new-name")?;
    t.dm.detach(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let new_user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert_equals("lsmith", new_user.read("username")?);
    Ok(())
}

#[test]
fn testDetachWithPerist() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    user.assign("username", "new-name")?;
    t.dm.detach(&user)?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.persist(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testDetachWithMove() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    user.assign("username", "new-name")?;
    t.dm.detach(&user)?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.move_to(&user, "/functional/user2")?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testDetachWithRemove() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    user.assign("username", "new-name")?;
    t.dm.detach(&user)?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.remove(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testDetachWithChildren() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(None, "/functional")?;
    t.dm.detach(&parent)?;
    Ok(())
}
