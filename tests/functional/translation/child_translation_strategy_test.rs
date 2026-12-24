//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Translation/ChildTranslationStrategyTest.php

use crate::support::prelude::*;

const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";
const CHILD_TRANSLATION_ARTICLE: &str =
    "Doctrine\\Tests\\Models\\Translation\\ChildTranslationArticle";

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
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    set_key(&mut data, "topic", "Un sujet intéressant");
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.get_phpcr_session().save()?;
    // Then test we have what we expect in the content repository
    let node_en = t
        .session
        .get_node(&node_name_for_locale(&t, &Value::from("en"))?, -1)?;
    let node_fr = t
        .session
        .get_node(&node_name_for_locale(&t, &Value::from("fr"))?, -1)?;
    assert!(node_en.has_property("topic")?);
    assert!(node_fr.has_property("topic")?);
    assert!(node_en.has_property("text")?);
    assert!(node_fr.has_property("text")?);
    assert!(!node_fr.has_property("author")?);
    assert!(!node_en.has_property("author")?);
    assert_equals(
        "Some interesting subject",
        node_en.get_property_value("topic", None)?,
    );
    assert_equals(
        "Un sujet intéressant",
        node_fr.get_property_value("topic", None)?,
    );
    assert_equals("Lorem ipsum...", node_en.get_property_value("text", None)?);
    assert_equals("Lorem ipsum...", node_fr.get_property_value("text", None)?);
    Ok(())
}

#[test]
fn testLoadTranslation() -> TestResult {
    let t = set_up()?;
    // First save some translations
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "author", "John Doe");
    set_key(&mut data, "topic", "English topic");
    set_key(&mut data, "text", "English text");
    set_key(&mut data, "nullable", "not null");
    set_key(&mut data, "settings", map([("key", Value::from("value"))]));
    let node = get_test_node(&t)?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("en"))?;
    // Save translation in another language
    let mut data = Value::Array(PhpArray::new());
    set_key(&mut data, "author", "John Doe");
    set_key(&mut data, "topic", "Sujet français");
    set_key(&mut data, "text", "Texte français");
    strategy.save_translation(&array(&data), &node, &t.metadata.info(), Some("fr"))?;
    t.dm.flush()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", data.at("author")?)?;
    doc.assign("topic", data.at("topic")?)?;
    doc.invoke("setText", &[data.at("text")?])?;
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?;
    // And check the translatable properties have the correct value
    assert_equals("English topic", doc.read("topic")?);
    assert_equals("English text", doc.invoke("getText", &[])?);
    assert_equals("not null", doc.read("nullable")?);
    assert_equals(
        map([("key", Value::from("value"))]),
        doc.invoke("getSettings", &[])?,
    );
    // Load another language and test the document has been updated
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert_equals("Sujet français", doc.read("topic")?);
    assert_equals("Texte français", doc.read("text")?);
    assert!(doc.read("nullable")?.is_null());
    assert_equals(
        Value::Array(PhpArray::new()),
        doc.invoke("getSettings", &[])?,
    );
    Ok(())
}

#[test]
fn testTranslationNullProperties() -> TestResult {
    let t = set_up()?;
    // Create the node in the content repository
    let node = fill_translations(&t)?;
    // Then try to read it's translation
    let doc = new(ARTICLE, &[])?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?;
    // And check the translatable properties have the correct value
    assert_equals("English topic", doc.read("topic")?);
    assert_equals("English text", doc.invoke("getText", &[])?);
    // Load another language and test the document has been updated
    strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?;
    assert_equals("Sujet français", doc.read("topic")?);
    assert_equals("Texte français", doc.invoke("getText", &[])?);
    Ok(())
}

#[test]
fn testRemoveTranslation() -> TestResult {
    let t = set_up()?;
    let node = fill_translations(&t)?;
    let doc = new(ARTICLE, &[])?;
    let sub_node_en = node.get_node("phpcr_locale:en")?;
    let sub_node_fr = node.get_node("phpcr_locale:fr")?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.remove_translation(&object(&doc), &node, &t.metadata.info(), "en")?;
    assert!(is_deleted(&sub_node_en));
    assert!(sub_node_fr.has_property("topic")?);
    assert!(sub_node_fr.has_property("text")?);
    Ok(())
}

#[test]
fn testRemoveAllTranslations() -> TestResult {
    let t = set_up()?;
    let node = fill_translations(&t)?;
    let doc = new(ARTICLE, &[])?;
    let sub_node_en = node.get_node("phpcr_locale:en")?;
    let sub_node_fr = node.get_node("phpcr_locale:fr")?;
    let sub_node_de = node.get_node("phpcr_locale:de")?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    strategy.remove_all_translations(&object(&doc), &node, &t.metadata.info())?;
    assert!(is_deleted(&sub_node_en));
    assert!(is_deleted(&sub_node_fr));
    assert!(is_deleted(&sub_node_de));
    Ok(())
}

