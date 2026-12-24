//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ReferenceTest.php

use crate::support::prelude::*;

const REF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefTestObj";
const REF_REF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefRefTestObj";
const REF_MANY_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefManyTestObj";
const REF_MANY_TEST_OBJ_PATH_STRATEGY: &str =
    "Doctrine\\Tests\\Models\\References\\RefManyTestObjPathStrategy";
const REF_MANY_TEST_OBJ_FOR_CASCADE: &str =
    "Doctrine\\Tests\\Models\\References\\RefManyTestObjForCascade";
const HARD_REF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\HardRefTestObj";
const REF_DIF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefDifTestObj";
const REF_MANY_WITH_PARENT_TEST_OBJ_FOR_CASCADE: &str =
    "Doctrine\\Tests\\Models\\References\\RefManyWithParentTestObjForCascade";
const REF_TEST_OBJ_BY_PATH: &str = "Doctrine\\Tests\\Models\\References\\RefTestObjByPath";
const REF_TEST_PRIVATE_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefTestPrivateObj";
const NON_REF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\NonRefTestObj";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";
const NODE_INTERFACE: &str = "PHPCR\\NodeInterface";
const WEAK_REF_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\WeakRefTestObj";
const REFERENTIAL_INTEGRITY_EXCEPTION: &str = "PHPCR\\ReferentialIntegrityException";
const REF_CASCADE_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefCascadeTestObj";
const REF_CASCADE_MANY_TEST_OBJ: &str =
    "Doctrine\\Tests\\Models\\References\\RefCascadeManyTestObj";
const REF_TYPE1_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefType1TestObj";
const REF_TYPE2_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\RefType2TestObj";
const PARENT_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\ParentTestObj";
const REFERENCE_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferenceTestObj";
const REFERENCE_REF_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferenceRefTestObj";

struct Fixture {
    referrer_type: &'static str,
    referenced_type: &'static str,
    referrer_many_type: &'static str,
    referrer_many_type_path_strategy: &'static str,
    referrer_many_for_cascade_type: &'static str,
    hard_referrer_type: &'static str,
    referrer_dif_type: &'static str,
    referrer_many_with_parent_for_cascade_type: &'static str,
    dm: Dm,
    session: Arc<dyn SessionInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let referrer_type = REF_TEST_OBJ;
    let referenced_type = REF_REF_TEST_OBJ;
    let referrer_many_type = REF_MANY_TEST_OBJ;
    let referrer_many_type_path_strategy = REF_MANY_TEST_OBJ_PATH_STRATEGY;
    let referrer_many_for_cascade_type = REF_MANY_TEST_OBJ_FOR_CASCADE;
    let hard_referrer_type = HARD_REF_TEST_OBJ;
    let referrer_dif_type = REF_DIF_TEST_OBJ;
    let referrer_many_with_parent_for_cascade_type = REF_MANY_WITH_PARENT_TEST_OBJ_FOR_CASCADE;
    let dm = create_document_manager()?;
    let session = dm.get_phpcr_session();
    reset_functional_node(&dm)?;
    Ok(Fixture {
        referrer_type,
        referenced_type,
        referrer_many_type,
        referrer_many_type_path_strategy,
        referrer_many_for_cascade_type,
        hard_referrer_type,
        referrer_dif_type,
        referrer_many_with_parent_for_cascade_type,
        dm,
        session,
    })
}

#[test]
fn testCreate() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    let ref_ref_test_node = t.session.get_node("/functional/refRefTestObj", -1)?;
    assert_equals(
        "referenced",
        one_or_many(ref_ref_test_node.get_property("name")?.get_string()?),
    );
    let ref_test_node = t.session.get_node("/functional/refTestObj", -1)?;
    assert!(ref_test_node.has_property("myReference")?);
    assert_equals(
        ref_ref_test_node.get_identifier()?,
        one_or_many(ref_test_node.get_property("myReference")?.get_string()?),
    );
    assert!(UUIDHelper::is_uuid(&text(&one_or_many(
        ref_test_node.get_property("myReference")?.get_string()?
    ))));
    Ok(())
}

#[test]
fn testFindByUUID() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_test_obj.assign("name", "referrer")?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let node = t.session.get_node(&text(&ref_test_obj.read("id")?), -1)?;
    let document = t.dm.find(t.referenced_type, &node.get_identifier()?)?;
    assert_instance_of(t.referenced_type, &document);
    let documents =
        t.dm.find_many(t.referenced_type, &[node.get_identifier()?])?;
    assert_instance_of(t.referenced_type, first(&documents)?);
    Ok(())
}

