//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Translation/TranslationHierarchyTest.php

use crate::support::prelude::*;

const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";
const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";
const PARENT_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Translation\\ParentObj";
const CHILD_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Translation\\ChildObj";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = ARTICLE;
    let dm = create_document_manager()?;
    dm.set_locale_chooser_strategy(locale_chooser(
        &map([("en", list(["fr"])), ("fr", list(["en"]))]),
        "en",
    ));
    let node = reset_functional_node(&dm)?;
    let user = node.add_node("thename", None)?;
    user.set_property(
        "phpcr:class",
        &Value::from(r#type),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:fr-topic",
        &Value::from("french"),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:fr-text",
        &Value::from("french text"),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:frnullfields",
        &list(["nullable"]),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:en-topic",
        &Value::from("english"),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:en-text",
        &Value::from("english text"),
        Some(PropertyType::STRING),
    )?;
    user.set_property(
        "phpcr_locale:ennullfields",
        &list(["nullable"]),
        Some(PropertyType::STRING),
    )?;
    dm.get_phpcr_session().save()?;
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testFind() -> TestResult {
    let t = set_up()?;
    let doc = t.dm.find(t.r#type, "/functional/thename")?;
    assert_instance_of(t.r#type, &doc);
    assert_equals("/functional/thename", doc.read("id")?);
    assert_equals("thename", doc.read("nodename")?);
    assert!(!doc.read("parent")?.is_null());
    assert_equals("/functional", doc.read("parent")?.invoke("getId", &[])?);
    Ok(())
}

#[test]
fn testBindTranslation() -> TestResult {
    let t = set_up()?;
    let parent = t.dm.find(t.r#type, "/functional/thename")?;
    let child = new(ARTICLE, &[])?;
    child.assign("parent", &parent)?;
    child.assign("id", "/functional/thename/child")?;
    child.assign("author", "John Doe")?;
    child.assign("topic", "Some interesting subject")?;
    child.assign("text", "Lorem ipsum...")?;
    t.dm.persist(&child)?;
    t.dm.bind_translation(&child, "fr")?;
    t.dm.flush()?;
    assert!(t.node.get_node("thename")?.has_node("child")?);
    assert_equals("/functional/thename/child", child.read("id")?);
    t.dm.clear()?;
    let child =
        t.dm.find_translation(t.r#type, "/functional/thename/child", "fr", true)?;
    assert_equals("fr", child.read("locale")?);
    Ok(())
}

#[test]
fn testFindTranslationPropagateLocale() -> TestResult {
    let t = set_up()?;
    let child = new(ARTICLE, &[])?;
    child.assign("id", "/functional/thename/child")?;
    child.assign("author", "John Doe")?;
    child.assign("text", "Lorem ipsum...")?;
    child.assign("topic", "Interesting Topic")?;
    t.dm.persist(&child)?;
    t.dm.bind_translation(&child, "en")?;
    child.assign("topic", "Sujet interessant")?;
    t.dm.bind_translation(&child, "fr")?;
    let related = new(ARTICLE, &[])?;
    related.assign("id", "/functional/thename/related")?;
    related.assign("author", "John Doe")?;
    related.assign("text", "Lorem ipsum...")?;
    related.assign("topic", "Interesting Topic")?;
    t.dm.persist(&related)?;
    t.dm.bind_translation(&related, "en")?;
    related.assign("topic", "Sujet interessant")?;
    t.dm.bind_translation(&related, "fr")?;
    child.push("relatedArticles", &related)?;
    t.dm.flush()?;
    t.dm.clear()?;
    // we find document "thename" with a specific locale. the child proxy
    // object must be the same locale
    let doc =
        t.dm.find_translation(t.r#type, "/functional/thename", "fr", true)?;
    assert_instance_of(PROXY, doc.read("child")?);
    assert_instance_of(ARTICLE, doc.read("child")?);
    assert_equals("fr", doc.read("locale")?);
    assert_equals("fr", doc.read("child")?.read("locale")?);
    assert_equals(
        "fr",
        doc.read("child")?
            .read("relatedArticles")?
            .at(0)?
            .read("locale")?,
    );
    assert_equals("Sujet interessant", doc.read("child")?.read("topic")?);
    t.dm.clear()?;
    let doc =
        t.dm.find_translation(t.r#type, "/functional/thename", "en", true)?;
    assert_instance_of(PROXY, doc.read("child")?);
    assert_instance_of(ARTICLE, doc.read("child")?);
    assert_equals("en", doc.read("locale")?);
    assert_equals("en", doc.read("child")?.read("locale")?);
    assert_equals("Interesting Topic", doc.read("child")?.read("topic")?);
    t.dm.remove_translation(&doc.read("child")?.read("relatedArticles")?.at(0)?, "en")?;
    t.dm.remove_translation(&doc, "en")?;
    t.dm.flush()?;
    t.dm.clear()?;
    // if we remove the english translation from the doc and the related, loading the child
    // should give the doc and the related in french
    let child =
        t.dm.find_translation(t.r#type, "/functional/thename/child", "en", true)?;
    assert_instance_of(PROXY, child.read("parent")?);
    assert_instance_of(ARTICLE, child.read("parent")?);
    assert_equals("en", child.read("locale")?);
    assert_equals("fr", child.read("parent")?.read("locale")?);
    assert_equals("french", child.read("parent")?.read("topic")?);
    assert_equals("fr", child.read("relatedArticles")?.at(0)?.read("locale")?);
    Ok(())
}

#[test]
fn testBindTranslationLocale() -> TestResult {
    let t = set_up()?;
    let child = new(ARTICLE, &[])?;
    child.assign("id", "/functional/thename/child")?;
    child.assign("author", "John Doe")?;
    child.assign("text", "Lorem ipsum...")?;
    child.assign("topic", "Interesting Topic")?;
    t.dm.persist(&child)?;
    t.dm.bind_translation(&child, "en")?;
    child.assign("topic", "Sujet interessant")?;
    t.dm.bind_translation(&child, "fr")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let doc =
        t.dm.find_translation(t.r#type, "/functional/thename", "fr", true)?;
    assert_instance_of(PROXY, doc.read("child")?);
    assert_instance_of(ARTICLE, doc.read("child")?);
    assert_equals("fr", doc.read("locale")?);
    assert_equals("fr", doc.read("child")?.read("locale")?);
    assert_equals("Sujet interessant", doc.read("child")?.read("topic")?);
    Ok(())
}

#[test]
fn testRefreshProxyUsesFallback() -> TestResult {
    let t = set_up()?;
    let parent = new(PARENT_OBJ, &[])?;
    parent.assign("id", "/functional/thename/child")?;
    t.dm.persist(&parent)?;
    let child = new(CHILD_OBJ, &[])?;
    child.assign("parent", &parent)?;
    child.assign("name", "c1")?;
    child.assign("text", "french")?;
    t.dm.persist(&child)?;
    t.dm.bind_translation(&child, "fr")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let doc =
        t.dm.find_translation(None, "/functional/thename/child", "fr", true)?;
    assert_equals("french", doc.read("children")?.at("c1")?.read("text")?);
    t.dm.clear()?;
    let doc = t.dm.find(None, "/functional/thename")?;
    assert_instance_of(PARENT_OBJ, doc.read("child")?);
    assert_equals(
        "french",
        doc.read("child")?
            .read("children")?
            .at("c1")?
            .read("text")?,
    );
    Ok(())
}
