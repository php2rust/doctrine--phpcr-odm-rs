//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/BasicCrudTest.php

use crate::support::prelude::*;

const USER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";
const USER_WITH_UUID: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\UserWithUuid";
const RUNTIME_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException";
const USER3: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User3";
const USER2: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User2";
const USER5: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User5";
const USER6: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User6";
const VERSION_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\VersionTestObj";
const DEPTH_MAPPING_OBJECT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\DepthMappingObject";
const ID_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Id\\IdException";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = USER;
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
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testInsert() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(t.r#type, "/functional/test")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    assert_equals(user.read("numbers")?, user_new.read("numbers")?);
    Ok(())
}

#[test]
fn testInsertTwice() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = new(USER, &[])?;
    user.assign("username", "toast")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.persist(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFindByClass() -> TestResult {
    let t = set_up()?;
    let user = t.node.add_node("userWithAlias", None)?;
    user.set_property("username", &Value::from("dbu"), None)?;
    user.set_property("numbers", &list([3, 1, 2]), None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(t.r#type),
        Some(PropertyType::STRING),
    )?;
    t.dm.get_phpcr_session().save()?;
    let user_with_alias = t.dm.find(None, "/functional/userWithAlias")?;
    assert_equals("dbu", user_with_alias.read("username")?);
    Ok(())
}

#[test]
fn testFindById() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(None, "/functional/bogus")?;
    assert!(user.is_null());
    let new_user = new(USER, &[])?;
    new_user.assign("username", "test")?;
    new_user.assign("id", "/functional/test")?;
    t.dm.persist(&new_user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let found_user = t.dm.find(None, "/functional/test")?;
    assert!(!found_user.is_null());
    assert_equals(new_user.read("username")?, found_user.read("username")?);
    Ok(())
}

#[test]
fn testFindByUuid() -> TestResult {
    let t = set_up()?;
    let generator = t.dm.get_configuration().get_uuid_generator();
    let user = t.dm.find(None, &generator())?;
    assert!(user.is_null());
    let new_user = new(USER_WITH_UUID, &[])?;
    new_user.assign("username", "test")?;
    new_user.assign("id", "/functional/test")?;
    t.dm.persist(&new_user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let found_user = t.dm.find(None, &text(&new_user.read("uuid")?))?;
    assert!(!found_user.is_null());
    assert_equals("test", found_user.read("username")?);
    assert_equals("/functional/test", found_user.read("id")?);
    Ok(())
}

#[test]
fn testFindNonFlushed() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    let user_new = t.dm.find(t.r#type, "/functional/test")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    Ok(())
}

#[test]
fn testGetUuuidAfterPersist() -> TestResult {
    let t = set_up()?;
    let new_user = new(USER_WITH_UUID, &[])?;
    new_user.assign("username", "test")?;
    new_user.assign("id", "/functional/test")?;
    t.dm.persist(&new_user)?;
    let uuid_post_persist = new_user.read("uuid")?;
    assert!(!uuid_post_persist.is_null());
    t.dm.flush()?;
    t.dm.clear()?;
    let flushed_user = t.dm.find(None, "/functional/test")?;
    assert_equals(&uuid_post_persist, flushed_user.read("uuid")?);
    Ok(())
}

#[test]
fn testExistingUuuid() -> TestResult {
    let t = set_up()?;
    let test_uuid = UUIDHelper::generate_uuid();
    let new_user = new(USER_WITH_UUID, &[])?;
    new_user.assign("username", "test")?;
    new_user.assign("id", "/functional/test")?;
    new_user.assign("uuid", &test_uuid)?;
    t.dm.persist(&new_user)?;
    let uuid_post_persist = new_user.read("uuid")?;
    assert!(!uuid_post_persist.is_null());
    assert_equals(&test_uuid, &uuid_post_persist);
    t.dm.flush()?;
    t.dm.clear()?;
    let flushed_user = t.dm.find(None, "/functional/test")?;
    assert_equals(&test_uuid, flushed_user.read("uuid")?);
    Ok(())
}

#[test]
fn testBadUuidSetting() -> TestResult {
    let t = set_up()?;
    let new_user = new(USER_WITH_UUID, &[])?;
    new_user.assign("username", "test")?;
    new_user.assign("id", "/functional/test")?;
    new_user.assign("uuid", "bad-uuid")?;
    expect_exception(RUNTIME_EXCEPTION, None, || {
        t.dm.persist(&new_user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testInsertWithCustomIdStrategy() -> TestResult {
    let t = set_up()?;
    let user = new(USER3, &[])?;
    user.assign("username", "test3")?;
    t.dm.persist(&user)?;
    assert_equals("/functional/test3", user.read("id")?);
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(USER3, "/functional/test3")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    Ok(())
}

#[test]
fn testMultivaluePropertyWithOnlyOneValueUpdatedToMultiValue() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("numbers", list([1]))?;
    user.assign("id", "/functional/test")?;
    user.assign("username", "testuser")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(t.r#type, "/functional/test")?;
    assert_equals(user.read("numbers")?, user_new.read("numbers")?);
    user_new.assign("numbers", list([1, 2]))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new2 = t.dm.find(t.r#type, "/functional/test")?;
    assert_equals(user_new.read("numbers")?, user_new2.read("numbers")?);
    Ok(())
}

#[test]
fn testRemove() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(user.is_null());
    Ok(())
}

#[test]
fn testRemoveWithClear() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(user.is_null());
    Ok(())
}

#[test]
fn testRemoveWithPersist() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testRemoveNoFlush() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    Ok(())
}

#[test]
fn testRemoveAndInsertAfterFlush() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    t.dm.flush()?;
    let user = new(USER2, &[])?;
    user.assign("username", "test")?;
    user.assign("id", "/functional/user")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(USER2, "/functional/user")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    Ok(())
}

#[test]
fn testRemoveAndReinsert() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    user.assign("username", "test")?;
    user.assign("id", "/functional/user")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    Ok(())
}

#[test]
fn testRemoveAndInsertBeforeFlush() -> TestResult {
    let t = set_up()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!user.is_null());
    t.dm.remove(&user)?;
    let user = new(USER2, &[])?;
    user.assign("username", "test")?;
    user.assign("id", "/functional/user")?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.persist(&user)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testUpdate1() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/user2")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(t.r#type, "/functional/user2")?;
    user_new.assign("username", "test2")?;
    user_new.assign("numbers", list([4, 5, 6]))?;
    user_new.assign("id", "/functional/user2")?;
    t.dm.persist(&user_new)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new2 = t.dm.find(t.r#type, "/functional/user2")?;
    assert_not_same(&user, &user_new);
    assert_not_same(&user_new, &user_new2);
    assert_equals(user_new.read("username")?, user_new2.read("username")?);
    assert_equals(user_new.read("numbers")?, user_new2.read("numbers")?);
    let user = t.dm.find(t.r#type, "/functional/user")?;
    user.assign("numbers", Value::Null)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert_equals(user.read("numbers")?, Value::Array(PhpArray::new()));
    user.assign("numbers", Value::Array(PhpArray::new()))?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    assert_equals(user.read("numbers")?, Value::Array(PhpArray::new()));
    Ok(())
}

#[test]
fn testUpdate2() -> TestResult {
    let t = set_up()?;
    let user = t.dm.find(t.r#type, "/functional/user")?;
    user.assign("username", "new-name")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let new_user = t.dm.find(t.r#type, "/functional/user")?;
    assert_equals("new-name", new_user.read("username")?);
    Ok(())
}

#[test]
fn testInsertUpdateMultiple() -> TestResult {
    let t = set_up()?;
    let user1 = t.dm.find(t.r#type, "/functional/user")?;
    user1.assign("username", "new-name")?;
    let user2 = new(USER, &[])?;
    user2.assign("username", "test2")?;
    user2.assign("id", "/functional/user2222")?;
    let user3 = new(USER, &[])?;
    user3.assign("username", "test3")?;
    user3.assign("id", "/functional/user3333")?;
    t.dm.persist(&user2)?;
    t.dm.persist(&user3)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let p_user1 = t.dm.find(t.r#type, "/functional/user")?;
    assert_instance_of(USER, &p_user1);
    let p_user2 = t.dm.find(t.r#type, "/functional/user2222")?;
    assert_instance_of(USER, &p_user2);
    let p_user3 = t.dm.find(t.r#type, "/functional/user3333")?;
    assert_instance_of(USER, &p_user3);
    assert_equals("/functional/user", p_user1.read("id")?);
    assert_equals("new-name", p_user1.read("username")?);
    assert_equals("/functional/user2222", p_user2.read("id")?);
    assert_equals("test2", p_user2.read("username")?);
    assert_equals("/functional/user3333", p_user3.read("id")?);
    assert_equals("test3", p_user3.read("username")?);
    Ok(())
}

#[test]
fn testNullRemovesTheProperty() -> TestResult {
    let t = set_up()?;
    let user1 = t.dm.find(t.r#type, "/functional/user")?;
    user1.assign("note", Value::Null)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user2 = t.dm.find(t.r#type, "/functional/user")?;
    assert!(!node(&user2.read("node")?).has_property("note")?);
    assert!(user2.read("note")?.is_null());
    Ok(())
}

#[test]
fn testNoIdProperty() -> TestResult {
    let t = set_up()?;
    let functional = t.dm.find(None, "/functional")?;
    let user = new(USER5, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("nodename", "test")?;
    user.assign("parent", &functional)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(USER5, "/functional/test")?;
    user_new.assign("username", "test2")?;
    t.dm.flush()?;
    let user_new = t.dm.find(USER5, "/functional/test")?;
    assert!(!user_new.is_null());
    assert_equals("test2", user_new.read("username")?);
    assert_equals(user.read("numbers")?, user_new.read("numbers")?);
    Ok(())
}

#[test]
fn testAutoId() -> TestResult {
    let t = set_up()?;
    let functional = t.dm.find(None, "/functional")?;
    let user = new(USER6, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("parent", &functional)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(
        USER6,
        &format!("/functional/{}", text(&user.read("nodename")?)),
    )?;
    assert_equals(user_new.read("nodename")?, user.read("nodename")?);
    Ok(())
}

#[test]
fn testAssocProperty() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    let assoc_array = map([
        ("foo", Value::from("bar")),
        ("ding", Value::from("dong")),
        ("dong", Value::Null),
        ("dang", Value::Null),
    ]);
    user.assign("parameters", &assoc_array)?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/functional/test")?;
    assert!(!user.is_null());
    assert_equals(user.read("parameters")?, &assoc_array);
    let mut assoc_array = map([
        ("foo", Value::from("bar")),
        ("hello", Value::from("world")),
        ("check", Value::from("out")),
    ]);
    user.assign("parameters", &assoc_array)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/functional/test")?;
    assert!(!user.is_null());
    assert_equals(user.read("parameters")?, &assoc_array);
    user.unset("parameters", "foo")?;
    unset_key(&mut assoc_array, "foo");
    user.put("parameters", "boo", "yah")?;
    set_key(&mut assoc_array, "boo", "yah");
    user.put("parameters", "hello", "welt")?;
    set_key(&mut assoc_array, "hello", "welt");
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/functional/test")?;
    assert!(!user.is_null());
    assert_equals(user.read("parameters")?, &assoc_array);
    Ok(())
}

#[test]
fn testAssocNumberProperty() -> TestResult {
    let t = set_up()?;
    let user = new(USER, &[])?;
    user.assign("username", "test")?;
    let assoc_array = map([("foo", Value::from(1)), ("ding", Value::from(2))]);
    user.assign("assocNumbers", &assoc_array)?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user = t.dm.find(None, "/functional/test")?;
    assert!(!user.is_null());
    assert_equals(user.read("assocNumbers")?, &assoc_array);
    Ok(())
}

#[test]
fn testVersionedDocument() -> TestResult {
    let t = set_up()?;
    let user = new(VERSION_TEST_OBJ, &[])?;
    user.assign("username", "test")?;
    user.assign("numbers", list([1, 2, 3]))?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user_new = t.dm.find(None, "/functional/test")?;
    assert!(!user_new.is_null());
    assert_equals(user.read("username")?, user_new.read("username")?);
    assert_equals(user.read("numbers")?, user_new.read("numbers")?);
    Ok(())
}

#[test]
fn testDepth() -> TestResult {
    let t = set_up()?;
    let object = new(DEPTH_MAPPING_OBJECT, &[])?;
    object.assign("id", "/functional/test")?;
    t.dm.persist(&object)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let object = t.dm.find(None, "/functional/test")?;
    assert_equals(2, object.read("depth")?);
    NodeHelper::create_path(&*t.dm.get_phpcr_session(), "/functional/newtest/foobar")?;
    t.dm.move_to(&object, "/functional/newtest/foobar/test")?;
    t.dm.flush()?;
    assert_equals(4, object.read("depth")?);
    Ok(())
}

/// Create a node with a bad name and explicitly persist it without
/// adding it to any parent's children collection.
#[test]
fn testIllegalNodename() -> TestResult {
    let t = set_up()?;
    let functional = t.dm.find(None, "/functional")?;
    let user = new(USER5, &[])?;
    user.assign("username", "test")?;
    user.assign("nodename", "bad/name")?;
    user.assign("parent", &functional)?;
    expect_exception(
        ID_EXCEPTION,
        Some(
            "Nodename property \"nodename\" of document \"Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User5\" contains the illegal PHPCR value \"bad/name\"",
        ),
        || {
            t.dm.persist(&user)?;
            Ok(())
        },
    )?;
    Ok(())
}

/// Retrieve an existing node and try to move it by assigning it
/// an illegal name.
#[test]
fn testIllegalNodenameMove() -> TestResult {
    let t = set_up()?;
    let functional = t.dm.find(None, "/functional")?;
    let user = new(USER5, &[])?;
    user.assign("username", "test")?;
    user.assign("parent", &functional)?;
    user.assign("nodename", "goodname")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    user.assign("nodename", "bad/name")?;
    expect_exception(ID_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testChangeset() -> TestResult {
    let t = set_up()?;
    let user = t.node.get_node("user")?;
    // the property is not nullable, but this should only be checked on saving, not on loading
    user.get_property("username")?.remove()?;
    t.dm.get_phpcr_session().save()?;
    let user_doc = t.dm.find(None, &user.get_path()?)?;
    assert_instance_of(t.r#type, &user_doc);
    assert!(user_doc.read("username")?.is_null());
    // nothing should happen, we did not alter any value
    t.dm.flush()?;
    Ok(())
}
