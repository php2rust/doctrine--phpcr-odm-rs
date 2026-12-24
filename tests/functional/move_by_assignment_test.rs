//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/MoveByAssignmentTest.php

use crate::support::prelude::*;

const CMS_TEAM_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsTeamUser";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = CMS_TEAM_USER;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    let user = node.add_node("dbu", None)?;
    user.set_property("username", &Value::from("dbu"), None)?;
    user.set_property("status", &Value::from("created"), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    let user = node.add_node("team", None)?;
    user.set_property("username", &Value::from("team"), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testRenameByAssignment() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(!user.is_null());
    user.assign("nodename", "davidbu")?;
    user.assign("status", "moved")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/davidbu")?;
    assert!(!user1.is_null());
    assert_equals("moved", user.read("status")?);
    let user1 = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(user1.is_null());
    Ok(())
}

#[test]
fn testMoveByAssignment() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(!user.is_null());
    let team = t.dm.find(t.r#type, "/functional/team")?;
    assert!(!team.is_null());
    user.assign("parent", &team)?;
    user.assign("status", "moved")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/team/dbu")?;
    assert!(!user1.is_null());
    assert_equals("moved", user.read("status")?);
    let user1 = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(user1.is_null());
    Ok(())
}

#[test]
fn testMoveAndRenameByAssignment() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(!user.is_null());
    let team = t.dm.find(t.r#type, "/functional/team")?;
    assert!(!team.is_null());
    user.assign("nodename", "davidbu")?;
    user.assign("parent", &team)?;
    user.assign("status", "moved")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/team/davidbu")?;
    assert!(!user1.is_null());
    assert_equals("moved", user.read("status")?);
    let user1 = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(user1.is_null());
    Ok(())
}

#[test]
fn testMoveByAssignmentWithProxy() -> TestResult {
    let t = set_up()?;
    let user = t.node.get_node("dbu")?.add_node("assistant", None)?;
    user.set_property("username", &Value::from("foo"), None)?;
    user.set_property("status", &Value::from("created"), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(t.r#type),
        Some(PropertyType::STRING),
    )?;
    t.dm.get_phpcr_session().save()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/dbu")?;
    assert!(!user.is_null());
    let team = t.dm.find(t.r#type, "/functional/team")?;
    assert!(!team.is_null());
    user.assign("parent", &team)?;
    assert_same(false, user.read("child")?.invoke("__isInitialized", &[])?);
    t.dm.flush()?;
    assert_same(false, user.read("child")?.invoke("__isInitialized", &[])?);
    assert_equals(
        "/functional/team/dbu/assistant",
        user.read("child")?.invoke("getId", &[])?,
    );
    assert_equals("foo", user.read("child")?.invoke("getUsername", &[])?);
    Ok(())
}