#[test]
fn testCreateByPath() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ_BY_PATH, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    let ref_ref_test_node = t.session.get_node("/functional/refRefTestObj", -1)?;
    assert_equals(
        one_or_many(ref_ref_test_node.get_property("name")?.get_string()?),
        "referenced",
    );
    let ref_test_node = t.session.get_node("/functional/refTestObj", -1)?;
    assert!(ref_test_node.has_property("reference")?);
    assert_equals(
        ref_test_node.get_property("reference")?.get_value()?,
        "/functional/refRefTestObj",
    );
    assert_equals(
        ref_ref_test_node.get_path()?,
        one_or_many(ref_test_node.get_property("reference")?.get_string()?),
    );
    Ok(())
}

#[test]
fn testCreatePrivate() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_PRIVATE_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.invoke("setReference", slice::from_ref(&ref_ref_test_obj))?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    let ref_ref_test_node = t.session.get_node("/functional/refRefTestObj", -1)?;
    assert_equals(
        one_or_many(ref_ref_test_node.get_property("name")?.get_string()?),
        "referenced",
    );
    let ref_test_node = t.session.get_node("/functional/refTestObj", -1)?;
    assert!(ref_test_node.has_property("reference")?);
    assert_equals(
        ref_ref_test_node.get_identifier()?,
        one_or_many(ref_test_node.get_property("reference")?.get_string()?),
    );
    let r#ref = t.dm.find(REF_TEST_PRIVATE_OBJ, "/functional/refTestObj")?;
    let refref = r#ref.invoke("getReference", &[])?;
    assert!(!refref.is_null());
    assert_equals("/functional/refRefTestObj", refref.read("id")?);
    Ok(())
}

#[test]
fn testReferenceNonReferenceable() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_PRIVATE_OBJ, &[])?;
    let ref_ref_test_obj = new(NON_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_test_obj.invoke("setReference", slice::from_ref(&ref_ref_test_obj))?;
    t.dm.persist(&ref_test_obj)?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some(
            "Referenced document Doctrine\\Tests\\Models\\References\\NonRefTestObj is not referenceable",
        ),
        || {
            t.dm.flush()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCreateManyNoArrayError() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_many_test_obj.assign("references", &ref_ref_test_obj)?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some("Referenced documents are not stored correctly in a reference-many property."),
        || {
            t.dm.persist(&ref_many_test_obj)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCreateOneArrayError() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", list([ref_ref_test_obj]))?;
    expect_exception(
        PHPCR_EXCEPTION,
        Some("Referenced document is not stored correctly in a reference-one property."),
        || {
            t.dm.persist(&ref_test_obj)?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testCreateWithoutRef() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .get_node("refTestObj")?
            .has_property("reference")?
    );
    Ok(())
}

#[test]
fn testCreateWithoutManyRef() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refManyTestObj")?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .get_node("refManyTestObj")?
            .has_property("myReferences")?
    );
    Ok(())
}

#[test]
fn testCreateAddRefLater() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .get_node("refTestObj")?
            .has_property("myReference")?
    );
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    referrer.assign("reference", new(REF_REF_TEST_OBJ, &[])?)?;
    referrer
        .read("reference")?
        .assign("id", "/functional/refRefTestObj")?;
    referrer.read("reference")?.assign("name", "referenced")?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_test_node = t.session.get_node("/functional/refTestObj", -1)?;
    let ref_ref_test_node = t
        .session
        .get_node("/functional", -1)?
        .get_node("refRefTestObj")?;
    assert!(ref_test_node.has_property("myReference")?);
    assert_equals(
        one_or_many(ref_test_node.get_property("myReference")?.get_string()?),
        ref_ref_test_node.get_identifier()?,
    );
    Ok(())
}

#[test]
fn testCreateAddManyRefLater() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .get_node("refManyTestObj")?
            .has_property("references")?
    );
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        referrer.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_node = t.session.get_node("/functional/refManyTestObj", -1)?;
    assert!(ref_many_node.has_property("myReferences")?);
    assert_count(
        max,
        one_or_many(ref_many_node.get_property("myReferences")?.get_string()?),
    )?;
    for (_, referenced) in entries(&nodes(
        ref_many_node.get_property("myReferences")?.get_node()?,
    ))? {
        assert!(node(&referenced).has_property("name")?);
    }
    Ok(())
}

#[test]
fn testUpdate() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    referrer
        .read("reference")?
        .invoke("setName", &[Value::from("referenced changed")])?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let found = t
        .session
        .get_node("/functional/refTestObj", -1)?
        .get_property_value("myReference", None)?;
    assert_instance_of(NODE_INTERFACE, &found);
    assert_equals(
        "referenced changed",
        node(&found).get_property_value("name", None)?,
    );
    Ok(())
}

