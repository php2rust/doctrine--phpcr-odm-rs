//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ReferrerTest.php

use crate::support::prelude::*;

const REFERRER_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerTestObj";
const REFERRER_REF_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerRefTestObj";
const WEAK_REFERRER_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\WeakReferrerTestObj";
const HARD_REFERRER_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\HardReferrerTestObj";
const WEAK_REFERRER_REF_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\WeakReferrerRefTestObj";
const HARD_REFERRER_REF_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\HardReferrerRefTestObj";
const ALL_REFERRER_REF_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\AllReferrerRefTestObj";
const REFERRER_NAMED_PROP_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerNamedPropTestObj";
const ALL_REFERRER_REF_NAMED_PROP_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\AllReferrerRefNamedPropTestObj";
const OTHER_REFERRER_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\OtherReferrerTestObj";
const REFERRER_TEST_OBJ_MULTILANG: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerTestObjMultilang";
const REFERRER_REF_TEST_OBJ2: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerRefTestObj2";
const REFERRER_TEST_OBJ2: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ReferrerTestObj2";

struct Fixture {
    locale_prefs: Value,
    dm: Dm,
    session: Arc<dyn SessionInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let locale_prefs = map([("en", list(["en", "fr"])), ("fr", list(["fr", "en"]))]);
    let dm = create_document_manager()?;
    let session = dm.get_phpcr_session();
    reset_functional_node(&dm)?;
    Ok(Fixture {
        locale_prefs,
        dm,
        session,
    })
}

#[test]
fn testCreate() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_count(1, reference.read("referrers")?)?;
    assert_equals(
        "/functional/referrerTestObj",
        reference
            .read("referrers")?
            .invoke("first", &[])?
            .read("id")?,
    );
    Ok(())
}

#[test]
fn testJIRA41DonotPersistReferrersCollection() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let tmp_referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    tmp_referrer.assign("name", "new referrer name")?;
    let tmp_reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    // persist referenced document again
    t.dm.persist(&tmp_reference)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_equals(
        "new referrer name",
        reference
            .read("referrers")?
            .invoke("first", &[])?
            .read("name")?,
    );
    Ok(())
}

#[test]
fn testCreateWithoutRef() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let document = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_count(0, document.read("referrers")?)?;
    Ok(())
}

