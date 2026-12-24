//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/EventObjectUpdateTest.php

use crate::support::prelude::*;

const TEST_EVENT_DOCUMENT_CHANGER2: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestEventDocumentChanger2";
const SOME_ENTITY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\SomeEntity";

struct Fixture {
    listener: Value,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let listener = new(TEST_EVENT_DOCUMENT_CHANGER2, &[])?;
    let dm = create_document_manager()?;
    // Upstream uses the node that the tests before it leave behind.
    reset_functional_node(&dm)?;
    Ok(Fixture { listener, dm })
}

#[test]
fn testComputingBetweenEvents() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager().add_event_listener(
        &[
            event::POST_LOAD,
            event::PRE_PERSIST,
            event::PRE_UPDATE,
            event::POST_PERSIST,
            event::POST_UPDATE,
        ],
        object_listener(&t.listener),
    );
    let entity = new(SOME_ENTITY, &[])?;
    entity.assign("id", "/functional/test")?;
    entity.assign("status", std_class())?;
    entity.read("status")?.assign("value", "active")?;
    entity.read("status")?.assign("foo", "bar")?;
    entity.assign("text", "test1")?;
    t.dm.persist(&entity)?;
    t.dm.flush()?;
    assert_instance_of("stdClass", entity.read("status")?);
    assert_object_has_property("value", &entity.read("status")?, true);
    assert_same("active", entity.read("status")?.read("value")?);
    assert_object_has_property("foo", &entity.read("status")?, false);
    entity.read("status")?.assign("value", "inactive")?;
    entity.read("status")?.assign("foo", "bar2")?;
    entity.assign("text", "test2")?;
    t.dm.flush()?;
    assert_instance_of("stdClass", entity.read("status")?);
    assert_object_has_property("value", &entity.read("status")?, true);
    assert_same("inactive", entity.read("status")?.read("value")?);
    assert_object_has_property("foo", &entity.read("status")?, false);
    assert_same("test2", entity.read("text")?);
    t.dm.clear()?;
    let entity = t.dm.find(None, &text(&entity.read("id")?))?;
    assert_instance_of("stdClass", entity.read("status")?);
    assert_object_has_property("value", &entity.read("status")?, true);
    assert_same("inactive", entity.read("status")?.read("value")?);
    assert_object_has_property("foo", &entity.read("status")?, false);
    assert_same("test2", entity.read("text")?);
    entity.read("status")?.assign("value", "active")?;
    t.dm.flush()?;
    assert_instance_of("stdClass", entity.read("status")?);
    assert_object_has_property("value", &entity.read("status")?, true);
    assert_same("active", entity.read("status")?.read("value")?);
    assert_same("test2", entity.read("text")?);
    Ok(())
}