#[test]
fn testGetLocaleFor() -> TestResult {
    let t = set_up()?;
    let node = fill_translations(&t)?;
    let doc = new(ARTICLE, &[])?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    let locales = list(strategy.get_locales_for(&object(&doc), &node, &t.metadata.info())?);
    assert!(matches!(locales, Value::Array(_)));
    assert_count(3, &locales)?;
    assert_contains("fr", &locales)?;
    assert_contains("en", &locales)?;
    assert_contains("de", &locales)?;
    Ok(())
}

#[test]
fn testLoadTranslationWithNullable() -> TestResult {
    let t = set_up()?;
    // Create the node in the content repository
    let node = fill_translations(&t)?;
    // Then try to read it's translation
    let doc = new(ARTICLE, &[])?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?);
    assert_equals("English is not null", doc.read("nullable")?);
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "fr")?);
    assert!(doc.read("nullable")?.is_null());
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "de")?);
    assert!(doc.read("nullable")?.is_null());
    Ok(())
}

#[test]
fn testLoadTranslationMissing() -> TestResult {
    let t = set_up()?;
    let node = fill_translations(&t)?;
    node.get_node("phpcr_locale:en")?.remove()?;
    t.session.save()?;
    let doc = new(ARTICLE, &[])?;
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
    assert!(!strategy.load_translation(&object(&doc), &node, &t.metadata.info(), "en")?);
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
    set_key(&mut data, "author", "John Doe");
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
    let strategy = ChildTranslationStrategy::new(Arc::downgrade(&t.dm.0));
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
    t.dm.flush()?;
    let doc = new(ARTICLE, &[])?;
    doc.assign("author", data.at("author")?)?;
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
    Ok(())
}

#[test]
fn testQueryBuilder() -> TestResult {
    let t = set_up()?;
    let strategy = t.dm.get_translation_strategy("child")?;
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
    node.set_property("phpcr:class", &Value::from(CHILD_TRANSLATION_ARTICLE), None)?;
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
    qb.from(None)?.document(CHILD_TRANSLATION_ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Not Exist"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.from(None)?.document(CHILD_TRANSLATION_ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Un sujet intéressant"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.set_locale(None);
    qb.from(None)?.document(CHILD_TRANSLATION_ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Un sujet intéressant"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(0, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.from(None)?.document(CHILD_TRANSLATION_ARTICLE, "a")?;
    qb.r#where()?
        .eq()?
        .field("a.topic")?
        .literal(Value::from("Some interesting subject"))?
        .end()?;
    let res = documents(&qb.get_query()?)?;
    assert_count(1, &res)?;
    let qb = t.dm.create_query_builder()?;
    qb.set_locale(Some("fr"));
    qb.from(None)?.document(CHILD_TRANSLATION_ARTICLE, "a")?;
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

fn node_name_for_locale(t: &Fixture, locale: &Value) -> TestResult<String> {
    Ok(format!(
        "/{}/phpcr_locale:{}",
        t.test_node_name,
        text(locale)
    ))
}

fn get_translation_node(
    t: &Fixture,
    parent_node: &Arc<dyn NodeInterface>,
    locale: &Value,
) -> TestResult<Arc<dyn NodeInterface>> {
    let sub_node = parent_node.add_node(&format!("phpcr_locale:{}", text(locale)), None)?;
    t.session.save()?;
    t.dm.clear()?;
    Ok(sub_node.clone())
}

fn fill_translations(t: &Fixture) -> TestResult<Arc<dyn NodeInterface>> {
    let node = get_test_node(t)?;
    node.set_property("author", &Value::from("John Doe"), None)?;
    let sub_node = get_translation_node(t, &node, &Value::from("en"))?;
    sub_node.set_property("topic", &Value::from("English topic"), None)?;
    sub_node.set_property("text", &Value::from("English text"), None)?;
    sub_node.set_property("settings", &Value::Array(PhpArray::new()), None)?;
    sub_node.set_property("nullable", &Value::from("English is not null"), None)?;
    let sub_node = get_translation_node(t, &node, &Value::from("fr"))?;
    sub_node.set_property("topic", &Value::from("Sujet français"), None)?;
    sub_node.set_property("text", &Value::from("Texte français"), None)?;
    sub_node.set_property("settings", &Value::Array(PhpArray::new()), None)?;
    let sub_node = get_translation_node(t, &node, &Value::from("de"))?;
    sub_node.set_property("topic", &Value::from("Deutscher Betreff"), None)?;
    sub_node.set_property("text", &Value::from("Deutscher Text"), None)?;
    sub_node.set_property("settings", &Value::Array(PhpArray::new()), None)?;
    t.session.save()?;
    Ok(node.clone())
}
