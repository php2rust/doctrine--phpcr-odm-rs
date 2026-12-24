//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Translation/DocumentManagerTest.php

use php2rs_doctrine_phpcr_odm::mapping::class_metadata::CASCADE_TRANSLATION;

use crate::support::prelude::*;

const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";
const COMMENT: &str = "Doctrine\\Tests\\Models\\Translation\\Comment";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
const MISSING_TRANSLATION_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Translation\\MissingTranslationException";
const INVALID_MAPPING: &str = "Doctrine\\Tests\\Models\\Translation\\InvalidMapping";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";
const CMS_ARTICLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticle";
const DERIVED_ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\DerivedArticle";
const RUNTIME_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException";

struct Fixture {
    test_node_name: &'static str,
    class: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
    session: Arc<dyn SessionInterface>,
    metadata: Arc<ClassMetadata>,
    doc: Value,
}

fn set_up() -> TestResult<Fixture> {
    let test_node_name = "__my_test_node__";
    let class = ARTICLE;
    let locale_prefs = map([
        ("en", list(["de", "fr"])),
        ("fr", list(["de", "en"])),
        ("de", list(["en"])),
        ("it", list(["fr", "de", "en"])),
    ]);
    let dm = create_document_manager()?;
    dm.set_locale_chooser_strategy(locale_chooser(&locale_prefs, "en"));
    let node = reset_functional_node(&dm)?;
    dm.clear()?;
    let session = dm.get_phpcr_session();
    let metadata = dm.get_class_metadata(class)?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("id", format!("/functional/{test_node_name}"))?;
    doc.assign("author", "John Doe")?;
    doc.assign("topic", "Some interesting subject")?;
    doc.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    doc.invoke("setSettings", &[Value::Array(PhpArray::new())])?;
    doc.assign("assoc", map([("key", Value::from("value"))]))?;
    Ok(Fixture {
        test_node_name,
        class,
        dm,
        node,
        session,
        metadata,
        doc,
    })
}

#[test]
fn testPersistNew() -> TestResult {
    let t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    // Assert the node exists
    let node = get_test_node(&t)?;
    assert!(!node.has_property("topic")?);
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert_equals(
        "Some interesting subject",
        node.get_property_value(&property_name_for_locale("en", "topic"), None)?,
    );
    assert!(node.has_property("author")?);
    assert_equals("John Doe", node.get_property_value("author", None)?);
    assert_equals("en", t.doc.read("locale")?);
    Ok(())
}

#[test]
fn testBindTranslation() -> TestResult {
    let t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.flush()?;
    t.doc.assign("topic", "Un sujet intéressant")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    assert_document_stored(&t)?;
    Ok(())
}

#[test]
fn testRemoveTranslation() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.flush()?;
    assert_equals(list(["en"]), t.dm.get_locales_for(&t.doc, false)?);
    t.doc.assign("topic", "Un sujet intéressant")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    t.dm.clear()?;
    t.doc =
        t.dm.find_translation(None, &text(&t.doc.read("id")?), "fr", true)?;
    assert_equals(list(["en", "fr"]), t.dm.get_locales_for(&t.doc, false)?);
    t.dm.remove_translation(&t.doc, "en")?;
    assert_equals(list(["fr"]), t.dm.get_locales_for(&t.doc, false)?);
    t.dm.clear()?;
    t.doc =
        t.dm.find_translation(None, &text(&t.doc.read("id")?), "fr", true)?;
    assert_equals(list(["en", "fr"]), t.dm.get_locales_for(&t.doc, false)?);
    t.dm.remove_translation(&t.doc, "en")?;
    t.dm.flush()?;
    assert_equals(list(["fr"]), t.dm.get_locales_for(&t.doc, false)?);
    t.dm.clear()?;
    t.doc = t.dm.find(None, &text(&t.doc.read("id")?))?;
    assert_equals(list(["fr"]), t.dm.get_locales_for(&t.doc, false)?);
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.remove_translation(&t.doc, "fr")?;
        Ok(())
    })?;
    Ok(())
}