#[test]
fn testUpdateMany() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, reference) in entries(&referrer.read("references")?)? {
        reference.assign("name", format!("new name {i}"))?;
        i += 1;
    }
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, found) in entries(&nodes(
        t.session
            .get_node("/functional/refManyTestObj", -1)?
            .get_property("myReferences")?
            .get_node()?,
    ))? {
        assert_equals(
            node(&found).get_property_value("name", None)?,
            format!("new name {i}"),
        );
        i += 1;
    }
    assert_equals(i, max);
    Ok(())
}

#[test]
fn testUpdateOneInMany() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let pos = 2;
    referrer
        .read("references")?
        .at(pos)?
        .assign("name", "new name")?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, found) in entries(&nodes(
        t.session
            .get_node("/functional/refManyTestObj", -1)?
            .get_property("myReferences")?
            .get_node()?,
    ))? {
        if i == pos {
            assert_equals(
                "new name",
                referrer.read("references")?.at(pos)?.read("name")?,
            );
        } else {
            assert_equals(
                format!("refRefTestObj{i}"),
                node(&found).get_property_value("name", None)?,
            );
        }
        i += 1;
    }
    assert_equals(max, i);
    Ok(())
}

#[test]
fn testRemoveReference() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_many_test_obj.push("references", &ref_ref_test_obj)?;
    assert_count(1, ref_many_test_obj.read("references")?)?;
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(1, ref_many_test_obj.read("references")?)?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    ref_many_test_obj.unset("references", 0)?;
    assert_count(0, ref_many_test_obj.read("references")?)?;
    assert!(!ref_many_test_obj.read("references")?.is_null());
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert!(!ref_many_test_obj.read("references")?.is_null());
    assert_count(0, ref_many_test_obj.read("references")?)?;
    Ok(())
}

#[test]
fn testRemoveMultipleReferences() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    let ref_ref_test_obj_a = new(REF_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj_b = new(REF_REF_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj_a.assign("id", "/functional/refRefTestObjA")?;
    ref_ref_test_obj_a.assign("name", "referencedA")?;
    ref_ref_test_obj_b.assign("id", "/functional/refRefTestObjB")?;
    ref_ref_test_obj_b.assign("name", "referencedB")?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_a)?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_b)?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    ref_many_test_obj.unset("references", 0)?;
    assert!(!ref_many_test_obj.read("references")?.is_null());
    assert_count(1, ref_many_test_obj.read("references")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(1, ref_many_test_obj.read("references")?)?;
    ref_many_test_obj.unset("references", 0)?;
    assert!(!ref_many_test_obj.read("references")?.is_null());
    assert_count(0, ref_many_test_obj.read("references")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert!(!ref_many_test_obj.read("references")?.is_null());
    assert_count(0, ref_many_test_obj.read("references")?)?;
    Ok(())
}

#[test]
fn testRemoveAllReferences() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    let ref_ref_test_obj_a = new(REF_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj_b = new(REF_REF_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj_a.assign("id", "/functional/refRefTestObjA")?;
    ref_ref_test_obj_a.assign("name", "referencedA")?;
    ref_ref_test_obj_b.assign("id", "/functional/refRefTestObjB")?;
    ref_ref_test_obj_b.assign("name", "referencedB")?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_a)?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_b)?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    ref_many_test_obj.unset("references", 0)?;
    ref_many_test_obj.unset("references", 1)?;
    assert_count(0, ref_many_test_obj.read("references")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(0, ref_many_test_obj.read("references")?)?;
    Ok(())
}

#[test]
fn testAddMultipleReferences() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    let ref_ref_test_obj_a = new(REF_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj_b = new(REF_REF_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj_a.assign("id", "/functional/refRefTestObjA")?;
    ref_ref_test_obj_a.assign("name", "referencedA")?;
    ref_ref_test_obj_b.assign("id", "/functional/refRefTestObjB")?;
    ref_ref_test_obj_b.assign("name", "referencedB")?;
    assert_count(0, ref_many_test_obj.read("references")?)?;
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(0, ref_many_test_obj.read("references")?)?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_a)?;
    assert_count(1, ref_many_test_obj.read("references")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(1, ref_many_test_obj.read("references")?)?;
    ref_many_test_obj.push("references", &ref_ref_test_obj_b)?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ref_many_test_obj = t.dm.find(None, "/functional/refTestObj")?;
    assert_count(2, ref_many_test_obj.read("references")?)?;
    Ok(())
}

#[test]
fn testRemoveReferrer() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test_referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(test_referrer.is_null());
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refTestObj")?
    );
    Ok(())
}

