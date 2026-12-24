//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ChangesetCalculationTest.php

use crate::support::prelude::*;

const CHANGESET_LISTENER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ChangesetListener";
const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_USER_TRANSLATABLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUserTranslatable";

struct Fixture {
    listener: Value,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let listener = new(CHANGESET_LISTENER, &[])?;
    let dm = create_document_manager()?;
    dm.set_locale_chooser_strategy(locale_chooser(
        &map([("en", list(["fr"])), ("fr", list(["en"]))]),
        "en",
    ));
    reset_functional_node(&dm)?;
    Ok(Fixture { listener, dm })
}

#[test]
fn testComputeChangeset() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager()
        .add_event_listener(&[event::POST_UPDATE], object_listener(&t.listener));
    // Create initial user
    let user1 = new(CMS_USER, &[])?;
    user1.assign("name", "david")?;
    user1.assign("username", "dbu")?;
    user1.assign("status", "active")?;
    t.dm.persist(&user1)?;
    // Create additional user
    let user2 = new(CMS_USER, &[])?;
    user2.assign("name", "lukas")?;
    user2.assign("username", "lsmith")?;
    user2.assign("status", "active")?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    assert_equals(0, t.listener.read("count")?);
    t.dm.clear()?;
    let user1 = t.dm.find(None, &text(&user1.read("id")?))?;
    t.dm.find(None, &text(&user2.read("id")?))?;
    user1.assign("status", "changed")?;
    t.dm.flush()?;
    assert_equals(1, t.listener.read("count")?);
    Ok(())
}

#[test]
fn testComputeChangesetTranslatable() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager()
        .add_event_listener(&[event::POST_UPDATE], object_listener(&t.listener));
    // Create initial user
    let user1 = new(CMS_USER_TRANSLATABLE, &[])?;
    user1.assign("name", "david")?;
    user1.assign("username", "dbu")?;
    user1.assign("status", "active")?;
    t.dm.persist(&user1)?;
    // Create additional user
    let user2 = new(CMS_USER_TRANSLATABLE, &[])?;
    user2.assign("name", "lukas")?;
    user2.assign("username", "lsmith")?;
    user2.assign("status", "active")?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    assert_equals(0, t.listener.read("count")?);
    t.dm.clear()?;
    let user1 = t.dm.find(None, &text(&user1.read("id")?))?;
    t.dm.find(None, &text(&user2.read("id")?))?;
    user1.assign("status", "changed")?;
    t.dm.flush()?;
    assert_equals(1, t.listener.read("count")?);
    Ok(())
}

#[test]
fn testComputeChangesetTranslatableFind() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager()
        .add_event_listener(&[event::POST_UPDATE], object_listener(&t.listener));
    // Create initial user
    let user1 = new(CMS_USER_TRANSLATABLE, &[])?;
    user1.assign("name", "david")?;
    user1.assign("username", "dbu")?;
    user1.assign("status", "activ")?;
    t.dm.persist(&user1)?;
    t.dm.bind_translation(&user1, "en")?;
    user1.assign("status", "actif")?;
    t.dm.bind_translation(&user1, "fr")?;
    t.dm.flush()?;
    assert_equals(0, t.listener.read("count")?);
    t.dm.clear()?;
    let user1 =
        t.dm.find_translation(None, &text(&user1.read("id")?), "en", true)?;
    t.dm.find_translation(None, &text(&user1.read("id")?), "fr", true)?;
    t.dm.flush()?;
    assert_equals(0, t.listener.read("count")?);
    let user1 =
        t.dm.find_translation(None, &text(&user1.read("id")?), "en", true)?;
    user1.assign("status", "active")?;
    t.dm.find_translation(None, &text(&user1.read("id")?), "fr", true)?;
    t.dm.flush()?;
    assert_equals(1, t.listener.read("count")?);
    t.dm.clear()?;
    let user1 =
        t.dm.find_translation(None, &text(&user1.read("id")?), "en", true)?;
    assert_equals("active", user1.read("status")?);
    Ok(())
}
