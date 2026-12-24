//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/MixinTest.php

use crate::support::prelude::*;

const MIXIN_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\MixinMappingObject";
const TEST_OBJECT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestObject";
const CONSTRAINT_VIOLATION_EXCEPTION: &str = "PHPCR\\NodeType\\ConstraintViolationException";

struct Fixture {
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    Ok(Fixture { dm, node })
}

#[test]
fn testMixin() -> TestResult {
    let t = set_up()?;
    let mixin = new(MIXIN_MAPPING_OBJECT, &[])?;
    mixin.assign("id", "/functional/mixin")?;
    t.dm.persist(&mixin)?;
    t.dm.flush()?;
    assert!(node(&mixin.read("node")?).has_property("jcr:lastModified")?);
    assert!(node(&mixin.read("node")?).has_property("jcr:lastModifiedBy")?);
    let last_modified = node(&mixin.read("node")?).get_property_value("jcr:lastModified", None)?;
    assert!(!last_modified.is_null());
    assert!(mixin.read("lastModified")?.is_null());
    assert!(
        !node(&mixin.read("node")?)
            .get_property_value("jcr:lastModifiedBy", None)?
            .is_null()
    );
    mixin.assign("lastModified", in_one_second())?;
    t.dm.flush()?;
    t.dm.clear()?;
    let mixin = t.dm.find(None, "/functional/mixin")?;
    assert_not_equals(&last_modified, mixin.read("lastModified")?);
    let last_modified = node(&mixin.read("node")?).get_property_value("jcr:lastModified", None)?;
    assert!(!last_modified.is_null());
    assert!(!mixin.read("lastModified")?.is_null());
    assert_equals(&last_modified, mixin.read("lastModified")?);
    Ok(())
}

#[test]
fn testProtectedPropertyIsCreatedAndNotChanged() -> TestResult {
    let t = set_up()?;
    let test = new(TEST_OBJECT, &[])?;
    test.assign("id", "/functional/protected")?;
    test.assign("changeMe", "test")?;
    t.dm.persist(&test)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let created = t
        .node
        .get_node("protected")?
        .get_property("jcr:created")?
        .get_date()?
        .map(|date| timestamp(&date));
    let test = t.dm.find(None, "/functional/protected")?;
    test.assign("changeMe", "changed")?;
    t.dm.flush()?;
    assert_eq!(
        created,
        t.node
            .get_node("protected")?
            .get_property("jcr:created")?
            .get_date()?
            .map(|date| timestamp(&date))
    );
    assert_equals(
        "changed",
        one_or_many(
            t.node
                .get_node("protected")?
                .get_property("change_me")?
                .get_string()?,
        ),
    );
    Ok(())
}

#[test]
fn testChangingProtectedPropertyThrowsException() -> TestResult {
    let t = set_up()?;
    let test = new(TEST_OBJECT, &[])?;
    test.assign("id", "/functional/protected")?;
    test.assign("changeMe", "test")?;
    t.dm.persist(&test)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test = t.dm.find(None, "/functional/protected")?;
    test.assign("changeMe", "changed")?;
    test.assign("created", date_time("now")?)?;
    expect_exception(CONSTRAINT_VIOLATION_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testChangingProtectedPropertyToNullThrowsException() -> TestResult {
    let t = set_up()?;
    let test = new(TEST_OBJECT, &[])?;
    test.assign("id", "/functional/protected")?;
    test.assign("changeMe", "test")?;
    t.dm.persist(&test)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test = t.dm.find(None, "/functional/protected")?;
    test.assign("changeMe", "changed")?;
    test.assign("created", Value::Null)?;
    expect_exception(CONSTRAINT_VIOLATION_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}
