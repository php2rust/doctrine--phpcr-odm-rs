//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/EventManagerTest.php

use crate::support::prelude::*;

const TEST_PERSISTENCE_LISTENER: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestPersistenceListener";
const CMS_PAGE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsPage";
const CMS_ITEM: &str = "Doctrine\\Tests\\Models\\CMS\\CmsItem";
const CMS_PAGE_TRANSLATABLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsPageTranslatable";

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
    let listener = new(TEST_PERSISTENCE_LISTENER, &[])?;
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture {
        locale_prefs,
        listener,
        dm,
    })
}

#[test]
fn testTriggerEvents() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager().add_event_listener(
        &[
            event::PRE_PERSIST,
            event::POST_PERSIST,
            event::PRE_UPDATE,
            event::POST_UPDATE,
            event::PRE_REMOVE,
            event::POST_REMOVE,
            event::ON_FLUSH,
            event::POST_FLUSH,
            event::PRE_FLUSH,
            event::PRE_MOVE,
            event::POST_MOVE,
            event::END_FLUSH,
        ],
        object_listener(&t.listener),
    );
    let page = new(CMS_PAGE, &[])?;
    page.assign("title", "my-page")?;
    page.assign("content", "long story")?;
    t.dm.persist(&page)?;
    assert_same(true, t.listener.read("pagePrePersist")?);
    assert_same(false, t.listener.read("itemPrePersist")?);
    assert_same(false, t.listener.read("postFlush")?);
    assert_same(false, t.listener.read("endFlush")?);
    assert_same(false, t.listener.read("preFlush")?);
    t.dm.flush()?;
    assert_same(true, t.listener.read("onFlush")?);
    assert_same(true, t.listener.read("postFlush")?);
    assert_same(true, t.listener.read("endFlush")?);
    assert_same(true, t.listener.read("preFlush")?);
    assert_same(false, t.listener.read("preUpdate")?);
    assert_same(false, t.listener.read("postUpdate")?);
    assert_same(true, t.listener.read("pagePostPersist")?);
    assert_same(false, t.listener.read("itemPostPersist")?);
    assert_same(false, t.listener.read("pagePreRemove")?);
    assert_same(false, t.listener.read("pagePostRemove")?);
    assert_same(false, t.listener.read("itemPreRemove")?);
    assert_same(false, t.listener.read("pagePreMove")?);
    assert_same(false, t.listener.read("pagePostMove")?);
    assert_same(false, t.listener.read("itemPreMove")?);
    assert_same(false, t.listener.read("itemPostMove")?);
    t.dm.move_to(
        &page,
        &format!("/functional/moved-{}", text(&page.read("title")?)),
    )?;
    assert_same(false, t.listener.read("pagePreMove")?);
    assert_same(false, t.listener.read("pagePostMove")?);
    t.dm.flush()?;
    assert_same(true, t.listener.read("pagePreMove")?);
    assert_same(true, t.listener.read("pagePostMove")?);
    assert_same(false, t.listener.read("itemPreMove")?);
    assert_same(false, t.listener.read("itemPostMove")?);
    t.dm.flush()?;
    let item = new(CMS_ITEM, &[])?;
    item.assign("name", "my-item")?;
    item.assign("documentTarget", &page)?;
    page.assign("content", "short story")?;
    t.dm.persist(&item)?;
    page.invoke("addItem", slice::from_ref(&item))?;
    t.dm.flush()?;
    assert_same(true, t.listener.read("preUpdate")?);
    assert_same(true, t.listener.read("itemPrePersist")?);
    assert_same(true, t.listener.read("postUpdate")?);
    assert_same(true, t.listener.read("itemPostPersist")?);
    assert_equals("long story is now short story", page.read("content")?);
    let page_id = t.dm.get_unit_of_work().get_document_id(&object(&page))?;
    let item_id = t.dm.get_unit_of_work().get_document_id(&object(&item))?;
    t.dm.clear()?;
    let page = t.dm.find(None, &page_id)?;
    let item = t.dm.find(None, &item_id)?;
    assert_equals("long story is now short story", page.read("content")?);
    t.dm.remove(&item)?;
    t.dm.remove(&page)?;
    assert_same(true, t.listener.read("pagePreRemove")?);
    assert_same(true, t.listener.read("itemPreRemove")?);
    assert_same(false, t.listener.read("pagePostRemove")?);
    assert_same(false, t.listener.read("itemPostRemove")?);
    assert!(!t.dm.contains(&page)?);
    assert!(!t.dm.contains(&item)?);
    t.dm.flush()?;
    assert!(!t.dm.contains(&page)?);
    assert!(!t.dm.contains(&item)?);
    assert_same(true, t.listener.read("pagePostRemove")?);
    assert_same(true, t.listener.read("itemPostRemove")?);
    Ok(())
}

#[test]
fn testTriggerTranslationEvents() -> TestResult {
    let t = set_up()?;
    t.dm.get_event_manager().add_event_listener(
        &[
            event::PRE_CREATE_TRANSLATION,
            event::POST_LOAD_TRANSLATION,
            event::PRE_REMOVE_TRANSLATION,
            event::POST_REMOVE_TRANSLATION,
        ],
        object_listener(&t.listener),
    );
    t.dm.set_locale_chooser_strategy(locale_chooser(&t.locale_prefs, "en"));
    let page = new(CMS_PAGE_TRANSLATABLE, &[])?;
    page.assign("title", "my-page")?;
    page.assign("content", "long story")?;
    t.dm.persist(&page)?;
    assert_same(false, t.listener.read("preCreateTranslation")?);
    assert_same(false, t.listener.read("postLoadTranslation")?);
    assert_same(false, t.listener.read("postRemoveTranslation")?);
    assert_same(false, t.listener.read("postRemoveTranslation")?);
    t.dm.bind_translation(&page, "en")?;
    assert_same(true, t.listener.read("preCreateTranslation")?);
    assert_same(false, t.listener.read("postLoadTranslation")?);
    assert_same(false, t.listener.read("postRemoveTranslation")?);
    t.dm.flush()?;
    t.dm.clear()?;
    let page =
        t.dm.find_translation(CMS_PAGE_TRANSLATABLE, &text(&page.read("id")?), "en", true)?;
    assert_same(true, t.listener.read("postLoadTranslation")?);
    page.assign("title", "neuer Titel")?;
    t.dm.bind_translation(&page, "de")?;
    t.dm.flush()?;
    t.dm.remove_translation(&page, "en")?;
    assert_same(false, t.listener.read("postRemoveTranslation")?);
    assert_same(true, t.listener.read("preRemoveTranslation")?);
    t.dm.flush()?;
    assert_same(true, t.listener.read("postRemoveTranslation")?);
    Ok(())
}