#[test]
fn testRemoveReferrerMany() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test_referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(test_referrer.is_null());
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refTestObj")?
    );
    let max = 5;
    for i in 0..max {
        assert!(
            t.session
                .get_node("/functional", -1)?
                .has_node(&format!("refRefTestObj{i}"))?
        );
        assert_equals(
            format!("refRefTestObj{i}"),
            t.session
                .get_node("/functional", -1)?
                .get_property_value(&format!("refRefTestObj{i}/name"), None)?,
        );
    }
    Ok(())
}

/// Remove referrer node, but change referenced node before.
#[test]
fn testRemoveReferrerChangeBefore() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    referrer
        .read("reference")?
        .invoke("setName", &[Value::from("referenced changed")])?;
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test_referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(test_referrer.is_null());
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refTestObj")?
    );
    assert_equals(
        "referenced changed",
        one_or_many(
            t.session
                .get_node("/functional/refRefTestObj", -1)?
                .get_property("name")?
                .get_string()?,
        ),
    );
    Ok(())
}

/// Remove referrer node, but change referenced nodes before.
#[test]
fn testRemoveReferrerManyChangeBefore() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, reference) in entries(&referrer.read("references")?)? {
        reference.assign("name", format!("new name {i}"))?;
        i += 1;
    }
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let test_referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(test_referrer.is_null());
    for i in 0..max {
        assert_equals(
            format!("new name {i}"),
            t.session
                .get_node(&format!("/functional/refRefTestObj{i}"), -1)?
                .get_property_value("name", None)?,
        );
    }
    Ok(())
}

#[test]
fn testDeleteByRef() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    t.dm.remove(&referrer.read("reference")?)?;
    referrer.assign("reference", Value::Null)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    assert!(
        !t.session
            .get_node("/functional/refTestObj", -1)?
            .has_property("reference")?
    );
    Ok(())
}

