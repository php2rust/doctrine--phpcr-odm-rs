//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Translation/AttributeTranslationStrategyTest.php

use crate::support::prelude::*;

const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";

struct Fixture {
    test_node_name: &'static str,
    dm: Dm,
    session: Arc<dyn SessionInterface>,
    metadata: Arc<ClassMetadata>,
}

fn set_up() -> TestResult<Fixture> {
    let test_node_name = "__test-node__";
    let dm = create_document_manager()?;
    let session = dm.get_phpcr_session();
    let metadata = dm.get_class_metadata(ARTICLE)?;
    Ok(Fixture {
        test_node_name,
        dm,
        session,
        metadata,
    })
}

#[test]
fn testSaveTranslation() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    let node = get_test_node(&t)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    set_key(&mut data, "topic", "Un sujet intéressant");
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.flush()?;
    // Then test we have what we expect in the content repository
    let node = t.session.get_node(&format!("/{}", t.test_node_name), -1)?;
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("fr", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    assert!(node.has_property(&property_name_for_locale("fr", "text"))?);
    assert!(!node.has_property(&property_name_for_locale("fr", "author"))?);
    assert!(!node.has_property(&property_name_for_locale("en", "author"))?);
    assert_equals(
        "Some interesting subject",
        node.get_property_value(&property_name_for_locale("en", "topic"), None)?,
    );
    assert_equals(
        "Un sujet intéressant",
        node.get_property_value(&property_name_for_locale("fr", "topic"), None)?,
    );
    assert_equals(
        "Lorem ipsum...",
        node.get_property_value(&property_name_for_locale("en", "text"), None)?,
    );
    assert_equals(
        "Lorem ipsum...",
        node.get_property_value(&property_name_for_locale("fr", "text"), None)?,
    );
    Ok(())
}

