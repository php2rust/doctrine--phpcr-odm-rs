//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/CascadePersistTest.php

use php2rs_doctrine_phpcr_odm::mapping::class_metadata::CASCADE_PERSIST;

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_GROUP: &str = "Doctrine\\Tests\\Models\\CMS\\CmsGroup";
const CMS_ARTICLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticle";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const CMS_ARTICLE_PERSON: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticlePerson";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let class = dm.get_class_metadata(CMS_USER)?;
    set_mapping(&class, "groups", "cascade", CASCADE_PERSIST);
    let class = dm.get_class_metadata(CMS_GROUP)?;
    set_mapping(&class, "users", "cascade", CASCADE_PERSIST);
    let class = dm.get_class_metadata(CMS_ARTICLE)?;
    set_mapping(&class, "user", "cascade", CASCADE_PERSIST);
    Ok(Fixture { dm })
}

#[test]
fn testCascadePersistCollection() -> TestResult {
    let t = set_up()?;
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "Test!")?;
    group1.assign("id", "/functional/group1")?;
    let group2 = new(CMS_GROUP, &[])?;
    group2.assign("name", "Test!")?;
    group2.assign("id", "/functional/group2")?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    user.invoke("addGroup", slice::from_ref(&group2))?;
    t.dm.persist(&user)?;
    assert!(t.dm.contains(&group1)?);
    assert!(t.dm.contains(&group2)?);
    t.dm.flush()?;
    t.dm.clear()?;
    let p_user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_count(2, p_user.read("groups")?)?;
    Ok(())
}

#[test]
fn testCascadePersistForManagedDocument() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "Test!")?;
    group1.assign("id", "/functional/group1")?;
    let group2 = new(CMS_GROUP, &[])?;
    group2.assign("name", "Test!")?;
    group2.assign("id", "/functional/group2")?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    user.invoke("addGroup", slice::from_ref(&group2))?;
    t.dm.persist(&user)?;
    assert!(t.dm.contains(&group1)?);
    assert!(t.dm.contains(&group2)?);
    t.dm.flush()?;
    t.dm.clear()?;
    let p_user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_count(2, p_user.read("groups")?)?;
    Ok(())
}

#[test]
fn testCascadePersistSingleDocument() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("user", &user)?;
    article.assign("id", "/functional/article")?;
    t.dm.persist(&article)?;
    assert!(t.dm.contains(&user)?);
    t.dm.flush()?;
    t.dm.clear()?;
    let article = t.dm.find(CMS_ARTICLE, &text(&article.read("id")?))?;
    assert_equals(
        user.read("id")?,
        article.read("user")?.invoke("getId", &[])?,
    );
    Ok(())
}

#[test]
fn testCascadeManagedDocumentCollectionDuringFlush() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "Test!")?;
    group1.assign("id", "/functional/group1")?;
    let group2 = new(CMS_GROUP, &[])?;
    group2.assign("name", "Test!")?;
    group2.assign("id", "/functional/group2")?;
    let user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    user.invoke("addGroup", slice::from_ref(&group2))?;
    assert!(!t.dm.contains(&group1)?);
    assert!(!t.dm.contains(&group2)?);
    t.dm.flush()?;
    t.dm.clear()?;
    let p_user = t.dm.find(CMS_USER, &text(&user.read("id")?))?;
    assert_count(2, p_user.read("groups")?)?;
    Ok(())
}

#[test]
fn testCascadeManagedDocumentReferenceDuringFlush() -> TestResult {
    let t = set_up()?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("id", "/functional/article")?;
    t.dm.persist(&article)?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    article.assign("user", &user)?;
    assert!(!t.dm.contains(&user)?);
    t.dm.flush()?;
    t.dm.clear()?;
    let article = t.dm.find(CMS_ARTICLE, &text(&article.read("id")?))?;
    assert_equals(
        user.read("id")?,
        article.read("user")?.invoke("getId", &[])?,
    );
    Ok(())
}

#[test]
fn testCascadeManagedDocumentReferrerDuringFlush() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "dbu")?;
    user.assign("name", "David")?;
    t.dm.persist(&user)?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("id", "/functional/article_referrer")?;
    user.read("articlesReferrers")?
        .invoke("add", slice::from_ref(&article))?;
    assert!(!t.dm.contains(&article)?);
    t.dm.flush()?;
    assert_equals(&user, article.read("user")?);
    t.dm.clear()?;
    let user = t.dm.find(CMS_USER, "/functional/dbu")?;
    assert!(!user.is_null());
    assert!(user.read("articlesReferrers")?.is_truthy());
    let saved_article = user.read("articlesReferrers")?.invoke("first", &[])?;
    assert_instance_of(CMS_ARTICLE, &saved_article);
    assert_equals(article.read("id")?, saved_article.read("id")?);
    saved_article.assign("user", Value::Null)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let removed_article = user.read("articlesReferrers")?.invoke("first", &[])?;
    assert!(removed_article.read("user")?.is_null());
    Ok(())
}

