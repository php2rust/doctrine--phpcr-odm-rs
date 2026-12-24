//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/EventComputingTest.php

use crate::support::prelude::*;

const TEST_EVENT_DOCUMENT_CHANGER: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestEventDocumentChanger";
const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_USER_TRANSLATABLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUserTranslatable";

struct Fixture {
    locale_prefs: Value,
    listener: Value,
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let locale_prefs = map([
        ("en", list(["de", "fr"])),
        ("fr", list(["de", "en"])),
        ("de", list(["en"])),
        ("it", list(["fr", "de", "en"])),
    ]);
    let listener = new(TEST_EVENT_DOCUMENT_CHANGER, &[])?;
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture {
        locale_prefs,
        listener,
        dm,
    })
}

#[test]
fn testComputingBetweenEvents() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager().add_event_listener(
        &[
            event::PRE_PERSIST,
            event::POST_PERSIST,
            event::PRE_UPDATE,
            event::POST_UPDATE,
            event::PRE_MOVE,
            event::POST_MOVE,
        ],
        object_listener(&t.listener),
    );
    // Create initial user
    let user = new(CMS_USER, &[])?;
    user.assign("name", "mdekrijger")?;
    user.assign("username", "mdekrijger")?;
    user.assign("status", "active")?;
    // In prepersist the name will be changed
    // In postpersist the username will be changed
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    // Post persist data is not saved to document, so check before reloading document
    assert_same("postpersist", user.read("username")?);
    // Be sure that document is really saved by refetching it from ODM
    let user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_equals("prepersist", user.read("name")?);
    assert_equals("active", user.read("status")?);
    // Change document
    // In preupdate the name will be changed
    // In postupdate the username will be changed
    user.assign("status", "changed")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    // Post persist data is not saved to document, so check before reloading document
    assert_equals("postupdate", user.read("username")?);
    // Be sure that document is really saved by refetching it from ODM
    let user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_equals("preupdate", user.read("name")?);
    assert_equals("changed", user.read("status")?);
    // Move from /functional/preudpate to /functional/moved
    let target_path = "/functional/moved";
    t.dm.move_to(&user, target_path)?;
    t.dm.flush()?;
    // we overwrote the name and username fields during the move event, so the object changed
    assert_equals("premove", user.read("name")?);
    assert_equals("premove-postmove", user.read("username")?);
    t.dm.clear()?;
    let user = t.dm.find(CMS_USER, target_path)?;
    // the document was moved but the only changes applied in preUpdate are persisted,
    // pre/postMove changes are not persisted in that flush
    assert_equals("preupdate", user.read("name")?);
    assert_same(true, t.listener.read("preMove")?);
    // Clean up
    t.dm.remove(&user)?;
    t.dm.flush()?;
    Ok(())
}

#[test]
fn testComputingBetweenEventsWithTranslation() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager().add_event_listener(
        &[
            event::PRE_CREATE_TRANSLATION,
            event::PRE_UPDATE_TRANSLATION,
            event::POST_LOAD_TRANSLATION,
            event::PRE_REMOVE_TRANSLATION,
            event::POST_REMOVE_TRANSLATION,
        ],
        object_listener(&t.listener),
    );
    t.dm.set_locale_chooser_strategy(locale_chooser(&t.locale_prefs, "en"));
    // Create initial user
    let user = new(CMS_USER_TRANSLATABLE, &[])?;
    user.assign("name", "mdekrijger")?;
    user.assign("username", "mdekrijger")?;
    user.assign("status", "active")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user =
        t.dm.find_translation(CMS_USER_TRANSLATABLE, &text(&user.read("id")?), "en", true)?;
    // username should be changed after loading the translation
    assert_equals("loadTranslation", user.read("username")?);
    // name had been changed pre binding translation
    assert_equals("preCreateTranslation", user.read("name")?);
    t.dm.bind_translation(&user, "en")?;
    // name has been changed when translation was updated
    assert_equals("preUpdateTranslation", user.read("name")?);
    user.assign("name", "neuer Name")?;
    t.dm.bind_translation(&user, "de")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let user =
        t.dm.find_translation(CMS_USER_TRANSLATABLE, &text(&user.read("id")?), "en", true)?;
    t.dm.remove_translation(&user, "en")?;
    assert_equals("preRemoveTranslation", user.read("name")?);
    t.dm.flush()?;
    t.dm.clear()?;
    assert_equals("postRemoveTranslation", user.read("username")?);
    Ok(())
}
