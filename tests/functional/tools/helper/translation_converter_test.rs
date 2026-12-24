//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Tools/Helper/TranslationConverterTest.php

use crate::support::prelude::*;

const COMMENT: &str = "Doctrine\\Tests\\Models\\Translation\\Comment";
const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";
const CHILD_TRANSLATION_COMMENT: &str =
    "Doctrine\\Tests\\Models\\Translation\\ChildTranslationComment";
const BLOG_COMMENT: &str = "Doctrine\\Tests\\Models\\Blog\\Comment";
const CHILD_TRANSLATION_ARTICLE: &str =
    "Doctrine\\Tests\\Models\\Translation\\ChildTranslationArticle";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    locale_prefs: Value,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
    session: Arc<dyn SessionInterface>,
    converter: TranslationConverter,
}

fn set_up() -> TestResult<Fixture> {
    let locale_prefs = map([("en", list(["de"])), ("de", list(["en"]))]);
    let dm = create_document_manager()?;
    dm.set_locale_chooser_strategy(locale_chooser(&locale_prefs, "en"));
    let node = reset_functional_node(&dm)?;
    let session = node.get_session()?;
    let converter = TranslationConverter::new(Arc::clone(&dm.0));
    Ok(Fixture {
        locale_prefs,
        dm,
        node,
        session,
        converter,
    })
}

/// Also test batch functionality. The other tests don't cover batching.
#[test]
fn testTranslateAttribute() -> TestResult {
    let mut t = set_up()?;
    t.converter = TranslationConverter::with_batch_size(Arc::clone(&t.dm.0), 1);
    let class = COMMENT;
    let field = "text";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property(field, &Value::from("Lorem ipsum..."), None)?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    let comment = t.node.add_node("convert2", None)?;
    comment.set_property(field, &Value::from("Lorem ipsum..."), None)?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    t.session.save()?;
    assert!(t.converter.convert(class, &["en".to_owned()], &[], None)?);
    t.session.save()?;
    assert!(t.converter.convert(class, &["en".to_owned()], &[], None)?);
    t.session.save()?;
    assert!(!t.converter.convert(class, &["en".to_owned()], &[], None)?);
    t.session.save()?;
    assert!(comment.has_property(&property_name_for_locale("en", field))?);
    assert!(!comment.has_property(field)?);
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    t.dm.clear()?;
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    Ok(())
}

/// Test when a document already had translated fields.
#[test]
fn testPartialTranslateAttribute() -> TestResult {
    let mut t = set_up()?;
    let article = new(ARTICLE, &[])?;
    article.assign("id", "/functional/convert")?;
    article.assign("topic", "Some interesting subject")?;
    article.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let class = ARTICLE;
    let field = "nullable";
    let comment = t.node.get_node("convert")?;
    comment.set_property(field, &Value::from("Move to translated"), None)?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(class, &["en".to_owned()], &[field.to_owned()], None)?
    );
    t.session.save()?;
    t.dm.clear()?;
    assert!(comment.has_property(&property_name_for_locale("en", field))?);
    assert!(!comment.has_property(field)?);
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to translated", article.read("nullable")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    t.dm.clear()?;
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to translated", article.read("nullable")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    Ok(())
}

/// To demonstrate what happens when the fields parameter is omitted.
#[test]
fn testPartialTranslateAttributeErase() -> TestResult {
    let mut t = set_up()?;
    let article = new(ARTICLE, &[])?;
    article.assign("id", "/functional/convert")?;
    article.assign("topic", "Some interesting subject")?;
    article.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let class = ARTICLE;
    let field = "nullable";
    let comment = t.node.get_node("convert")?;
    comment.set_property(field, &Value::from("Move to translated"), None)?;
    t.session.save()?;
    assert!(!t.converter.convert(class, &["en".to_owned()], &[], None)?);
    t.session.save()?;
    t.dm.clear()?;
    assert!(comment.has_property(&property_name_for_locale("en", field))?);
    assert!(!comment.has_property(field)?);
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to translated", article.read("nullable")?);
    assert!(article.invoke("getText", &[])?.is_null());
    // we lost this because we did not specify to only convert $field
    t.dm.clear()?;
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to translated", article.read("nullable")?);
    assert!(article.invoke("getText", &[])?.is_null());
    Ok(())
}