#[test]
fn testWeakReference() -> TestResult {
    let t = set_up()?;
    let weak_ref_test_obj = new(WEAK_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    weak_ref_test_obj.assign("id", "/functional/weakRefTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    weak_ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&weak_ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced = t.dm.find(t.referenced_type, "/functional/refRefTestObj")?;
    t.dm.remove(&referenced)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional/weakRefTestObj", -1)?
            .has_property("reference")?
    );
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    Ok(())
}

#[test]
fn testHardReferenceDelete() -> TestResult {
    let t = set_up()?;
    let hard_ref_test_obj = new(HARD_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    hard_ref_test_obj.assign("id", "/functional/hardRefTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    hard_ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&hard_ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced = t.dm.find(t.referenced_type, "/functional/refRefTestObj")?;
    expect_exception(REFERENTIAL_INTEGRITY_EXCEPTION, None, || {
        t.dm.remove(&referenced)?;
        t.dm.flush()?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testHardReferenceDeleteSuccess() -> TestResult {
    let t = set_up()?;
    let hard_ref_test_obj = new(HARD_REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    hard_ref_test_obj.assign("id", "/functional/hardRefTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    hard_ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&hard_ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.hard_referrer_type, "/functional/hardRefTestObj")?;
    let referenced = t.dm.find(t.referenced_type, "/functional/refRefTestObj")?;
    referrer.assign("reference", Value::Null)?;
    t.dm.remove(&referenced)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        !t.session
            .get_node("/functional/hardRefTestObj", -1)?
            .has_property("reference")?
    );
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    Ok(())
}

#[test]
fn testReferenceMany() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    assert_count(max, referrer.read("references")?)?;
    let refnode = t
        .session
        .get_node("/functional", -1)?
        .get_node("refManyTestObj")?;
    for (_, referenced) in entries(&nodes(refnode.get_property("myReferences")?.get_node()?))? {
        assert!(node(&referenced).has_property("name")?);
    }
    Ok(())
}

#[test]
fn testReferenceManyPath() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ_PATH_STRATEGY, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObjWP")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(
        t.referrer_many_type_path_strategy,
        "/functional/refManyTestObjWP",
    )?;
    referrer.read("references")?.invoke("refresh", &[])?;
    assert_count(max, referrer.read("references")?)?;
    let refnode = t
        .session
        .get_node("/functional", -1)?
        .get_node("refManyTestObjWP")?;
    for (_, referenced) in entries(&nodes(refnode.get_property("myReferences")?.get_node()?))? {
        assert!(node(&referenced).has_property("name")?);
    }
    Ok(())
}

#[test]
fn testNoReferenceInitOnFlush() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referencing = t.dm.find(REF_MANY_TEST_OBJ, "/functional/refManyTestObj")?;
    t.dm.flush()?;
    assert_same(
        false,
        referencing
            .read("references")?
            .invoke("isInitialized", &[])?,
    );
    Ok(())
}

#[test]
fn testDeleteOneInMany() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let pos = 2;
    t.dm.remove(&referrer.read("references")?.at(pos)?)?;
    referrer.put("references", pos, Value::Null)?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let mut names = Value::Array(PhpArray::new());
    for i in 0..max {
        if i != pos {
            push_to(&mut names, format!("refRefTestObj{i}"));
        }
    }
    assert_count(usize::try_from(max).unwrap() - 1, &names)?;
    let mut i = 0;
    for (_, found) in entries(&nodes(
        t.session
            .get_node("/functional", -1)?
            .get_node("refManyTestObj")?
            .get_property("myReferences")?
            .get_node()?,
    ))? {
        if i != pos {
            assert_contains(node(&found).get_property_value("name", None)?, &names)?;
        }
        i += 1;
    }
    assert_equals(max - 1, i);
    Ok(())
}

#[test]
fn testModificationAfterPersist() -> TestResult {
    let t = set_up()?;
    let referrer = new(REF_TEST_OBJ, &[])?;
    let referenced = new(REF_REF_TEST_OBJ, &[])?;
    referrer.assign("id", "/functional/refTestObj")?;
    referenced.assign("id", "/functional/refRefTestObj")?;
    t.dm.persist(&referrer)?;
    referrer.assign("reference", &referenced)?;
    referenced.assign("name", "Referenced")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(!referrer.read("reference")?.is_null());
    assert_equals("Referenced", referrer.read("reference")?.read("name")?);
    referrer.read("reference")?.assign("name", "Changed")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    assert!(!referrer.read("reference")?.is_null());
    assert_equals("Changed", referrer.read("reference")?.read("name")?);
    Ok(())
}

#[test]
fn testModificationManyAfterPersist() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, reference) in entries(&referrer.read("references")?)? {
        reference.assign("name", format!("new name {i}"))?;
        i += 1;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?;
    let mut i = 0;
    for (_, reference) in entries(&referrer.read("references")?)? {
        assert_equals(format!("new name {i}"), reference.read("name")?);
        i += 1;
    }
    Ok(())
}

#[test]
fn testCreateCascade() -> TestResult {
    let t = set_up()?;
    let referrer = new(REF_TEST_OBJ, &[])?;
    referrer.assign("id", "/functional/refTestObj")?;
    let ref_cascade_test_obj = new(REF_CASCADE_TEST_OBJ, &[])?;
    ref_cascade_test_obj.assign("id", "/functional/refCascadeTestObj")?;
    referrer.assign("reference", &ref_cascade_test_obj)?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "refRefTestObj")?;
    referrer
        .read("reference")?
        .assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&referrer)?;
    t.dm.flush()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refTestObj")?
    );
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refCascadeTestObj")?
    );
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refRefTestObj")?
    );
    assert!(
        t.session
            .get_node("/functional/refTestObj", -1)?
            .has_property("myReference")?
    );
    assert!(
        t.session
            .get_node("/functional/refCascadeTestObj", -1)?
            .has_property("reference")?
    );
    assert_equals(
        t.session
            .get_node("/functional/refCascadeTestObj", -1)?
            .get_identifier()?,
        one_or_many(
            t.session
                .get_node("/functional/refTestObj", -1)?
                .get_property("myReference")?
                .get_string()?,
        ),
    );
    assert_equals(
        t.session
            .get_node("/functional/refRefTestObj", -1)?
            .get_identifier()?,
        one_or_many(
            t.session
                .get_node("/functional/refCascadeTestObj", -1)?
                .get_property("reference")?
                .get_string()?,
        ),
    );
    Ok(())
}