#[test]
fn testCreateManyRef() -> TestResult {
    let t = set_up()?;
    let max = 5;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    let mut ids = Value::Array(PhpArray::new());
    for i in 0..max {
        let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        referrer_test_obj.assign("name", format!("referrer {i}"))?;
        referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
        t.dm.persist(&referrer_test_obj)?;
        push_to(&mut ids, format!("/functional/referrerTestObj{i}"));
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_instance_of(REFERRER_REF_TEST_OBJ, &reference);
    assert_count(max, reference.read("referrers")?)?;
    let mut tmp_ids = Value::Array(PhpArray::new());
    for (_, referrer) in entries(&reference.read("referrers")?)? {
        assert_instance_of(REFERRER_TEST_OBJ, &referrer);
        push_to(&mut tmp_ids, referrer.read("id")?);
    }
    for (_, id) in entries(&ids)? {
        assert_contains(&id, &tmp_ids)?;
    }
    Ok(())
}

#[test]
fn testNoReferrerInitOnFlush() -> TestResult {
    let t = set_up()?;
    let max = 5;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    for i in 0..max {
        let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        referrer_test_obj.assign("name", format!("referrer {i}"))?;
        referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
        t.dm.persist(&referrer_test_obj)?;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    t.dm.flush()?;
    assert_same(
        false,
        reference.read("referrers")?.invoke("isInitialized", &[])?,
    );
    Ok(())
}

#[test]
fn testUpdate() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    reference
        .read("referrers")?
        .invoke("first", &[])?
        .assign("name", "referrer changed")?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    assert_equals("referrer changed", referrer.read("name")?);
    Ok(())
}

#[test]
fn testUpdateMany() -> TestResult {
    let t = set_up()?;
    let max = 5;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    for i in 0..max {
        let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        referrer_test_obj.assign("name", format!("referrer {i}"))?;
        referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
        t.dm.persist(&referrer_test_obj)?;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    let mut i = 0;
    let mut names = Value::Array(PhpArray::new());
    for (_, referrer) in entries(&reference.read("referrers")?)? {
        let new_name = format!("new name {i}");
        push_to(&mut names, &new_name);
        referrer.assign("name", &new_name)?;
        i += 1;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let mut tmp_names = Value::Array(PhpArray::new());
    for i in 0..max {
        push_to(
            &mut tmp_names,
            t.dm.find(None, &format!("/functional/referrerTestObj{i}"))?
                .read("name")?,
        );
    }
    for (_, name) in entries(&names)? {
        assert_contains(&name, &tmp_names)?;
    }
    Ok(())
}

#[test]
fn testUpdateOneInMany() -> TestResult {
    let t = set_up()?;
    let max = 5;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    for i in 0..max {
        let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        referrer_test_obj.assign("name", format!("referrer {i}"))?;
        referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
        t.dm.persist(&referrer_test_obj)?;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    let mut i = 0;
    let mut names = Value::Array(PhpArray::new());
    for (_, referrer) in entries(&reference.read("referrers")?)? {
        if 2 == i {
            let new_name = format!("new name {i}");
            referrer.assign("name", &new_name)?;
            push_to(&mut names, &new_name);
        } else {
            push_to(&mut names, referrer.read("name")?);
        }
        i += 1;
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let mut tmp_names = Value::Array(PhpArray::new());
    for i in 0..max {
        push_to(
            &mut tmp_names,
            t.dm.find(None, &format!("/functional/referrerTestObj{i}"))?
                .read("name")?,
        );
    }
    for (_, name) in entries(&names)? {
        assert_contains(&name, &tmp_names)?;
    }
    Ok(())
}

#[test]
fn testRemoveReferrer() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_count(1, reference.read("referrers")?)?;
    assert_equals(
        "/functional/referrerTestObj",
        reference
            .read("referrers")?
            .invoke("first", &[])?
            .read("id")?,
    );
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    t.dm.remove(&referrer)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.dm.find(None, "/functional/referrerTestObj")?.is_null());
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_count(0, reference.read("referrers")?)?;
    assert_same(false, reference.read("referrers")?.invoke("first", &[])?);
    Ok(())
}

#[test]
fn testRemoveReferrerOneInMany() -> TestResult {
    let t = set_up()?;
    let max = 5;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    let mut ids = Value::Array(PhpArray::new());
    for i in 0..max {
        let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        referrer_test_obj.assign("name", format!("referrer {i}"))?;
        referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
        t.dm.persist(&referrer_test_obj)?;
        set_key(&mut ids, i, format!("/functional/referrerTestObj{i}"));
    }
    t.dm.flush()?;
    t.dm.clear()?;
    let delete = 2;
    let del_ref =
        t.dm.find(None, &format!("/functional/referrerTestObj{delete}"))?;
    t.dm.remove(&del_ref)?;
    unset_key(&mut ids, delete);
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert_count(
        usize::try_from(max).unwrap() - 1,
        reference.read("referrers")?,
    )?;
    let mut tmp_ids = Value::Array(PhpArray::new());
    for (_, referrer) in entries(&reference.read("referrers")?)? {
        push_to(&mut tmp_ids, referrer.read("id")?);
    }
    for (_, id) in entries(&ids)? {
        assert_contains(&id, &tmp_ids)?;
    }
    Ok(())
}

/// Remove referenced node, but change referrer node before.
#[test]
fn testRemoveReferrerChangeBefore() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    // breaks during flush. dm not properly cleaned up?
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    reference
        .read("referrers")?
        .at(0)?
        .assign("name", "referenced changed")?;
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    referrer.assign("reference", Value::Null)?;
    t.dm.remove(&reference)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    assert!(reference.is_null());
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    assert_equals("referenced changed", referrer.read("name")?);
    Ok(())
}

/// Remove referenced node, but change referrer nodes before.
#[test]
fn testRemoveReferrerManyChangeBefore() -> TestResult {
    let t = set_up()?;
    let referrer_ref_many_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_ref_many_test_obj.assign("id", "/functional/referrerRefManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
        new_referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        new_referrer_test_obj.assign("name", format!("referrerTestObj{i}"))?;
        new_referrer_test_obj.assign("reference", &referrer_ref_many_test_obj)?;
        t.dm.persist(&new_referrer_test_obj)?;
    }
    t.dm.persist(&referrer_ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefManyTestObj")?;
    let mut names = Value::Array(PhpArray::new());
    let mut i = 0;
    for (_, referrer) in entries(&reference.read("referrers")?)? {
        let name = format!("new name {i}");
        push_to(&mut names, &name);
        referrer.assign("name", &name)?;
        i += 1;
    }
    assert_equals(max, i);
    for i in 0..max {
        let referrer =
            t.dm.find(None, &format!("/functional/referrerTestObj{i}"))?;
        referrer.assign("reference", Value::Null)?;
    }
    t.dm.remove(&reference)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let mut ref_names = Value::Array(PhpArray::new());
    for i in 0..max {
        let referrer =
            t.dm.find(None, &format!("/functional/referrerTestObj{i}"))?;
        push_to(&mut ref_names, referrer.read("name")?);
    }
    assert_equals(max, i);
    for (_, name) in entries(&names)? {
        assert_contains(&name, &ref_names)?;
    }
    Ok(())
}

#[test]
fn testDeleteByRef() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let reference = t.dm.find(None, "/functional/referrerRefTestObj")?;
    t.dm.remove(&reference.read("referrers")?.at(0)?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert_count(
        0,
        t.dm.find(None, "/functional/referrerRefTestObj")?
            .read("referrers")?,
    )?;
    assert!(
        !t.session
            .get_node("/functional", -1)?
            .has_node("referrerTestObj")?
    );
    Ok(())
}

#[test]
fn testWeakHardRef() -> TestResult {
    let t = set_up()?;
    let weak_referrer_test_obj = new(WEAK_REFERRER_TEST_OBJ, &[])?;
    weak_referrer_test_obj.assign("id", "/functional/weakReferrerTestObj")?;
    weak_referrer_test_obj.assign("name", "weakReferrerTestObj")?;
    let hard_referrer_test_obj = new(HARD_REFERRER_TEST_OBJ, &[])?;
    hard_referrer_test_obj.assign("id", "/functional/hardReferrerTestObj")?;
    hard_referrer_test_obj.assign("name", "hardReferrerTestObj")?;
    let weak_referrer_ref_test_obj = new(WEAK_REFERRER_REF_TEST_OBJ, &[])?;
    weak_referrer_ref_test_obj.assign("id", "/functional/weakReferrerRefTestObj")?;
    let hard_referrer_ref_test_obj = new(HARD_REFERRER_REF_TEST_OBJ, &[])?;
    hard_referrer_ref_test_obj.assign("id", "/functional/hardReferrerRefTestObj")?;
    let all_referrer_ref_test_obj = new(ALL_REFERRER_REF_TEST_OBJ, &[])?;
    all_referrer_ref_test_obj.assign("id", "/functional/allReferrerRefTestObj")?;
    weak_referrer_test_obj.assign("referenceToWeak", &weak_referrer_ref_test_obj)?;
    weak_referrer_test_obj.assign("referenceToHard", &hard_referrer_ref_test_obj)?;
    weak_referrer_test_obj.assign("referenceToAll", &all_referrer_ref_test_obj)?;
    hard_referrer_test_obj.assign("referenceToWeak", &weak_referrer_ref_test_obj)?;
    hard_referrer_test_obj.assign("referenceToHard", &hard_referrer_ref_test_obj)?;
    hard_referrer_test_obj.assign("referenceToAll", &all_referrer_ref_test_obj)?;
    t.dm.persist(&hard_referrer_test_obj)?;
    t.dm.persist(&weak_referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let weak_referrer_ref_test_obj = t.dm.find(None, "/functional/weakReferrerRefTestObj")?;
    assert_count(1, weak_referrer_ref_test_obj.read("referrers")?)?;
    assert_equals(
        "weakReferrerTestObj",
        weak_referrer_ref_test_obj
            .read("referrers")?
            .at(0)?
            .read("name")?,
    );
    let hard_referrer_ref_test_obj = t.dm.find(None, "/functional/hardReferrerRefTestObj")?;
    assert_count(1, hard_referrer_ref_test_obj.read("referrers")?)?;
    assert_equals(
        "hardReferrerTestObj",
        hard_referrer_ref_test_obj
            .read("referrers")?
            .at(0)?
            .read("name")?,
    );
    let all_referrer_ref_test_obj = t.dm.find(None, "/functional/allReferrerRefTestObj")?;
    assert_count(2, all_referrer_ref_test_obj.read("referrers")?)?;
    let mut tmp_names = Value::Array(PhpArray::new());
    for (_, referrer) in entries(&all_referrer_ref_test_obj.read("referrers")?)? {
        push_to(&mut tmp_names, referrer.read("name")?);
    }
    let names = list(["weakReferrerTestObj", "hardReferrerTestObj"]);
    for (_, name) in entries(&names)? {
        assert_contains(&name, &tmp_names)?;
    }
    Ok(())
}

#[test]
fn testNamedRef() -> TestResult {
    let t = set_up()?;
    let referrer_test_obj = new(REFERRER_TEST_OBJ, &[])?;
    let referrer_named_prop_test_obj = new(REFERRER_NAMED_PROP_TEST_OBJ, &[])?;
    let all_referrer_ref_named_prop_test_obj = new(ALL_REFERRER_REF_NAMED_PROP_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrerTestObj")?;
    referrer_named_prop_test_obj.assign("id", "/functional/referrerNamedPropTestObj")?;
    referrer_named_prop_test_obj.assign("name", "referrerNamedPropTestObj")?;
    all_referrer_ref_named_prop_test_obj
        .assign("id", "/functional/allReferrerRefNamedPropTestObj")?;
    referrer_test_obj.assign("reference", &all_referrer_ref_named_prop_test_obj)?;
    referrer_named_prop_test_obj.assign("namedReference", &all_referrer_ref_named_prop_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.persist(&referrer_named_prop_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced =
        t.dm.find(None, "/functional/allReferrerRefNamedPropTestObj")?;
    assert_count(1, referenced.read("referrers")?)?;
    assert_equals(
        "referrerNamedPropTestObj",
        referenced.read("referrers")?.at(0)?.read("name")?,
    );
    let other_ref = new(OTHER_REFERRER_TEST_OBJ, &[])?;
    other_ref.assign("id", "/functional/otherObj")?;
    other_ref.assign("name", "other ref")?;
    other_ref.assign("namedReference", &referenced)?;
    t.dm.persist(&other_ref)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced =
        t.dm.find(None, "/functional/allReferrerRefNamedPropTestObj")?;
    // the other ref is a different class and should get filtered out
    assert_count(1, referenced.read("referrers")?)?;
    assert_equals(
        "referrerNamedPropTestObj",
        referenced.read("referrers")?.at(0)?.read("name")?,
    );
    let all_referrers =
        t.dm.get_referrers(&referenced, None, Some("named-reference"))?;
    assert_count(2, &all_referrers)?;
    Ok(())
}

/// There was a bug that documents translated fields where overwritten when they are re-created.
/// depends testCreate
#[test]
fn testMultilangReferrers() -> TestResult {
    let t = set_up()?;
    t.dm.set_locale_chooser_strategy(locale_chooser(&t.locale_prefs, "en"));
    t.dm.set_translation_strategy(
        "attribute",
        Arc::new(AttributeTranslationStrategy::new(Arc::downgrade(&t.dm.0))),
    );
    let referrer_test_obj = new(REFERRER_TEST_OBJ_MULTILANG, &[])?;
    let referrer_ref_test_obj = new(REFERRER_REF_TEST_OBJ, &[])?;
    referrer_test_obj.assign("id", "/functional/referrerTestObj")?;
    referrer_test_obj.assign("name", "referrer")?;
    referrer_ref_test_obj.assign("id", "/functional/referrerRefTestObj")?;
    referrer_test_obj.assign("reference", &referrer_ref_test_obj)?;
    t.dm.persist(&referrer_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referrer = t.dm.find(None, "/functional/referrerTestObj")?;
    let referenced = t.dm.find(None, "/functional/referrerRefTestObj")?;
    referrer.assign("name", "changed")?;
    assert_equals("changed", referrer.read("name")?);
    assert_count(1, referenced.read("referrers")?)?;
    assert_same(
        &referrer,
        referenced.read("referrers")?.invoke("first", &[])?,
    );
    assert_equals("changed", referrer.read("name")?);
    Ok(())
}

#[test]
fn testCascadeRemoveByCollection() -> TestResult {
    let t = set_up()?;
    let referrer_ref_many_test_obj = new(REFERRER_REF_TEST_OBJ2, &[])?;
    referrer_ref_many_test_obj.assign("id", "/functional/referrerRefManyTestObj")?;
    let max = 5;
    for i in 0..max {
        let new_referrer_test_obj = new(REFERRER_TEST_OBJ2, &[])?;
        new_referrer_test_obj.assign("id", format!("/functional/referrerTestObj{i}"))?;
        new_referrer_test_obj.assign("reference", &referrer_ref_many_test_obj)?;
        t.dm.persist(&new_referrer_test_obj)?;
    }
    t.dm.persist(&referrer_ref_many_test_obj)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced = t.dm.find(None, "/functional/referrerRefManyTestObj")?;
    assert_count(max, referenced.read("referrers")?)?;
    referenced
        .read("referrers")?
        .invoke("remove", &[Value::from(0)])?;
    referenced
        .read("referrers")?
        .invoke("remove", &[Value::from(3)])?;
    assert_count(max - 2, referenced.read("referrers")?)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let referenced = t.dm.find(None, "/functional/referrerRefManyTestObj")?;
    assert_count(max - 2, referenced.read("referrers")?)?;
    Ok(())
}
