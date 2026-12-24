//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/CascadeRemoveTest.php

use php2rs_doctrine_phpcr_odm::mapping::class_metadata::CASCADE_REMOVE;

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_GROUP: &str = "Doctrine\\Tests\\Models\\CMS\\CmsGroup";
const CMS_ARTICLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticle";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let class = dm.get_class_metadata(CMS_USER)?;
    set_mapping(&class, "groups", "cascade", CASCADE_REMOVE);
    let class = dm.get_class_metadata(CMS_USER)?;
    set_mapping(&class, "articlesReferrers", "cascade", CASCADE_REMOVE);
    let class = dm.get_class_metadata(CMS_GROUP)?;
    set_mapping(&class, "users", "cascade", CASCADE_REMOVE);
    let class = dm.get_class_metadata(CMS_ARTICLE)?;
    set_mapping(&class, "user", "cascade", CASCADE_REMOVE);
    Ok(Fixture { dm })
}

#[test]
fn testCascadeRemoveBidirectionalFromOwningSide() -> TestResult {
    let t = set_up()?;
    wrap_remove(&t, |user, _| t.dm.remove(user))?;
    Ok(())
}

#[test]
fn testCascadeRemoveFromInverseSide() -> TestResult {
    let t = set_up()?;
    wrap_remove(&t, |_, group1| t.dm.remove(group1))?;
    Ok(())
}

#[test]
fn testCascadeRemoveSingleDocument() -> TestResult {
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
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.remove(&article)?;
    t.dm.flush()?;
    assert!(!t.dm.contains(&user)?);
    assert!(!t.dm.contains(&article)?);
    Ok(())
}

#[test]
fn testCascadeRemoveReferrer() -> TestResult {
    let t = set_up()?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.flush()?;
    Ok(())
}

fn wrap_remove(t: &Fixture, closure: impl FnOnce(&Value, &Value) -> TestResult) -> TestResult {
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
    t.dm.persist(&group1)?;
    t.dm.persist(&group2)?;
    t.dm.flush()?;
    assert!(t.dm.contains(&user)?);
    assert!(t.dm.contains(&group1)?);
    assert!(t.dm.contains(&group2)?);
    closure(&user, &group1)?;
    t.dm.flush()?;
    assert!(!t.dm.contains(&user)?);
    assert!(!t.dm.contains(&group1)?);
    assert!(!t.dm.contains(&group2)?);
    Ok(())
}
