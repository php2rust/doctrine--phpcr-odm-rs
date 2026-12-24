//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/CascadeRefreshTest.php

use php2rs_doctrine_phpcr_odm::mapping::class_metadata::CASCADE_REFRESH;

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
    set_mapping(&class, "groups", "cascade", CASCADE_REFRESH);
    let class = dm.get_class_metadata(CMS_GROUP)?;
    set_mapping(&class, "users", "cascade", CASCADE_REFRESH);
    let class = dm.get_class_metadata(CMS_ARTICLE)?;
    set_mapping(&class, "user", "cascade", CASCADE_REFRESH);
    Ok(Fixture { dm })
}

#[test]
fn testCascadeRefresh() -> TestResult {
    let t = set_up()?;
    let group1 = new(CMS_GROUP, &[])?;
    group1.assign("name", "Test!")?;
    group1.assign("id", "/functional/group1")?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("name", "Benjamin")?;
    user.invoke("addGroup", slice::from_ref(&group1))?;
    t.dm.persist(&user)?;
    t.dm.persist(&group1)?;
    t.dm.flush()?;
    assert_count(1, user.read("groups")?)?;
    group1.assign("name", "Test2")?;
    user.assign("username", "beberlei2")?;
    t.dm.refresh(&user)?;
    assert_equals("beberlei", user.read("username")?);
    assert_equals("Test!", group1.read("name")?);
    Ok(())
}