#[test]
fn testTranslateChild() -> TestResult {
    let mut t = set_up()?;
    let class = CHILD_TRANSLATION_COMMENT;
    let parent_class = COMMENT;
    let field = "text";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property(field, &Value::from("Lorem ipsum..."), None)?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    comment.set_property("phpcr:classparents", &list([parent_class]), None)?;
    t.session.save()?;
    assert!(!t.converter.convert(class, &["en".to_owned()], &[], None)?);
    t.session.save()?;
    assert!(comment.has_node("phpcr_locale:en")?);
    assert!(comment.get_node("phpcr_locale:en")?.has_property(field)?);
    assert!(!comment.has_property(field)?);
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    t.dm.clear()?;
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    Ok(())
}

#[test]
fn testTranslateAttributeToChild() -> TestResult {
    let mut t = set_up()?;
    let class = CHILD_TRANSLATION_COMMENT;
    let parent_class = COMMENT;
    let field = "text";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property(
        &property_name_for_locale("en", field),
        &Value::from("Lorem ipsum..."),
        None,
    )?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    comment.set_property("phpcr:classparents", &Value::from(parent_class), None)?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(class, &["en".to_owned()], &[], Some("attribute"))?
    );
    t.session.save()?;
    assert!(comment.has_node("phpcr_locale:en")?);
    assert!(comment.get_node("phpcr_locale:en")?.has_property(field)?);
    assert!(!comment.has_property(&property_name_for_locale("en", field))?);
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    t.dm.clear()?;
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.invoke("getText", &[])?);
    Ok(())
}

#[test]
fn testUntranslateAttribute() -> TestResult {
    let mut t = set_up()?;
    let class = BLOG_COMMENT;
    let field = "title";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property(
        &property_name_for_locale("en", field),
        &Value::from("Lorem ipsum..."),
        None,
    )?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    t.session.save()?;
    assert!(!t.converter.convert(
        class,
        &["en".to_owned()],
        &[field.to_owned()],
        Some("attribute")
    )?);
    t.session.save()?;
    assert!(comment.has_property(field)?);
    assert!(!comment.has_property(&property_name_for_locale("en", field))?);
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.read("title")?);
    t.dm.clear()?;
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.read("title")?);
    Ok(())
}

/// Just make one field of a document untranslated again.
#[test]
fn testPartialUntranslateAttribute() -> TestResult {
    let mut t = set_up()?;
    let article = new(ARTICLE, &[])?;
    article.assign("id", "/functional/convert")?;
    article.assign("topic", "Some interesting subject")?;
    article.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let class = ARTICLE;
    let field = "author";
    let comment = t.node.get_node("convert")?;
    comment.set_property(
        &property_name_for_locale("en", field),
        &Value::from("Move to untranslated"),
        None,
    )?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(class, &["en".to_owned()], &[field.to_owned()], None)?
    );
    t.session.save()?;
    t.dm.clear()?;
    t.dm = create_document_manager()?;
    t.dm.set_locale_chooser_strategy(locale_chooser(&t.locale_prefs, "en"));
    assert!(comment.has_property(field)?);
    assert!(!comment.has_property(&property_name_for_locale("en", field))?);
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to untranslated", article.read("author")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    t.dm.clear()?;
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to untranslated", article.read("author")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    Ok(())
}

#[test]
fn testUntranslateChild() -> TestResult {
    let mut t = set_up()?;
    let class = BLOG_COMMENT;
    let field = "title";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    let translation = comment.add_node("phpcr_locale:en", None)?;
    translation.set_property(field, &Value::from("Lorem ipsum..."), None)?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(class, &[], &[field.to_owned()], Some("child"))?
    );
    t.session.save()?;
    assert!(comment.has_property(field)?);
    assert!(!comment.has_node("phpcr_locale:en")?);
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.read("title")?);
    t.dm.clear()?;
    let comment_doc = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &comment_doc);
    assert_equals("Lorem ipsum...", comment_doc.read("title")?);
    Ok(())
}