/// find translation in non-default language and then save it back has to keep language.
#[test]
fn testFindTranslationAndUpdate() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.flush()?;
    t.doc.assign("topic", "Un intéressant")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let node = get_test_node(&t)?;
    assert_equals(
        "Un intéressant",
        node.get_property_value(&property_name_for_locale("fr", "topic"), None)?,
    );
    t.doc = t.dm.find_translation(
        None,
        &format!("/functional/{}", t.test_node_name),
        "fr",
        true,
    )?;
    t.doc.assign("topic", "Un sujet intéressant")?;
    t.dm.flush()?;
    assert_document_stored(&t)?;
    Ok(())
}

/// changing the locale and flushing should pick up changes automatically.
#[test]
fn testUpdateLocaleAndFlush() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.flush()?;
    t.doc.assign("topic", "Un sujet intéressant")?;
    t.doc.assign("locale", "fr")?;
    t.dm.flush()?;
    assert_document_stored(&t)?;
    // Get de translation via fallback en
    t.doc = t.dm.find_translation(
        None,
        &format!("/functional/{}", t.test_node_name),
        "de",
        true,
    )?;
    t.doc.assign("topic", "Ein interessantes Thema")?;
    // set locale explicitly
    t.doc.assign("locale", "de")?;
    t.dm.flush()?;
    let node = get_test_node(&t)?;
    // ensure the new translation was bound and persisted
    assert_equals(
        "Ein interessantes Thema",
        node.get_property_value(&property_name_for_locale("de", "topic"), None)?,
    );
    Ok(())
}

#[test]
fn testFlush() -> TestResult {
    let t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.doc.assign("topic", "Un sujet intéressant")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.dm.flush()?;
    let node = get_test_node(&t)?;
    assert!(node.has_property(&property_name_for_locale("fr", "topic"))?);
    assert_equals(
        "Un autre sujet",
        node.get_property_value(&property_name_for_locale("fr", "topic"), None)?,
    );
    assert_equals("fr", t.doc.read("locale")?);
    Ok(())
}

#[test]
fn testFind() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    t.doc =
        t.dm.find(t.class, &format!("/functional/{}", t.test_node_name))?;
    assert!(!t.doc.is_null());
    assert_equals("en", t.doc.read("locale")?);
    let node = get_test_node(&t)?;
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert_equals(
        "Some interesting subject",
        node.get_property_value(&property_name_for_locale("en", "topic"), None)?,
    );
    Ok(())
}

#[test]
fn testFindTranslation() -> TestResult {
    let mut t = set_up()?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.doc.assign("locale", "fr")?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "fr",
        true,
    )?;
    assert!(!t.doc.is_null());
    assert_equals("fr", t.doc.read("locale")?);
    assert_equals("Un autre sujet", t.doc.read("topic")?);
    Ok(())
}