#[test]
fn testCreateManyCascade() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj_for_cascade = new(REF_MANY_TEST_OBJ_FOR_CASCADE, &[])?;
    ref_many_test_obj_for_cascade.assign("id", "/functional/refManyTestObjForCascade")?;
    let max = 5;
    for i in 0..max {
        let new_ref_cascade_many_test_obj = new(REF_CASCADE_MANY_TEST_OBJ, &[])?;
        new_ref_cascade_many_test_obj
            .assign("id", format!("/functional/refCascadeManyTestObj{i}"))?;
        new_ref_cascade_many_test_obj.assign("name", format!("refCascadeManyTestObj{i}"))?;
        ref_many_test_obj_for_cascade.push("references", &new_ref_cascade_many_test_obj)?;
    }
    let mut j = 0;
    for (_, reference) in entries(&ref_many_test_obj_for_cascade.read("references")?)? {
        for i in 0..max {
            let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
            new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{j}{i}"))?;
            new_ref_ref_test_obj.assign("name", format!("refRefTestObj{j}{i}"))?;
            reference.push("references", &new_ref_ref_test_obj)?;
        }
        j += 1;
    }
    t.dm.persist(&ref_many_test_obj_for_cascade)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refManyTestObjForCascade")?
    );
    let mut ref_ids = one_or_many(
        t.session
            .get_node("/functional/refManyTestObjForCascade", -1)?
            .get_property("references")?
            .get_string()?,
    );
    for i in 0..max {
        assert!(
            t.session
                .get_node("/functional", -1)?
                .has_node(&format!("refCascadeManyTestObj{i}"))?
        );
        assert!(
            t.session
                .get_node(&format!("/functional/refCascadeManyTestObj{i}"), -1)?
                .has_property("references")?
        );
        assert_contains(
            t.session
                .get_node(&format!("/functional/refCascadeManyTestObj{i}"), -1)?
                .get_identifier()?,
            &ref_ids,
        )?;
    }
    for j in 0..max {
        ref_ids = one_or_many(
            t.session
                .get_node(&format!("/functional/refCascadeManyTestObj{j}"), -1)?
                .get_property("references")?
                .get_string()?,
        );
        for i in 0..max {
            assert!(
                t.session
                    .get_node("/functional", -1)?
                    .has_node(&format!("refRefTestObj{j}{i}"))?
            );
            assert_equals(
                format!("refRefTestObj{j}{i}"),
                t.session
                    .get_node(&format!("/functional/refRefTestObj{j}{i}"), -1)?
                    .get_property_value("name", None)?,
            );
            assert_contains(
                t.session
                    .get_node(&format!("/functional/refRefTestObj{j}{i}"), -1)?
                    .get_identifier()?,
                &ref_ids,
            )?;
        }
    }
    Ok(())
}

#[test]
fn testManyCascadeChangeOne() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj_for_cascade = new(REF_MANY_TEST_OBJ_FOR_CASCADE, &[])?;
    ref_many_test_obj_for_cascade.assign("id", "/functional/refManyTestObjForCascade")?;
    let max = 5;
    for i in 0..max {
        let new_ref_cascade_many_test_obj = new(REF_CASCADE_MANY_TEST_OBJ, &[])?;
        new_ref_cascade_many_test_obj
            .assign("id", format!("/functional/refCascadeManyTestObj{i}"))?;
        new_ref_cascade_many_test_obj.assign("name", format!("refCascadeManyTestObj{i}"))?;
        ref_many_test_obj_for_cascade.push("references", &new_ref_cascade_many_test_obj)?;
    }
    let mut j = 0;
    for (_, reference) in entries(&ref_many_test_obj_for_cascade.read("references")?)? {
        for i in 0..max {
            let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
            new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{j}{i}"))?;
            new_ref_ref_test_obj.assign("name", format!("refRefTestObj{j}{i}"))?;
            reference.push("references", &new_ref_ref_test_obj)?;
        }
        j += 1;
    }
    t.dm.persist(&ref_many_test_obj_for_cascade)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(
        t.referrer_many_for_cascade_type,
        "/functional/refManyTestObjForCascade",
    )?;
    let pos1 = 1;
    let pos2 = 2;
    referrer
        .read("references")?
        .at(pos1)?
        .read("references")?
        .at(pos2)?
        .assign("name", "new name")?;
    t.dm.flush()?;
    assert_equals(
        "new name",
        t.session
            .get_node(&format!("/functional/refRefTestObj{pos1}{pos2}"), -1)?
            .get_property_value("name", None)?,
    );
    Ok(())
}

#[test]
fn testManyCascadeDeleteOne() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj_for_cascade = new(REF_MANY_TEST_OBJ_FOR_CASCADE, &[])?;
    ref_many_test_obj_for_cascade.assign("id", "/functional/refManyTestObjForCascade")?;
    let max = 5;
    for i in 0..max {
        let new_ref_cascade_many_test_obj = new(REF_CASCADE_MANY_TEST_OBJ, &[])?;
        new_ref_cascade_many_test_obj
            .assign("id", format!("/functional/refCascadeManyTestObj{i}"))?;
        new_ref_cascade_many_test_obj.assign("name", format!("refCascadeManyTestObj{i}"))?;
        ref_many_test_obj_for_cascade.push("references", &new_ref_cascade_many_test_obj)?;
    }
    let mut j = 0;
    for (_, reference) in entries(&ref_many_test_obj_for_cascade.read("references")?)? {
        for i in 0..max {
            let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
            new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{j}{i}"))?;
            new_ref_ref_test_obj.assign("name", format!("refRefTestObj{j}{i}"))?;
            reference.push("references", &new_ref_ref_test_obj)?;
        }
        j += 1;
    }
    t.dm.persist(&ref_many_test_obj_for_cascade)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(
        t.referrer_many_for_cascade_type,
        "/functional/refManyTestObjForCascade",
    )?;
    let pos1 = 1;
    let pos2 = 2;
    t.dm.remove(
        &referrer
            .read("references")?
            .at(pos1)?
            .read("references")?
            .at(pos2)?,
    )?;
    t.dm.flush()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node(&format!("refRefTestObj{pos1}{pos2}"))?
    );
    assert!(
        t.session
            .get_node(&format!("/functional/refCascadeManyTestObj{pos1}"), -1)?
            .has_property("references")?
    );
    assert_count(
        max,
        one_or_many(
            t.session
                .get_node(&format!("/functional/refCascadeManyTestObj{pos1}"), -1)?
                .get_property("references")?
                .get_string()?,
        ),
    )?;
    Ok(())
}

