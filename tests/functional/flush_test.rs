//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/FlushTest.php

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_TEAM_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsTeamUser";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";
const CMS_ADDRESS: &str = "Doctrine\\Tests\\Models\\CMS\\CmsAddress";
const UUID_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\UuidTestObj";
const UUID_TEST_TWO_UUID_FIELDS_OBJ: &str =
    "Doctrine\\Tests\\Models\\References\\UuidTestTwoUuidFieldsObj";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const CMS_GROUP: &str = "Doctrine\\Tests\\Models\\CMS\\CmsGroup";
const NODE_INTERFACE: &str = "PHPCR\\NodeInterface";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = CMS_USER;
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture { r#type, dm })
}

#[test]
fn testFlushSingleDocument() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "romanb")?;
    let user2 = new(CMS_USER, &[])?;
    user2.assign("username", "jwage")?;
    t.dm.persist(&user1)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user1 = t.dm.find(t.r#type, "/functional/romanb")?;
    assert_equals("romanb", user1.read("username")?);
    let user2 = t.dm.find(t.r#type, "/functional/jwage")?;
    assert_equals("jwage", user2.read("username")?);
    user1.assign("username", "changed")?;
    user2.assign("username", "changed")?;
    t.dm.flush_only(&user1)?;
    t.dm.clear()?;
    let check = t.dm.find(t.r#type, "/functional/romanb")?;
    assert_equals("changed", check.read("username")?);
    let check = t.dm.find(t.r#type, "/functional/jwage")?;
    assert_equals("jwage", check.read("username")?);
    Ok(())
}

#[test]
fn testFlushSingleDocumentThenFlush() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "romanb")?;
    let user2 = new(CMS_USER, &[])?;
    user2.assign("username", "jwage")?;
    t.dm.persist(&user1)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    user1.assign("username", "changed")?;
    user2.assign("username", "changed")?;
    t.dm.flush_only(&user1)?;
    let check = t.dm.find(t.r#type, "/functional/romanb")?;
    assert_equals("changed", check.read("username")?);
    t.dm.flush()?;
    let check = t.dm.find(t.r#type, "/functional/jwage")?;
    assert_equals("changed", check.read("username")?);
    Ok(())
}

#[test]
fn testFlushSingleDocumentWithParent() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "romanb")?;
    let user2 = new(CMS_TEAM_USER, &[])?;
    user2.assign("username", "jwage")?;
    user2.assign("parent", &user1)?;
    let user3 = new(CMS_TEAM_USER, &[])?;
    user3.assign("username", "beberlei")?;
    user3.assign("parent", &user2)?;
    t.dm.persist(&user3)?;
    t.dm.flush_only(&user3)?;
    let user1 = t.dm.find(t.r#type, "/functional/romanb")?;
    assert_equals("romanb", user1.read("username")?);
    let user2 = t.dm.find(t.r#type, "/functional/romanb/jwage")?;
    assert_equals("jwage", user2.read("username")?);
    let user3 = t.dm.find(t.r#type, "/functional/romanb/jwage/beberlei")?;
    assert_equals("beberlei", user3.read("username")?);
    user1.assign("username", "changed")?;
    user2.assign("username", "changed")?;
    user3.assign("username", "changed")?;
    t.dm.flush_only(&user3)?;
    let user1 = t.dm.find(t.r#type, "/functional/romanb")?;
    assert_equals("changed", user1.read("username")?);
    let user2 = t.dm.find(t.r#type, "/functional/romanb/jwage")?;
    assert_equals("changed", user2.read("username")?);
    let user3 = t.dm.find(t.r#type, "/functional/romanb/jwage/beberlei")?;
    assert_equals("changed", user3.read("username")?);
    Ok(())
}

#[test]
fn testFlushSingleManagedDocument() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    user.assign("status", "administrator")?;
    t.dm.flush_only(&user)?;
    t.dm.clear()?;
    let user = t.dm.find(&class_of(&user), &text(&user.read("id")?))?;
    assert_equals("administrator", user.read("status")?);
    Ok(())
}

#[test]
fn testFlushManyExplicitDocuments() -> TestResult {
    let t = set_up()?;
    let user_a = new(CMS_USER, &[])?;
    user_a.assign("username", "userA")?;
    let user_b = new(CMS_USER, &[])?;
    user_b.assign("username", "userB")?;
    let user_c = new(CMS_USER, &[])?;
    user_c.assign("username", "userC")?;
    t.dm.persist(&user_a)?;
    t.dm.persist(&user_b)?;
    t.dm.persist(&user_c)?;
    t.dm.flush_only(&list([user_a.clone(), user_b.clone(), user_c.clone()]))?;
    assert!(!user_a.read("id")?.is_null());
    assert!(!user_b.read("id")?.is_null());
    assert!(!user_c.read("id")?.is_null());
    Ok(())
}

#[test]
fn testFlushSingleUnmanagedDocument() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.flush_only(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFlushSingleAndNewDocument() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let other_user = new(CMS_USER, &[])?;
    other_user.assign("name", "Dominik2")?;
    other_user.assign("username", "domnikl2")?;
    other_user.assign("status", "developer")?;
    user.assign("status", "administrator")?;
    t.dm.persist(&other_user)?;
    t.dm.flush_only(&user)?;
    assert!(t.dm.contains(&other_user)?);
    assert!(!other_user.read("id")?.is_null());
    Ok(())
}

#[test]
fn testFlushAndCascadePersist() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let address = new(CMS_ADDRESS, &[])?;
    address.assign("city", "Springfield")?;
    address.assign("zip", "12354")?;
    address.assign("country", "Germany")?;
    address.assign("user", &user)?;
    user.assign("address", &address)?;
    t.dm.flush_only(&user)?;
    assert!(t.dm.contains(&address)?);
    assert!(!address.read("id")?.is_null());
    Ok(())
}

#[test]
fn testProxyIsIgnored() -> TestResult {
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
    let other_user = new(CMS_USER, &[])?;
    other_user.assign("name", "Dominik2")?;
    other_user.assign("username", "domnikl2")?;
    other_user.assign("status", "developer")?;
    t.dm.persist(&other_user)?;
    t.dm.flush_only(&user)?;
    assert!(t.dm.contains(&other_user)?);
    assert!(!other_user.read("id")?.is_null());
    Ok(())
}

#[test]
fn testUuidIsSet() -> TestResult {
    let t = set_up()?;
    let uuid_obj = new(UUID_TEST_OBJ, &[])?;
    uuid_obj.assign("id", "/functional/uuidObj")?;
    t.dm.persist(&uuid_obj)?;
    t.dm.flush()?;
    assert!(!uuid_obj.read("uuid1")?.is_null());
    Ok(())
}

#[test]
fn testUuidFieldOnlySetOnce() -> TestResult {
    let t = set_up()?;
    let uuid_obj = new(UUID_TEST_TWO_UUID_FIELDS_OBJ, &[])?;
    uuid_obj.assign("id", "/functional/uuidObj")?;
    expect_exception(
        MAPPING_EXCEPTION,
        Some(
            "You can only designate a single \"Uuid\" field in \"Doctrine\\Tests\\Models\\References\\UuidTestTwoUuidFieldsObj\"",
        ),
        || {
            t.dm.persist(&uuid_obj)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testRepeatedFlush() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "romanb")?;
    let user2 = new(CMS_TEAM_USER, &[])?;
    user2.assign("username", "jwage")?;
    user2.assign("parent", &user1)?;
    let user3 = new(CMS_TEAM_USER, &[])?;
    user3.assign("username", "beberlei")?;
    user3.assign("parent", &user2)?;
    let group = new(CMS_GROUP, &[])?;
    group.assign("id", "/functional/group")?;
    group.invoke("setName", &[Value::from("foo")])?;
    group.invoke("addUser", slice::from_ref(&user1))?;
    group.invoke("addUser", slice::from_ref(&user2))?;
    group.invoke("addUser", slice::from_ref(&user3))?;
    t.dm.persist(&group)?;
    assert_count(3, group.invoke("getUsers", &[])?)?;
    t.dm.flush()?;
    let user4 = new(CMS_TEAM_USER, &[])?;
    user4.assign("username", "ocranimus")?;
    user4.assign("parent", &user1)?;
    group.invoke("addUser", slice::from_ref(&user4))?;
    assert_count(4, group.invoke("getUsers", &[])?)?;
    t.dm.flush()?;
    t.dm.get_phpcr_session()
        .remove_item(&text(&user2.read("id")?))?;
    t.dm.get_phpcr_session().save()?;
    t.dm.flush()?;
    assert_instance_of(NODE_INTERFACE, user1.read("node")?);
    assert_count(4, group.invoke("getUsers", &[])?)?;
    t.dm.clear()?;
    let group = t.dm.find(None, "/functional/group")?;
    group.invoke("getUsers", &[])?.invoke("first", &[])?;
    assert_count(2, group.invoke("getUsers", &[])?)?;
    assert_instance_of(
        NODE_INTERFACE,
        group
            .invoke("getUsers", &[])?
            .invoke("first", &[])?
            .read("node")?,
    );
    Ok(())
}