/// Test that children are retrieved in the parent locale.
#[test]
fn testFindTranslationWithChildren() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    let comment = new(COMMENT, &[])?;
    comment.assign("name", "new-comment")?;
    comment.assign("parent", &t.doc)?;
    t.dm.persist(&comment)?;
    comment.invoke("setText", &[Value::from("This is a great article")])?;
    t.dm.bind_translation(&comment, "en")?;
    comment.invoke("setText", &[Value::from("Très bon article")])?;
    t.dm.bind_translation(&comment, "fr")?;
    t.dm.flush()?;
    t.dm.clear()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "fr",
        true,
    )?;
    assert_equals("en", t.doc.read("locale")?);
    let children = t.doc.invoke("getChildren", &[])?;
    for (_, comment) in entries(&children)? {
        assert_equals("fr", comment.read("locale")?);
        assert_equals("Très bon article", comment.invoke("getText", &[])?);
    }
    t.doc.assign("topic", "Un autre sujet")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "fr",
        true,
    )?;
    assert_equals("fr", t.doc.read("locale")?);
    let children = t.doc.invoke("getChildren", &[])?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_equals("fr", comment.read("locale")?);
        assert_equals("Très bon article", comment.invoke("getText", &[])?);
    }
    let children = t.dm.get_children(&t.doc, None, -1, None)?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_equals("fr", comment.read("locale")?);
        assert_equals("Très bon article", comment.invoke("getText", &[])?);
    }
    set_mapping(&t.metadata, "children", "cascade", CASCADE_TRANSLATION);
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "en",
        true,
    )?;
    assert_equals("en", t.doc.read("locale")?);
    let children = t.doc.invoke("getChildren", &[])?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_equals("en", comment.read("locale")?);
        assert_equals("This is a great article", comment.invoke("getText", &[])?);
    }
    let children = t.dm.get_children(&t.doc, None, -1, None)?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_equals("en", comment.read("locale")?);
        assert_equals("This is a great article", comment.invoke("getText", &[])?);
    }
    Ok(())
}

/// Test that children are retrieved in the parent locale.
#[test]
fn testFindTranslationWithUntranslatedChildren() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    let test_node = t.node.get_node(t.test_node_name)?;
    test_node.add_node("new-comment", None)?;
    t.session.save()?;
    t.dm.clear()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "fr",
        true,
    )?;
    assert_equals("fr", t.doc.read("locale")?);
    let children = t.doc.invoke("getChildren", &[])?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_instance_of(GENERIC, &comment);
        assert_eq!(
            t.dm.get_unit_of_work()
                .get_current_locale(&object(&comment), None)?,
            None
        );
    }
    t.dm.clear()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "en",
        true,
    )?;
    let children = t.dm.get_children(&t.doc, None, -1, None)?;
    assert_count(1, &children)?;
    for (_, comment) in entries(&children)? {
        assert_instance_of(GENERIC, &comment);
        assert_eq!(
            t.dm.get_unit_of_work()
                .get_current_locale(&object(&comment), None)?,
            None
        );
    }
    Ok(())
}

#[test]
fn testFindByUUID() -> TestResult {
    let t = set_up()?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.doc.assign("locale", "fr")?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    let node = t
        .session
        .get_node(&format!("/functional/{}", t.test_node_name), -1)?;
    node.add_mixin("mix:referenceable")?;
    t.session.save()?;
    assert_instance_of(
        t.class,
        t.dm.find_translation(t.class, &node.get_identifier()?, "fr", true)?,
    );
    Ok(())
}

/// Italian translation does not exist so as defined in $this->localePrefs we
/// will get french as it has higher priority than english.
#[test]
fn testFindWithLanguageFallback() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.doc.assign("text", "Text")?;
    t.doc.assign("locale", "fr")?;
    t.dm.flush()?;
    t.dm.get_locale_chooser_strategy()?.set_locale("it")?;
    t.doc =
        t.dm.find(t.class, &format!("/functional/{}", t.test_node_name))?;
    assert!(!t.doc.is_null());
    assert_equals("fr", t.doc.read("locale")?);
    assert_equals("Un autre sujet", t.doc.read("topic")?);
    assert_equals("Text", t.doc.read("text")?);
    Ok(())
}

/// Same as findWithLanguageFallback, but all properties are nullable.
#[test]
fn testFindWithLanguageFallbackNullable() -> TestResult {
    let t = set_up()?;
    let doc = new(COMMENT, &[])?;
    doc.assign("id", "/functional/fallback-nullable")?;
    doc.invoke("setText", &[Value::from("Un commentaire")])?;
    doc.assign("locale", "fr")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    t.dm.get_locale_chooser_strategy()?.set_locale("it")?;
    let doc = t.dm.find(None, "/functional/fallback-nullable")?;
    assert!(!doc.is_null());
    assert_equals("fr", doc.read("locale")?);
    assert_equals("Un commentaire", doc.invoke("getText", &[])?);
    Ok(())
}

