//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/MoveTest.php

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_TEAM_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsTeamUser";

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
    // remove node for root tests
    let session = dm.get_phpcr_session();
    let root = session.get_node("/", -1)?;
    if root.has_node("dbu")? {
        root.get_node("dbu")?.remove()?;
        session.save()?;
    }
    Ok(Fixture { r#type, dm })
}

#[test]
fn testMove() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.move_to(&user, "/functional/user2")?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(user.is_null());
    Ok(())
}

#[test]
fn testMoveWithClear() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.move_to(&user, "/functional/user2")?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testMoveWithPersist() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.move_to(&user, "/functional/user2")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testMoveFirstPersist() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    user.assign("username", "new name")?;
    t.dm.persist(&user)?;
    t.dm.move_to(&user, "/functional/user2")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    assert_equals("new name", user.read("username")?);
    Ok(())
}

#[test]
fn testMoveThenRemove() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.move_to(&user, "/functional/user2")?;
    t.dm.remove(&user)?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(user.is_null());
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(user.is_null());
    Ok(())
}

#[test]
fn testMoveNoFlush() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.move_to(&user, "/functional/user2")?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testMoveWithChild() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user1.is_null());
    let user2 = new(CMS_TEAM_USER, &[])?;
    user2.assign("username", "jwage")?;
    user2.assign("parent", &user1)?;
    let user3 = new(CMS_TEAM_USER, &[])?;
    user3.assign("username", "beberlei")?;
    user3.assign("parent", &user2)?;
    t.dm.persist(&user3)?;
    t.dm.flush()?;
    let user1 = t.dm.find(t.r#type, "/functional/lsmith")?;
    t.dm.move_to(&user1, "/functional/user2")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/user2")?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/user2/jwage")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/user2/jwage/beberlei")?;
    assert!(!user.is_null());
    t.dm.move_to(&user1, "/functional/lsmith")?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/lsmith/jwage")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/lsmith/jwage/beberlei")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testRemoveThenMove() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    t.dm.move_to(&user, "/functional/user2")?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/user2")?;
    assert!(!user.is_null());
    let user = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(user.is_null());
    Ok(())
}

#[test]
fn testMoveUpdateFields() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/lsmith")?;
    assert!(!user1.is_null());
    let user2 = new(CMS_TEAM_USER, &[])?;
    user2.assign("username", "jwage")?;
    user2.assign("parent", &user1)?;
    let user3 = new(CMS_TEAM_USER, &[])?;
    user3.assign("username", "beberlei")?;
    user3.assign("parent", &user2)?;
    t.dm.persist(&user3)?;
    t.dm.flush()?;
    // property is updated after flush
    assert_equals("beberlei", user3.read("nodename")?);
    assert_same(&user2, user3.read("parent")?);
    t.dm.move_to(&user3, "/functional/lsmith/user")?;
    t.dm.flush()?;
    assert_equals("user", user3.read("nodename")?);
    assert_same(&user1, user3.read("parent")?);
    Ok(())
}

#[test]
fn testMoveToRootByParent() -> TestResult {
    let t = set_up()?;
    let user2 = new(CMS_TEAM_USER, &[])?;
    user2.assign("username", "dbu")?;
    user2.assign("parent", t.dm.find(None, "/functional/lsmith")?)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/functional/lsmith/dbu")?;
    assert_instance_of(CMS_TEAM_USER, &user);
    let root = t.dm.find(None, "/")?;
    user.invoke("setParentDocument", slice::from_ref(&root))?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/dbu")?;
    assert_instance_of(CMS_TEAM_USER, &user);
    Ok(())
}
