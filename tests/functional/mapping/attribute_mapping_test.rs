//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Mapping/AttributeMappingTest.php

use php2rs_doctrine_phpcr_odm::mapping::class_metadata::{
    GENERATOR_TYPE_ASSIGNED, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_PARENT, GENERATOR_TYPE_REPOSITORY,
};

use crate::support::prelude::*;

const EXTENDING_CLASS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\ExtendingClass";
const SECOND_LEVEL: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\SecondLevel";
const SECOND_LEVEL_WITH_DUPLICATE: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\SecondLevelWithDuplicate";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const SECOND_LEVEL_WITH_DUPLICATE_OVERWRITE: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\SecondLevelWithDuplicateOverwrite";
const PARENT_ID_STRATEGY: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\ParentIdStrategy";
const AUTO_NAME_ID_STRATEGY: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\AutoNameIdStrategy";
const REPOSITORY_ID_STRATEGY: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\RepositoryIdStrategy";
const NS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture { dm })
}

#[test]
fn testAttributeInheritance() -> TestResult {
    let t = set_up()?;
    let extending = new(EXTENDING_CLASS, &[])?;
    extending.assign("id", "/functional/extending")?;
    extending.assign("text", "test text")?;
    t.dm.persist(&extending)?;
    t.dm.flush()?;
    assert_equals(1, extending.read("callback_run")?);
    assert_equals(1, extending.read("extending_run")?);
    Ok(())
}

#[test]
fn testSecondLevelInheritance() -> TestResult {
    let t = set_up()?;
    let second = new(SECOND_LEVEL, &[])?;
    second.assign("id", "/functional/second")?;
    t.dm.persist(&second)?;
    Ok(())
}

#[test]
fn testSecondLevelInheritanceWithDuplicate() -> TestResult {
    let t = set_up()?;
    let second = new(SECOND_LEVEL_WITH_DUPLICATE, &[])?;
    second.assign("id", "/functional/second")?;
    second.assign("text", "text test")?;
    expect_exception(MAPPING_EXCEPTION, None, || {
        t.dm.persist(&second)?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testSecondLevelOverwrite() -> TestResult {
    let t = set_up()?;
    let locale_prefs = map([("en", list(["en", "de"])), ("de", list(["de", "en"]))]);
    t.dm.set_locale_chooser_strategy(locale_chooser(&locale_prefs, "en"));
    let second_trans = new(SECOND_LEVEL_WITH_DUPLICATE_OVERWRITE, &[])?;
    second_trans.assign("id", "/functional/secondTrans")?;
    second_trans.assign("text", "deutsch")?;
    t.dm.persist(&second_trans)?;
    t.dm.bind_translation(&second_trans, "de")?;
    second_trans.assign("text", "english")?;
    t.dm.bind_translation(&second_trans, "en")?;
    t.dm.flush()?;
    let tmp_doc_de =
        t.dm.find_translation(None, "/functional/secondTrans", "de", true)?;
    assert_equals(tmp_doc_de.read("text")?, "deutsch");
    let tmp_doc_en =
        t.dm.find_translation(None, "/functional/secondTrans", "en", true)?;
    assert_equals(tmp_doc_en.read("text")?, "english");
    Ok(())
}

#[rstest]
#[case("ParentIdStrategy", GENERATOR_TYPE_PARENT, "parentId")]
#[case("ParentIdStrategyDifferentOrder", GENERATOR_TYPE_PARENT, "parentId2")]
#[case(
    "AutoNameIdStrategy",
    GENERATOR_TYPE_AUTO,
    "autoname as only has parent but not nodename"
)]
#[case("AssignedIdStrategy", GENERATOR_TYPE_ASSIGNED, "assigned")]
#[case("RepositoryIdStrategy", GENERATOR_TYPE_REPOSITORY, "repository")]
#[case("StandardCase", GENERATOR_TYPE_ASSIGNED, "standardcase")]
fn testIdStrategy(
    #[case] class: &str,
    #[case] r#type: i64,
    #[case] description: &str,
) -> TestResult {
    let t = set_up()?;
    let metadata = t.dm.get_class_metadata(&format!("{NS}\\{class}"))?;
    assert_eq!(metadata.info().id_generator, r#type, "{description}");
    Ok(())
}

#[rstest]
#[case("ParentIdNoParentStrategy")]
fn testInvalidId(#[case] class: &str) -> TestResult {
    let t = set_up()?;
    expect_exception(MAPPING_EXCEPTION, None, || {
        t.dm.get_class_metadata(&format!("{NS}\\{class}"))?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testPersistParentId() -> TestResult {
    let t = set_up()?;
    let doc = new(PARENT_ID_STRATEGY, &[])?;
    doc.assign("name", "parent-strategy")?;
    doc.assign("parent", t.dm.find(None, "/functional")?)?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert_instance_of(
        PARENT_ID_STRATEGY,
        t.dm.find(None, "/functional/parent-strategy")?,
    );
    Ok(())
}

#[test]
fn testPersistAutoNameId() -> TestResult {
    let t = set_up()?;
    let doc = new(AUTO_NAME_ID_STRATEGY, &[])?;
    doc.assign("parent", t.dm.find(None, "/functional")?)?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    let id = t.dm.get_unit_of_work().get_document_id(&object(&doc))?;
    t.dm.clear()?;
    assert_instance_of(AUTO_NAME_ID_STRATEGY, t.dm.find(None, &id)?);
    Ok(())
}

#[test]
fn testPersistRepository() -> TestResult {
    let t = set_up()?;
    let doc = new(REPOSITORY_ID_STRATEGY, &[])?;
    doc.assign("title", "repository strategy")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    let id = t.dm.get_unit_of_work().get_document_id(&object(&doc))?;
    t.dm.clear()?;
    assert_instance_of(REPOSITORY_ID_STRATEGY, t.dm.find(None, &id)?);
    Ok(())
}