#[test]
fn testLoadTranslation() -> TestResult {
    let t = set_up()?;
    // Create the node in the content repository
    let node = get_test_node(&t)?;
    node.set_property(
        &property_name_for_locale("en", "topic"),
        &Value::from("English topic"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en", "text"),
        &Value::from("English text"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en", "custom-property-name"),
        &Value::from("Custom property name"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("fr", "topic"),
        &Value::from("Sujet français"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("fr", "text"),
        &Value::from("Texte français"),
        None,
    )?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    t.session.save()?;
    // Then try to read it's translation
    let doc = new(ARTICLE, &[])?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?);
    // And check the translatable properties have the correct value
    assert_equals("English topic", doc.read("topic")?);
    assert_equals("English text", doc.invoke("getText", &[])?);
    assert_equals("Custom property name", doc.read("customPropertyName")?);
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    // nullable
    // Load another language and test the document has been updated
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert_equals("Sujet français", doc.read("topic")?);
    assert_equals("Texte français", doc.invoke("getText", &[])?);
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    Ok(())
}

#[test]
fn testSubRegionSaveTranslation() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    let node = get_test_node(&t)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    set_key(&mut data, "topic", "Some interesting american subject");
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en_US"))?;
    t.dm.flush()?;
    // Then test we have what we expect in the content repository
    let node = t.session.get_node(&format!("/{}", t.test_node_name), -1)?;
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en_US", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    assert!(node.has_property(&property_name_for_locale("en_US", "text"))?);
    assert!(!node.has_property(&property_name_for_locale("en", "author"))?);
    assert!(!node.has_property(&property_name_for_locale("en_US", "author"))?);
    assert_equals(
        "Some interesting subject",
        node.get_property_value(&property_name_for_locale("en", "topic"), None)?,
    );
    assert_equals(
        "Some interesting american subject",
        node.get_property_value(&property_name_for_locale("en_US", "topic"), None)?,
    );
    assert_equals(
        "Lorem ipsum...",
        node.get_property_value(&property_name_for_locale("en", "text"), None)?,
    );
    assert_equals(
        "Lorem ipsum...",
        node.get_property_value(&property_name_for_locale("en_US", "text"), None)?,
    );
    // make sure getLocalesFor works as well.
    let doc = new(ARTICLE, &[])?;
    let locales = list(strategy.get_locales_for(&object(&doc), &node, &t.metadata.info())?);
    assert_equals(list(["en", "en_US"]), &locales);
    Ok(())
}

#[test]
fn testSubRegionLoadTranslation() -> TestResult {
    let t = set_up()?;
    // Create the node in the content repository
    let node = get_test_node(&t)?;
    node.set_property(
        &property_name_for_locale("en", "topic"),
        &Value::from("English topic"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en", "text"),
        &Value::from("English text"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en", "custom-property-name"),
        &Value::from("Custom property name"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en_US", "topic"),
        &Value::from("American topic"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en_US", "text"),
        &Value::from("American text"),
        None,
    )?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    t.session.save()?;
    // Then try to read it's translation
    let doc = new(ARTICLE, &[])?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?);
    // And check the translatable properties have the correct value
    assert_equals("English topic", doc.read("topic")?);
    assert_equals("English text", doc.invoke("getText", &[])?);
    assert_equals("Custom property name", doc.read("customPropertyName")?);
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    // nullable
    // Load another language and test the document has been updated
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en_US")?;
    assert_equals("American topic", doc.read("topic")?);
    assert_equals("American text", doc.invoke("getText", &[])?);
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    Ok(())
}

#[test]
fn testLoadTranslationNotNullable() -> TestResult {
    let t = set_up()?;
    // Create the node in the content repository
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    t.session.save()?;
    // Then try to read it's translation
    let doc = new(ARTICLE, &[])?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(!strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?);
    Ok(())
}

/// Test what happens if some document field is null.
/// If either load or save fail fix that first, as this test uses both.
#[test]
fn testTranslationNullProperties() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    set_key(&mut data, "nullable", "not null");
    set_key(&mut data, "customPropertyName", "Custom property name");
    set_key(&mut data, "settings", map([("key", Value::from("value"))]));
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Un sujet intéressant");
    set_key(&mut data, "text", "Lorem français");
    set_key(&mut data, "customPropertyName", Value::Null);
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.flush()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", "John Doe")?;
    doc.assign("topic", data.at("topic")?)?;
    doc.invoke("setText", &[data.at("text")?])?;
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?;
    assert_equals("Some interesting subject", doc.read("topic")?);
    assert_equals("Lorem ipsum...", doc.invoke("getText", &[])?);
    assert_equals("not null", doc.read("nullable")?);
    assert_equals("Custom property name", doc.read("customPropertyName")?);
    assert_equals(
        map([("key", Value::from("value"))]),
        doc.invoke("getSettings", &[])?,
    );
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert_equals("Un sujet intéressant", doc.read("topic")?);
    assert_equals("Lorem français", doc.invoke("getText", &[])?);
    assert!(doc.read("nullable")?.is_null());
    assert!(doc.read("customPropertyName")?.is_null());
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    let null_fields = node
        .get_property("phpcr_locale:frnullfields")?
        .get_value()?;
    assert_equals(list(["custom-property-name"]), &null_fields);
    Ok(())
}

#[test]
fn testRemoveTranslation() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    set_key(
        &mut data,
        "settings",
        map([("setting-1", Value::from("one-setting"))]),
    );
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    set_key(&mut data, "topic", "sujet interessant");
    set_key(&mut data, "text", Value::Null);
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    assert!(node.has_property(&property_name_for_locale("fr", "topic"))?);
    assert!(node.has_property("phpcr_locale:frnullfields")?);
    // Then remove the french translation
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", "John Doe")?;
    doc.assign("topic", data.at("topic")?)?;
    doc.invoke("setText", &[data.at("text")?])?;
    strategy.remove_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert!(!node.has_property(&property_name_for_locale("fr", "topic"))?);
    assert!(!node.has_property(&property_name_for_locale("fr", "text"))?);
    assert!(!node.has_property("phpcr_locale:frnullfields")?);
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    Ok(())
}

#[test]
fn testRemoveTranslationSubLocale() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    set_key(
        &mut data,
        "settings",
        map([("setting-1", Value::from("one-setting"))]),
    );
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    set_key(&mut data, "topic", "sujet interessant");
    set_key(&mut data, "text", Value::Null);
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr_CA"))?;
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    assert!(node.has_property(&property_name_for_locale("fr_CA", "topic"))?);
    assert!(node.has_property("phpcr_locale:fr_CAnullfields")?);
    // Then remove the french translation
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", "John Doe")?;
    doc.assign("topic", data.at("topic")?)?;
    doc.invoke("setText", &[data.at("text")?])?;
    strategy.remove_translation(&object(&doc), &node, &t.metadata.info(), "fr_CA")?;
    assert!(!node.has_property(&property_name_for_locale("fr_CA", "topic"))?);
    assert!(!node.has_property(&property_name_for_locale("fr_CA", "text"))?);
    assert!(!node.has_property("phpcr_locale:fr_CAnullfields")?);
    assert!(node.has_property(&property_name_for_locale("en", "topic"))?);
    assert!(node.has_property(&property_name_for_locale("en", "text"))?);
    Ok(())
}

#[test]
fn testGetLocalesFor() -> TestResult {
    let t = set_up()?;
    let node = get_test_node(&t)?;
    node.set_property(
        &property_name_for_locale("en", "topic"),
        &Value::from("English topic"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("en", "text"),
        &Value::from("English text"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("fr", "topic"),
        &Value::from("Sujet français"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("fr", "text"),
        &Value::from("Texte français"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("de", "topic"),
        &Value::from("Deutche Betreff"),
        None,
    )?;
    node.set_property(
        &property_name_for_locale("de", "text"),
        &Value::from("Deutche Texte"),
        None,
    )?;
    t.session.save()?;
    let doc = new(ARTICLE, &[])?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    let locales = list(strategy.get_locales_for(&object(&doc), &node, &t.metadata.info())?);
    assert!(matches!(locales, Value::Array(_)));
    assert_count(3, &locales)?;
    assert_contains("fr", &locales)?;
    assert_contains("en", &locales)?;
    assert_contains("de", &locales)?;
    Ok(())
}

/// Caution : Jackalope\Property guess the property type on the first element
/// So if it's an boolean, all your array will be set to true
/// The Array has to be an array of string.
#[test]
fn testTranslationArrayProperties() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    set_key(
        &mut data,
        "settings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("great-article-in-english.html")),
        ]),
    );
    set_key(
        &mut data,
        "customNameSettings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("great-article-in-english.html")),
        ]),
    );
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    set_key(&mut data, "topic", "Un sujet intéressant");
    set_key(
        &mut data,
        "settings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("super-article-en-francais.html")),
        ]),
    );
    set_key(
        &mut data,
        "customNameSettings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("super-article-en-francais.html")),
        ]),
    );
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.flush()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", "John Doe")?;
    doc.assign("topic", data.at("topic")?)?;
    doc.invoke("setText", &[data.at("text")?])?;
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?;
    assert_equals(
        list(["is-active", "url"]),
        keys(&doc.invoke("getSettings", &[])?)?,
    );
    assert_equals(
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("great-article-in-english.html")),
        ]),
        doc.invoke("getSettings", &[])?,
    );
    assert_equals(
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("great-article-in-english.html")),
        ]),
        doc.read("customNameSettings")?,
    );
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert_equals(
        list(["is-active", "url"]),
        keys(&doc.invoke("getSettings", &[])?)?,
    );
    assert_equals(
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("super-article-en-francais.html")),
        ]),
        doc.invoke("getSettings", &[])?,
    );
    assert_equals(
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("super-article-en-francais.html")),
        ]),
        doc.read("customNameSettings")?,
    );
    Ok(())
}

