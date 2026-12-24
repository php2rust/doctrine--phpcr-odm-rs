//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/EventManagerResetTest.php

use crate::support::prelude::*;

const TEST_RESET_LISTENER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestResetListener";
const CMS_PAGE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsPage";
const CMS_PAGE_CONTENT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\CmsPageContent";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    dm.get_event_manager().add_event_listener(
        &["prePersist", "postPersist", "preUpdate", "postUpdate"],
        object_listener(&new(TEST_RESET_LISTENER, &[])?),
    );
    Ok(Fixture { dm })
}

#[test]
fn testResetEvents() -> TestResult {
    let t = set_up()?;
    let page = new(CMS_PAGE, &[])?;
    page.assign("title", "my-page")?;
    let page_content = new(CMS_PAGE_CONTENT, &[])?;
    page_content.assign("id", 1)?;
    page_content.assign("content", "long story")?;
    page_content.assign("formatter", "plaintext")?;
    page.assign("content", &page_content)?;
    t.dm.persist(&page)?;
    assert_equals(
        serialized(&map([("id", page_content.read("id")?)])),
        page.read("content")?,
    );
    t.dm.flush()?;
    assert_instance_of(CMS_PAGE_CONTENT, page.read("content")?);
    // This is required as the originalData in the UnitOfWork doesn’t set the node of the Document
    t.dm.clear()?;
    let page_loaded =
        t.dm.get_repository(CMS_PAGE)?
            .find(&text(&page.read("id")?))?;
    page_loaded.assign("title", "my-page-changed")?;
    assert_equals("my-page-changed", page_loaded.read("title")?);
    t.dm.flush()?;
    assert_equals("my-page", page_loaded.read("title")?);
    page_loaded.assign("content", &page_content)?;
    t.dm.persist(&page_loaded)?;
    t.dm.flush()?;
    assert_instance_of(CMS_PAGE_CONTENT, page.read("content")?);
    Ok(())
}