/// Italian translation does not exist so as defined in $this->localePrefs we
/// will get french as it has higher priority than english.
#[test]
fn testFindTranslationWithLanguageFallback() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.doc.assign("topic", "Un autre sujet")?;
    t.doc.assign("locale", "fr")?;
    t.dm.flush()?;
    t.doc = t.dm.find_translation(
        t.class,
        &format!("/functional/{}", t.test_node_name),
        "it",
        true,
    )?;
    assert!(!t.doc.is_null());
    assert_equals("fr", t.doc.read("locale")?);
    assert_equals("Un autre sujet", t.doc.read("topic")?);
    Ok(())
}

#[test]
fn testFindTranslationWithInvalidLanguageFallback() -> TestResult {
    let t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    expect_exception(MISSING_TRANSLATION_EXCEPTION, None, || {
        t.dm.find_translation(
            t.class,
            &format!("/functional/{}", t.test_node_name),
            "es",
            true,
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Italian translation does not exist so as defined in $this->localePrefs we
/// will get french as it has higher priority than english.
#[test]
fn testFindTranslationNoFallback() -> TestResult {
    let t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    // if we do not flush, the translation node does not exist
    let doc =
        t.dm.find_translation(t.class, &text(&t.doc.read("id")?), "it", true)?;
    assert_instance_of(ARTICLE, &doc);
    assert_equals("John Doe", doc.read("author")?);
    assert_equals("en", doc.read("locale")?);
    expect_exception(MISSING_TRANSLATION_EXCEPTION, None, || {
        t.dm.find_translation(
            t.class,
            &format!("/functional/{}", t.test_node_name),
            "it",
            false,
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Test what happens if all document fields are nullable and actually null.
#[test]
fn testTranslationOnlyNullProperties() -> TestResult {
    let t = set_up()?;
    let path = format!("{}/only-null", t.node.get_path()?);
    let doc = new(COMMENT, &[])?;
    doc.assign("id", &path)?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let doc = t.dm.find(None, &path)?;
    assert_instance_of(COMMENT, &doc);
    assert!(doc.invoke("getText", &[])?.is_null());
    Ok(())
}

/// We only validate when saving, never when loading. This has to find the
/// incomplete english translation.
#[test]
fn testFindNullableFieldIncomplete() -> TestResult {
    let t = set_up()?;
    let node = t.node.add_node("find", None)?;
    node.set_property("phpcr:class", &Value::from(ARTICLE), None)?;
    node.set_property(
        &property_name_for_locale("en", "topic"),
        &Value::from("title"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("de", "topic"),
        &Value::from("Titel"),
        None,
    )?;
    t.dm.get_phpcr_session().save()?;
    t.dm.clear()?;
    let doc = t.dm.find(None, &format!("{}/find", t.node.get_path()?))?;
    assert_instance_of(ARTICLE, &doc);
    assert_equals("en", doc.read("locale")?);
    assert_equals("title", doc.read("topic")?);
    assert!(doc.read("text")?.is_null());
    Ok(())
}

/// No translation whatsoever is available. All translated fields have to be
/// null as we do not validate on loading.
#[test]
fn testFindNullableFieldNone() -> TestResult {
    let t = set_up()?;
    let node = t.node.add_node("find", None)?;
    node.set_property("phpcr:class", &Value::from(ARTICLE), None)?;
    t.dm.get_phpcr_session().save()?;
    t.dm.clear()?;
    let doc = t.dm.find(None, &format!("{}/find", t.node.get_path()?))?;
    assert_instance_of(ARTICLE, &doc);
    assert_equals("en", doc.read("locale")?);
    assert!(doc.read("topic")?.is_null());
    assert!(doc.read("text")?.is_null());
    Ok(())
}

#[test]
fn testFlushNullableFieldNotSetInsert() -> TestResult {
    let t = set_up()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("id", format!("{}/flush", t.node.get_path()?))?;
    doc.assign("topic", "title")?;
    doc.assign("locale", "en")?;
    t.dm.persist(&doc)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFlushNullableFieldNotSetUpdate() -> TestResult {
    let t = set_up()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("id", format!("{}/flush", t.node.get_path()?))?;
    doc.assign("topic", "title")?;
    doc.assign("text", "text")?;
    doc.assign("locale", "en")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    doc.assign("topic", Value::Null)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testGetLocaleFor() -> TestResult {
    let t = set_up()?;
    // Only 1 language is persisted
    t.dm.persist(&t.doc)?;
    t.dm.flush()?;
    let locales = t.dm.get_locales_for(&t.doc, false)?;
    assert_equals(list(["en"]), &locales);
    // A second language is persisted
    t.dm.bind_translation(&t.doc, "fr")?;
    // Check that french is now also returned even without having flushed
    let locales = t.dm.get_locales_for(&t.doc, false)?;
    assert_count(2, &locales)?;
    assert_contains("en", &locales)?;
    assert_contains("fr", &locales)?;
    t.dm.flush()?;
    let locales = t.dm.get_locales_for(&t.doc, false)?;
    assert_count(2, &locales)?;
    assert_contains("en", &locales)?;
    assert_contains("fr", &locales)?;
    // A third language is bound but not yet flushed
    t.dm.bind_translation(&t.doc, "de")?;
    let locales = t.dm.get_locales_for(&t.doc, false)?;
    assert_count(3, &locales)?;
    assert_contains("en", &locales)?;
    assert_contains("fr", &locales)?;
    assert_contains("de", &locales)?;
    Ok(())
}

#[test]
fn testRemove() -> TestResult {
    let mut t = set_up()?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.bind_translation(&t.doc, "fr")?;
    t.dm.flush()?;
    t.dm.remove(&t.doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    t.doc =
        t.dm.find(t.class, &format!("/functional/{}", t.test_node_name))?;
    assert!(t.doc.is_null());
    t.doc = new(ARTICLE, &[])?;
    t.doc
        .assign("id", format!("/functional/{}", t.test_node_name))?;
    t.doc.assign("author", "John Doe")?;
    t.doc.assign("topic", "Some interesting subject")?;
    t.doc.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    t.dm.flush()?;
    let locales = t.dm.get_locales_for(&t.doc, false)?;
    assert_equals(list(["en"]), &locales);
    Ok(())
}

#[test]
fn testInvalidTranslationStrategy() -> TestResult {
    let mut t = set_up()?;
    t.doc = new(INVALID_MAPPING, &[])?;
    t.doc
        .assign("id", format!("/functional/{}", t.test_node_name))?;
    t.doc.assign("topic", "foo")?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

/// bindTranslation with a document that is not persisted should fail.
#[test]
fn testBindTranslationWithoutPersist() -> TestResult {
    let mut t = set_up()?;
    t.doc = new(CMS_ARTICLE, &[])?;
    t.doc
        .assign("id", format!("/functional/{}", t.test_node_name))?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.bind_translation(&t.doc, "en")?;
        Ok(())
    })?;
    Ok(())
}

/// bindTranslation with a document that is not translatable should fail.
#[test]
fn testBindTranslationNonTranslatable() -> TestResult {
    let mut t = set_up()?;
    t.doc = new(CMS_ARTICLE, &[])?;
    t.doc
        .assign("id", format!("/functional/{}", t.test_node_name))?;
    t.dm.persist(&t.doc)?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        t.dm.bind_translation(&t.doc, "en")?;
        Ok(())
    })?;
    Ok(())
}

/// bindTranslation with a document inheriting from a translatable document
/// should not fail.
#[test]
fn testBindTranslationInherited() -> TestResult {
    let mut t = set_up()?;
    t.doc = new(DERIVED_ARTICLE, &[])?;
    t.doc
        .assign("id", format!("/functional/{}", t.test_node_name))?;
    t.dm.persist(&t.doc)?;
    t.dm.bind_translation(&t.doc, "en")?;
    assert_equals("en", t.doc.read("locale")?);
    Ok(())
}

#[test]
fn testFindTranslationNonPersisted() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    t.dm.persist(&a)?;
    let translations = map([
        (
            "en",
            map([
                ("topic", Value::from("Welcome")),
                ("assoc_value", Value::from("in en")),
            ]),
        ),
        (
            "fr",
            map([
                ("topic", Value::from("Bienvenue")),
                ("assoc_value", Value::from("in fr")),
            ]),
        ),
        (
            "de",
            map([
                ("topic", Value::from("Wilkommen")),
                ("assoc_value", Value::from("in de")),
            ]),
        ),
    ]);
    for (locale, values) in entries(&translations)? {
        a.assign("topic", values.at("topic")?)?;
        a.assign("assoc", map([("key", values.at("assoc_value")?)]))?;
        t.dm.bind_translation(&a, &text(&locale))?;
    }
    for (locale, values) in entries(&translations)? {
        let trans = t.dm.find_translation(
            ARTICLE,
            &format!("/functional/{}", t.test_node_name),
            &text(&locale),
            true,
        )?;
        assert!(!trans.is_null());
        assert_instance_of(ARTICLE, &trans);
        assert_equals(values.at("topic")?, trans.read("topic")?);
        assert_equals(values.at("assoc_value")?, trans.read("assoc")?.at("key")?);
        assert_equals(&locale, trans.read("locale")?);
    }
    let locales = t.dm.get_locales_for(&a, false)?;
    assert_equals(list(["en", "fr", "de"]), &locales);
    Ok(())
}

/// When loading the "it" locale, the fallback is "de" and we have a not yet
/// flushed translation for that.
#[test]
fn testFindTranslationNonPersistedFallback() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "Some text")?;
    t.dm.persist(&a)?;
    t.dm.flush()?;
    a.assign("topic", "Guten tag")?;
    t.dm.bind_translation(&a, "de")?;
    // find the italian translation
    let trans = t.dm.find_translation(
        None,
        &format!("/functional/{}", t.test_node_name),
        "it",
        true,
    )?;
    assert!(!trans.is_null());
    assert_instance_of(ARTICLE, &trans);
    assert_equals("Guten tag", trans.read("topic")?);
    assert_equals("de", trans.read("locale")?);
    Ok(())
}

/// The locale is only in memory.
#[test]
fn testBindTranslationMemoryOverwrite() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "This is an article in English")?;
    t.dm.persist(&a)?;
    t.dm.flush()?;
    a.assign("topic", "Guten tag")?;
    a.assign("text", "Dies ist ein Artikel Deutsch")?;
    t.dm.persist(&a)?;
    t.dm.bind_translation(&a, "de")?;
    let a = t.dm.find_translation(
        None,
        &format!("/functional/{}", t.test_node_name),
        "en",
        true,
    )?;
    a.assign("topic", "Hallo")?;
    expect_exception(
        RUNTIME_EXCEPTION,
        Some("Translation \"de\" already exists"),
        || {
            t.dm.bind_translation(&a, "de")?;
            Ok(())
        },
    )?;
    Ok(())
}

/// The locale is flushed.
#[test]
fn testBindTranslationFlushedOverwrite() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "This is an article in English")?;
    t.dm.persist(&a)?;
    expect_exception(
        RUNTIME_EXCEPTION,
        Some("Translation \"de\" already exists"),
        || {
            t.dm.flush()?;
            a.assign("topic", "Guten tag")?;
            a.assign("text", "Dies ist ein Artikel Deutsch")?;
            t.dm.persist(&a)?;
            t.dm.bind_translation(&a, "de")?;
            t.dm.flush()?;
            let a = t.dm.find_translation(
                None,
                &format!("/functional/{}", t.test_node_name),
                "en",
                true,
            )?;
            a.assign("topic", "Hallo")?;
            t.dm.bind_translation(&a, "de")?;
            Ok(())
        },
    )?;
    Ok(())
}

/// The locale is not even currently loaded.
#[test]
fn testBindTranslationOverwrite() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "This is an article in English")?;
    t.dm.persist(&a)?;
    t.dm.flush()?;
    a.assign("topic", "Guten tag")?;
    a.assign("text", "Dies ist ein Artikel Deutsch")?;
    t.dm.persist(&a)?;
    t.dm.bind_translation(&a, "de")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let a =
        t.dm.find(None, &format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hallo")?;
    expect_exception(
        RUNTIME_EXCEPTION,
        Some("Translation \"de\" already exists"),
        || {
            t.dm.bind_translation(&a, "de")?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testAssocWithNulls() -> TestResult {
    let t = set_up()?;
    let assoc = map([
        ("foo", Value::from("bar")),
        ("test", Value::Null),
        ("2", Value::from("huhu")),
    ]);
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "This is an article in English")?;
    a.assign("assoc", &assoc)?;
    t.dm.persist(&a)?;
    t.dm.bind_translation(&a, "de")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let a =
        t.dm.find(None, &format!("/functional/{}", t.test_node_name))?;
    assert_equals(&assoc, a.read("assoc")?);
    Ok(())
}

#[test]
fn testAdditionalFindCallsDoNotRefresh() -> TestResult {
    let t = set_up()?;
    let a = new(ARTICLE, &[])?;
    a.assign("id", format!("/functional/{}", t.test_node_name))?;
    a.assign("topic", "Hello")?;
    a.assign("text", "Some text")?;
    t.dm.persist(&a)?;
    t.dm.flush()?;
    a.assign("topic", "Guten tag")?;
    let trans = t.dm.find_translation(
        None,
        &format!("/functional/{}", t.test_node_name),
        "en",
        true,
    )?;
    assert_equals("Guten tag", trans.read("topic")?);
    Ok(())
}

#[test]
fn testMangerIsNotDroppingTranslationWhenDuplicateIdsArePassedToFindMany() -> TestResult {
    let t = set_up()?;
    let mut ids = Vec::new();
    let articles = list(["someText", "moreText", "someMoreText"]);
    for (_, article) in entries(&articles)? {
        let a = new(ARTICLE, &[])?;
        let id = format!("/functional/{}{}", t.test_node_name, text(&article));
        a.assign("id", &id)?;
        ids.push(id);
        a.assign("topic", &article)?;
        a.assign("text", &article)?;
        t.dm.persist(&a)?;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let duplicate_ids_list = [ids.clone(), ids].concat();
    let documents = t.dm.find_many(t.class, &duplicate_ids_list)?;
    assert_count(count(&articles)?, &documents)?;
    for (_, document) in entries(&documents)? {
        assert_same("en", document.read("locale")?);
        assert!(!document.read("text")?.is_null());
    }
    Ok(())
}

fn get_test_node(t: &Fixture) -> TestResult<Arc<dyn NodeInterface>> {
    t.session
        .get_node(&format!("/functional/{}", t.test_node_name), -1)
}

fn assert_document_stored(t: &Fixture) -> TestResult {
    let node = get_test_node(t)?;
    assert!(!node.has_property("topic")?);
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert_equals(
        "Some interesting subject",
        node.get_property_value(&property_name_for_locale("en", "topic"), None)?,
    );
    assert!(node.has_property(&property_name_for_locale("fr", "topic"))?);
    assert_equals(
        "Un sujet intéressant",
        node.get_property_value(&property_name_for_locale("fr", "topic"), None)?,
    );
    assert_equals("fr", t.doc.read("locale")?);
    Ok(())
}