#[test]
fn testRefDifTypes() -> TestResult {
    let t = set_up()?;
    let ref_dif_test_obj = new(REF_DIF_TEST_OBJ, &[])?;
    ref_dif_test_obj.assign("id", "/functional/refDifTestObj")?;
    let reference_type1 = new(REF_TYPE1_TEST_OBJ, &[])?;
    reference_type1.assign("id", "/functional/refType1TestObj")?;
    reference_type1.assign("name", "type1")?;
    ref_dif_test_obj.assign("referenceType1", &reference_type1)?;
    let reference_type2 = new(REF_TYPE2_TEST_OBJ, &[])?;
    reference_type2.assign("id", "/functional/refType2TestObj")?;
    reference_type2.assign("name", "type2")?;
    ref_dif_test_obj.assign("referenceType2", &reference_type2)?;
    t.dm.persist(&ref_dif_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_dif_type, "/functional/refDifTestObj")?;
    assert_instance_of(REF_TYPE1_TEST_OBJ, referrer.read("referenceType1")?);
    assert_instance_of(REF_TYPE2_TEST_OBJ, referrer.read("referenceType2")?);
    assert_equals("type1", referrer.read("referenceType1")?.read("name")?);
    assert_equals("type2", referrer.read("referenceType2")?.read("name")?);
    Ok(())
}

