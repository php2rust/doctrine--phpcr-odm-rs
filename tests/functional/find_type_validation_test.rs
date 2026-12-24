//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/FindTypeValidationTest.php

use crate::support::prelude::*;

const TYPE_USER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TypeUser";
const TYPE_TEAM_USER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TypeTeamUser";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = TYPE_USER;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    let user = node.add_node("user", None)?;
    user.set_property("username", &Value::from("lsmith"), None)?;
    user.set_property("note", &Value::from("test"), None)?;
    user.set_property("numbers", &list([3, 1, 2]), None)?;
    user.set_property("parameters", &list(["bar", "dong"]), None)?;
    user.set_property("parameterKey", &list(["foo", "ding"]), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { r#type, dm })
}

#[test]
fn testFind() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert_instance_of(t.r#type, &user);
    assert_equals("/functional/user", user.read("id")?);
    assert_equals("lsmith", user.read("username")?);
    assert_equals(list([3, 1, 2]), user.read("numbers")?);
    // subsequent find must find the same object again
    let user_again = t.dm.find(t.r#type, "functional/user")?;
    assert_instance_of(t.r#type, &user);
    assert_same(&user, &user_again);
    let user_again = t.dm.find(t.r#type, "functional/user")?;
    assert_instance_of(t.r#type, &user);
    assert_same(&user, &user_again);
    Ok(())
}

#[test]
fn testFindWithNamespace() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(TYPE_USER, "functional/user")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testFindAutoclass() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(None, "/functional/user")?;
    assert_instance_of(t.r#type, &user);
    Ok(())
}

/// TypeUser is a superclass of TypeTeamUser.
#[test]
fn testInheritance() -> TestResult {
    let t = set_up()?;
    let user = new(TYPE_TEAM_USER, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    user.assign("name", "inheritance")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(t.r#type, "/functional/test")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    assert_equals(user.read("numbers")?, user_new.read("numbers")?);
    assert_equals(user.read("name")?, user_new.read("name")?);
    Ok(())
}

/// TypeTeamUser is not a superclass of User.
#[test]
fn testNotInstanceOf() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(TYPE_TEAM_USER, "/functional/user")?;
    assert!(user.is_null());
    Ok(())
}

/// TypeTeamUser is not a superclass of User. Still works when loading from cache.
#[test]
fn testCacheNotInstanceOf() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert_instance_of(t.r#type, &user);
    let user = t.dm.find(TYPE_TEAM_USER, "/functional/user")?;
    assert!(user.is_null());
    Ok(())
}

/// TypeTeamUser is not a superclass of User.
#[test]
fn testManyNotInstanceOf() -> TestResult {
    let t = set_up()?;
    let users =
        t.dm.find_many(TYPE_TEAM_USER, &["/functional/user".to_owned()])?;
    assert_count(0, &users)?;
    Ok(())
}