/// Just make one field of a document untranslated again.
#[test]
fn testPartialUntranslateChild() -> TestResult {
    let mut t = set_up()?;
    let article = new(CHILD_TRANSLATION_ARTICLE, &[])?;
    article.assign("id", "/functional/convert")?;
    article.assign("topic", "Some interesting subject")?;
    article.invoke("setText", &[Value::from("Lorem ipsum...")])?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let class = CHILD_TRANSLATION_ARTICLE;
    let field = "author";
    let node = t.node.get_node("convert")?;
    node.get_node("phpcr_locale:en")?.set_property(
        field,
        &Value::from("Move to untranslated"),
        None,
    )?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(class, &["en".to_owned()], &[field.to_owned()], None)?
    );
    t.session.save()?;
    t.dm.clear()?;
    t.dm = create_document_manager()?;
    t.dm.set_locale_chooser_strategy(locale_chooser(&t.locale_prefs, "en"));
    assert!(node.has_property(field)?);
    assert!(node.has_node("phpcr_locale:en")?);
    assert!(!node.get_node("phpcr_locale:en")?.has_property(field)?);
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to untranslated", article.read("author")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    t.dm.clear()?;
    let article = t.dm.find(None, "/functional/convert")?;
    assert_instance_of(class, &article);
    assert_equals("Move to untranslated", article.read("author")?);
    assert_equals("Lorem ipsum...", article.invoke("getText", &[])?);
    Ok(())
}

/// Pass parent document and check message.
#[test]
fn testTranslateStrict() -> TestResult {
    let mut t = set_up()?;
    t.converter = TranslationConverter::new(Arc::clone(&t.dm.0));
    let class = CHILD_TRANSLATION_COMMENT;
    let parent_class = COMMENT;
    let field = "text";
    let comment = t.node.add_node("convert", None)?;
    comment.set_property(field, &Value::from("Lorem ipsum..."), None)?;
    comment.set_property("phpcr:class", &Value::from(class), None)?;
    comment.set_property("phpcr:classparents", &list([parent_class]), None)?;
    t.session.save()?;
    assert!(
        !t.converter
            .convert(parent_class, &["en".to_owned()], &[], None)?
    );
    let notices = t.converter.get_last_notices();
    assert_eq!(notices.len(), 1);
    assert!(notices.contains_key("/functional/convert"));
    assert!(!t.session.has_pending_changes()?);
    Ok(())
}

#[test]
fn testUntranslateMissingPrevious() -> TestResult {
    let mut t = set_up()?;
    let class = BLOG_COMMENT;
    expect_exception(
        INVALID_ARGUMENT_EXCEPTION,
        Some("To untranslate a document, you need to specify the previous translation strategy"),
        || {
            t.converter.convert(class, &["en".to_owned()], &[], None)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testUntranslateMissingFields() -> TestResult {
    let mut t = set_up()?;
    let class = BLOG_COMMENT;
    expect_exception(
        INVALID_ARGUMENT_EXCEPTION,
        Some("need to specify the fields that where previously translated"),
        || {
            t.converter.convert(class, &[], &[], Some("attribute"))?;
            Ok(())
        },
    )?;
    Ok(())
}

/// Converting to translated without specifying locales.
#[test]
fn testMissingLocales() -> TestResult {
    let mut t = set_up()?;
    t.converter = TranslationConverter::with_batch_size(Arc::clone(&t.dm.0), 1);
    let class = COMMENT;
    expect_exception(
        INVALID_ARGUMENT_EXCEPTION,
        Some("locales must be specified"),
        || {
            t.converter.convert(class, &[], &[], None)?;
            Ok(())
        },
    )?;
    Ok(())
}