#[test]
fn testRefDifTypesChangeBoth() -> TestResult {
    let t = set_up()?;
    let ref_dif_test_obj = new(REF_DIF_TEST_OBJ, &[])?;
    ref_dif_test_obj.assign("id", "/functional/refDifTestObj")?;
    let reference_type1 = new(REF_TYPE1_TEST_OBJ, &[])?;
    reference_type1.assign("id", "/functional/refType1TestObj")?;
    reference_type1.assign("name", "type1")?;
    ref_dif_test_obj.assign("referenceType1", &reference_type1)?;
    let reference_type2 = new(REF_TYPE2_TEST_OBJ, &[])?;
    reference_type2.assign("id", "/functional/refType2TestObj")?;
    reference_type2.assign("name", "type2")?;
    ref_dif_test_obj.assign("referenceType2", &reference_type2)?;
    t.dm.persist(&ref_dif_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer =
        t.dm.find(t.referrer_dif_type, "/functional/refDifTestObj")?;
    referrer
        .read("referenceType1")?
        .assign("name", "new name 1")?;
    referrer
        .read("referenceType2")?
        .assign("name", "new name 2")?;
    t.dm.flush()?;
    assert_equals(
        "new name 1",
        t.session
            .get_node("/functional/refType1TestObj", -1)?
            .get_property_value("name", None)?,
    );
    assert_equals(
        "new name 2",
        t.session
            .get_node("/functional/refType2TestObj", -1)?
            .get_property_value("name", None)?,
    );
    Ok(())
}

#[test]
fn testTwoDifferentObjectrefs() -> TestResult {
    let t = set_up()?;
    let ref_test_obj = new(REF_TEST_OBJ, &[])?;
    let ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
    ref_test_obj.assign("id", "/functional/refTestObj")?;
    ref_ref_test_obj.assign("id", "/functional/refRefTestObj")?;
    ref_ref_test_obj.assign("name", "referenced")?;
    ref_test_obj.assign("reference", &ref_ref_test_obj)?;
    t.dm.persist(&ref_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let ins0 = t.dm.find(t.referenced_type, "/functional/refRefTestObj")?;
    ins0.assign("name", "0 new name")?;
    let ins1 = t.dm.find(t.referrer_type, "/functional/refTestObj")?;
    ins1.read("reference")?.assign("name", "1 new name")?;
    t.dm.flush()?;
    assert_equals("1 new name", ins0.read("name")?);
    assert_equals(
        spl_object_hash(&ins1.read("reference")?),
        spl_object_hash(&ins0),
    );
    Ok(())
}

#[test]
fn testManyTwoDifferentObjectrefs() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj = new(REF_MANY_TEST_OBJ, &[])?;
    ref_many_test_obj.assign("id", "/functional/refManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_ref_ref_test_obj = new(REF_REF_TEST_OBJ, &[])?;
        new_ref_ref_test_obj.assign("id", format!("/functional/refRefTestObj{i}"))?;
        new_ref_ref_test_obj.assign("name", format!("refRefTestObj{i}"))?;
        ref_many_test_obj.push("references", &new_ref_ref_test_obj)?;
    }
    t.dm.persist(&ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let mut documents = Value::Array(PhpArray::new());
    let mut hashs = Value::Array(PhpArray::new());
    for i in 0..max {
        let doc =
            t.dm.find(t.referenced_type, &format!("/functional/refRefTestObj{i}"))?;
        push_to(&mut documents, &doc);
        push_to(&mut hashs, spl_object_hash(&doc));
    }
    let mut ref_hashs = Value::Array(PhpArray::new());
    let ref_documents =
        t.dm.find(t.referrer_many_type, "/functional/refManyTestObj")?
            .read("references")?;
    for (_, ref_doc) in entries(&ref_documents)? {
        push_to(&mut ref_hashs, spl_object_hash(&ref_doc));
    }
    for (_, hash) in entries(&hashs)? {
        assert_contains(hash, &ref_hashs)?;
    }
    let mut i = 0;
    for (_, ref_document) in entries(&ref_documents)? {
        ref_document.assign("name", format!("new name {i}"))?;
        i += 1;
    }
    assert_equals(5, i);
    t.dm.flush()?;
    let mut i = 0;
    for (_, document) in entries(&documents)? {
        assert_equals(format!("new name {i}"), document.read("name")?);
        i += 1;
    }
    assert_equals(5, i);
    Ok(())
}

#[test]
fn testManyCascadeWithParentDelete() -> TestResult {
    let t = set_up()?;
    let ref_many_test_obj_for_cascade = new(REF_MANY_WITH_PARENT_TEST_OBJ_FOR_CASCADE, &[])?;
    ref_many_test_obj_for_cascade.assign("id", "/functional/refManyWithParentTestObjForCascade")?;
    let mut references = Value::Array(PhpArray::new());
    for i in 0..3 {
        let new_ref_cascade_many_test_obj = new(PARENT_TEST_OBJ, &[])?;
        new_ref_cascade_many_test_obj.assign("nodename", format!("ref{i}"))?;
        new_ref_cascade_many_test_obj
            .assign("name", format!("refCascadeWithParentManyTestObj{i}"))?;
        push_to(&mut references, &new_ref_cascade_many_test_obj);
    }
    ref_many_test_obj_for_cascade.invoke("setReferences", &[references.clone()])?;
    t.dm.persist(&ref_many_test_obj_for_cascade)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(
        t.session
            .get_node("/functional", -1)?
            .has_node("refManyWithParentTestObjForCascade")?
    );
    for i in 0..3 {
        assert!(
            t.session
                .get_node("/functional/refManyWithParentTestObjForCascade", -1)?
                .has_node(&format!("ref{i}"))?
        );
    }
    let referrer = t.dm.find(
        t.referrer_many_with_parent_for_cascade_type,
        "/functional/refManyWithParentTestObjForCascade",
    )?;
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("refManyWithParentTestObjForCascade")?
    );
    Ok(())
}

#[test]
fn testCascadeRemoveByCollection() -> TestResult {
    let t = set_up()?;
    let referrer_ref_many_test_obj = new(REFERENCE_TEST_OBJ, &[])?;
    referrer_ref_many_test_obj.assign("id", "/functional/referenceTestObj")?;
    referrer_ref_many_test_obj.assign("reference", Value::Array(PhpArray::new()))?;
    let max = 5;
    for i in 0..max {
        let new_referrer_test_obj = new(REFERENCE_REF_TEST_OBJ, &[])?;
        new_referrer_test_obj.assign("id", format!("/functional/referenceRefTestObj{i}"))?;
        referrer_ref_many_test_obj.push("reference", &new_referrer_test_obj)?;
    }
    t.dm.persist(&referrer_ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referred = t.dm.find(None, "/functional/referenceTestObj")?;
    assert_count(max, referred.read("reference")?)?;
    referred
        .read("reference")?
        .invoke("remove", &[Value::from(0)])?;
    referred
        .read("reference")?
        .invoke("remove", &[Value::from(3)])?;
    assert_count(max - 2, referred.read("reference")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referred = t.dm.find(None, "/functional/referenceTestObj")?;
    assert_count(max - 2, referred.read("reference")?)?;
    Ok(())
}