#[test]
fn testQueryBuilder() -> TestResult {
    let t = set_up()?;
    let strategy = Arc::new(AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0)));
    t.dm.set_translation_strategy("attribute", strategy.clone());
    t.dm.set_locale_chooser_strategy(locale_chooser(
        &map([("en", list(["fr"])), ("fr", list(["en"]))]),
        "en",
    ));
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "topic", "Some interesting subject");
    set_key(&mut data, "text", "Lorem ipsum...");
    set_key(
        &mut data,
        "settings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("great-article-in-english.html")),
        ]),
    );
    let node = get_test_node(&t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    node.set_property("phpcr:class", &Value::from(ARTICLE), None)?;
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    set_key(&mut data, "topic", "Un sujet intéressant");
    set_key(
        &mut data,
        "settings",
        map([
            ("is-active", Value::from("true")),
            ("url", Value::from("super-article-en-francais.html")),
        ]),
    );
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.get_phpcr_session().save()?;
    let qb = t.dm.create_query_builder()?;
    qb.from(None)?.document(ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Not Exist"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.from(None)?.document(ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Un sujet intéressant"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.set_locale(None);
    qb.from(None)?.document(ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Un sujet intéressant"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.from(None)?.document(ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Some interesting subject"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(1, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.set_locale(Some("fr"));
    qb.from(None)?.document(ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Un sujet intéressant"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(1, &res)?;
    Ok(())
}

fn remove_test_node(t: &Fixture) -> TestResult {
    let root = t.session.get_root_node()?;
    if root.has_node(t.test_node_name)? {
        root.get_node(t.test_node_name)?.remove()?;
        t.session.save()?;
    }
    Ok(())
}

fn get_test_node(t: &Fixture) -> TestResult<Arc<dyn NodeInterface>> {
    remove_test_node(t)?;
    let node = t
        .session
        .get_root_node()?
        .add_node(t.test_node_name, None)?;
    t.session.save()?;
    t.dm.clear()?;
    Ok(node.clone())
}