/// Almost the same as testCascadeManagedDocumentReferrerDuringFlush but
/// using a plain array instead of an ArrayCollection to be sure sloppy
/// initialization by a user does not lead to issues.
#[test]
fn testCascadeManagedDocumentReferrerDuringFlushArray() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "dbu")?;
    user.assign("name", "David")?;
    t.dm.persist(&user)?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("id", "/functional/article_referrer")?;
    user.assign("articlesReferrers", list([article.clone()]))?;
    t.dm.flush()?;
    assert_equals(&user, article.read("user")?);
    t.dm.clear()?;
    let user = t.dm.find(CMS_USER, "/functional/dbu")?;
    assert!(!user.is_null());
    assert!(user.read("articlesReferrers")?.is_truthy());
    let saved_article = user.read("articlesReferrers")?.invoke("first", &[])?;
    assert_instance_of(CMS_ARTICLE, &saved_article);
    assert_equals(article.read("id")?, saved_article.read("id")?);
    Ok(())
}

#[test]
fn testCascadeReferenceArray() -> TestResult {
    let t = set_up()?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("id", "/functional/article")?;
    article.assign("user", Value::Array(PhpArray::new()))?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some(
            "Referenced document is not stored correctly in a reference-one property. Do not use array notation",
        ),
        || {
            t.dm.persist(&article)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCascadeReferenceNoObject() -> TestResult {
    let t = set_up()?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("text", "foo")?;
    article.assign("topic", "bar")?;
    article.assign("id", "/functional/article")?;
    article.assign("user", "This is not an object")?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some(
            "A reference field may only contain mapped documents, found <string> in field \"user\" of \"Doctrine\\Tests\\Models\\CMS\\CmsArticle",
        ),
        || {
            t.dm.persist(&article)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCascadeReferenceManyNoArray() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "foo")?;
    user.assign("username", "bar")?;
    user.assign("id", "/functional/user")?;
    // Upstream gives the test case itself: an object that is no collection.
    user.assign("groups", std_class())?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some(
            "Referenced documents are not stored correctly in a reference-many property. Use array notation or a (ReferenceMany)Collection",
        ),
        || {
            t.dm.persist(&user)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCascadeReferenceManyNoObject() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "foo")?;
    user.assign("username", "bar")?;
    user.assign("id", "/functional/user")?;
    user.assign("groups", list(["this is a bad idea"]))?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some(
            "A reference field may only contain mapped documents, found <string> in field \"groups\" of \"Doctrine\\Tests\\Models\\CMS\\CmsUser",
        ),
        || {
            t.dm.persist(&user)?;
            Ok(())
        },
    )?;
    Ok(())
}

/// Test Referrers ManyToMany cascade Flush.
#[test]
fn testCascadeManagedDocumentReferrerMtoMDuringFlush() -> TestResult {
    let t = set_up()?;
    let article1 = new(CMS_ARTICLE, &[])?;
    article1.assign("text", "foo")?;
    article1.assign("topic", "bar")?;
    article1.assign("id", "/functional/article_m2m_referrer_1")?;
    t.dm.persist(&article1)?;
    let article2 = new(CMS_ARTICLE, &[])?;
    article2.assign("text", "foo2")?;
    article2.assign("topic", "bar2")?;
    article2.assign("id", "/functional/article_m2m_referrer_2")?;
    t.dm.persist(&article2)?;
    let superman = new(CMS_ARTICLE_PERSON, &[])?;
    superman.assign("name", "superman")?;
    t.dm.persist(&superman)?;
    article1.invoke("addPerson", slice::from_ref(&superman))?;
    t.dm.flush()?;
    t.dm.refresh(&superman)?;
    assert_equals(
        &superman,
        article1.invoke("getPersons", &[])?.invoke("first", &[])?,
    );
    // we want to attach article2 to superman
    // in the form of edition, we will submit article1 and article2 at the same time
    superman
        .invoke("getArticlesReferrers", &[])?
        .invoke("add", slice::from_ref(&article1))?;
    superman
        .invoke("getArticlesReferrers", &[])?
        .invoke("add", slice::from_ref(&article2))?;
    t.dm.flush()?;
    t.dm.refresh(&superman)?;
    assert_count(1, article1.invoke("getPersons", &[])?)?;
    assert_count(2, superman.invoke("getArticlesReferrers", &[])?)?;
    t.dm.clear()?;
    Ok(())
}
