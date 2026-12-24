//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/TargetDocumentTest.php

use crate::support::prelude::*;

const REF_TYPE1_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefType1TestObj";
const REF_TYPE2_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefType2TestObj";
const REFERENCE_MANY_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferenceManyObj";
const REFERENCE_ONE_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferenceOneObj";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture { dm })
}

#[test]
fn testReferenceManyDifferentTargetDocuments() -> TestResult {
    let t = set_up()?;
    let ref1 = new(REF_TYPE1_TEST_OBJ, &[])?;
    ref1.assign("id", "/functional/ref1")?;
    ref1.assign("name", "Ref1")?;
    let ref2 = new(REF_TYPE2_TEST_OBJ, &[])?;
    ref2.assign("id", "/functional/ref2")?;
    ref2.assign("name", "Ref2")?;
    let referer = new(REFERENCE_MANY_OBJ, &[])?;
    referer.assign("id", "/functional/referer")?;
    referer.assign("name", "Referer")?;
    referer.push("references", &ref1)?;
    referer.push("references", &ref2)?;
    t.dm.persist(&referer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referer = t.dm.find(REFERENCE_MANY_OBJ, "/functional/referer")?;
    assert_equals("Referer", referer.read("name")?);
    assert_count(2, referer.read("references")?)?;
    assert_instance_of(REF_TYPE1_TEST_OBJ, referer.read("references")?.at(0)?);
    assert_instance_of(REF_TYPE2_TEST_OBJ, referer.read("references")?.at(1)?);
    Ok(())
}

#[test]
fn testReferenceOneDifferentTargetDocuments() -> TestResult {
    let t = set_up()?;
    let ref1 = new(REF_TYPE1_TEST_OBJ, &[])?;
    ref1.assign("id", "/functional/ref1")?;
    ref1.assign("name", "Ref1")?;
    let ref2 = new(REF_TYPE2_TEST_OBJ, &[])?;
    ref2.assign("id", "/functional/ref2")?;
    ref2.assign("name", "Ref2")?;
    t.dm.persist(&ref1)?;
    t.dm.persist(&ref2)?;
    let referer1 = new(REFERENCE_ONE_OBJ, &[])?;
    referer1.assign("id", "/functional/referer1")?;
    referer1.assign("reference", &ref1)?;
    t.dm.persist(&referer1)?;
    let referer2 = new(REFERENCE_ONE_OBJ, &[])?;
    referer2.assign("id", "/functional/referer2")?;
    referer2.assign("reference", &ref2)?;
    t.dm.persist(&referer2)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referer = t.dm.find(REFERENCE_ONE_OBJ, "/functional/referer1")?;
    assert_instance_of(REF_TYPE1_TEST_OBJ, referer.read("reference")?);
    let referer = t.dm.find(REFERENCE_ONE_OBJ, "/functional/referer2")?;
    assert_instance_of(REF_TYPE2_TEST_OBJ, referer.read("reference")?);
    Ok(())
}
