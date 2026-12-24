//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/QueryBuilderJoinTest.php

use crate::support::prelude::*;

const CMS_ADDRESS: &str = "Doctrine\\Tests\\Models\\CMS\\CmsAddress";
const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_PROFILE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsProfile";
const CMS_AUDIT_ITEM: &str = "Doctrine\\Tests\\Models\\CMS\\CmsAuditItem";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let ntm = dm
        .get_phpcr_session()
        .get_workspace()?
        .get_node_type_manager()?;
    drop(ntm.register_node_types_cnd("[phpcr:cms_profile] > nt:unstructured", true)?);
    let address1 = new(CMS_ADDRESS, &[])?;
    address1.assign("country", "France")?;
    address1.assign("city", "Lyon")?;
    address1.assign("zip", "65019")?;
    dm.persist(&address1)?;
    let address2 = new(CMS_ADDRESS, &[])?;
    address2.assign("country", "England")?;
    address2.assign("city", "Weymouth")?;
    address2.assign("zip", "AB1DC2")?;
    dm.persist(&address2)?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "dantleech")?;
    user.assign("address", &address1)?;
    dm.persist(&user)?;
    let profile = new(CMS_PROFILE, &[])?;
    profile.invoke("setData", &[Value::from("testdata")])?;
    user.invoke("addProfile", slice::from_ref(&profile))?;
    dm.persist(&profile)?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "winstonsmith")?;
    user.assign("address", &address2)?;
    dm.persist(&user)?;
    let user = new(CMS_USER, &[])?;
    user.assign("username", "anonymous")?;
    dm.persist(&user)?;
    for (i, username) in entries(&list([
        Value::from("dantleech"),
        Value::from("winstonsmith"),
        Value::from("dantleech"),
        Value::Null,
    ]))? {
        let audit_item = new(CMS_AUDIT_ITEM, &[])?;
        audit_item.assign("id", format!("/functional/audit{}", text(&i)))?;
        audit_item.assign("message", "User did something 1")?;
        audit_item.assign("username", &username)?;
        dm.persist(&audit_item)?;
    }
    dm.flush()?;
    Ok(Fixture { dm })
}

#[test]
fn testEquiJoinInnerOnReference() -> TestResult {
    let t = set_up()?;
    let qb = t.dm.create_query_builder()?;
    qb.from_document(CMS_USER, "u")?;
    qb.add_join_inner()?
        .right()?
        .document(CMS_ADDRESS, "a")?
        .end()?
        .condition()?
        .equi("u.address", "a.uuid")?;
    qb.r#where()?
        .eq()?
        .field("a.city")?
        .literal(Value::from("Lyon"))?;
    let q = qb.get_query()?;
    let res = documents(&q)?;
    assert_count(1, &res)?;
    assert_equals("dantleech", res.invoke("current", &[])?.read("username")?);
    Ok(())
}

#[rstest]
#[case("Inner", "CmsUser", "CmsAuditItem", Some("dantleech"), &[("dantleech", "audit0"), ("dantleech", "audit2")])]
#[case("Inner", "CmsUser", "CmsAuditItem", Some("winstonsmith"), &[("winstonsmith", "audit1")])]
#[case("Inner", "CmsUser", "CmsAuditItem", Some("nobody"), &[])]
#[case("Inner", "CmsAuditItem", "CmsUser", Some("dantleech"), &[("audit0", "dantleech"), ("audit2", "dantleech")])]
#[case("LeftOuter", "CmsAuditItem", "CmsUser", None, &[("audit0", "dantleech"), ("audit2", "dantleech"), ("audit1", "winstonsmith")])]
#[case("RightOuter", "CmsUser", "CmsAuditItem", None, &[("dantleech", "audit0"), ("dantleech", "audit2"), ("winstonsmith", "audit1")])]
fn testEquiJoinInner(
    #[case] join_type: &str,
    #[case] left_class: &str,
    #[case] right_class: &str,
    #[case] username: Option<&str>,
    #[case] expected_paths: &[(&str, &str)],
) -> TestResult {
    let t = set_up()?;
    let left_fqn = format!("Doctrine\\Tests\\Models\\CMS\\{left_class}");
    let right_fqn = format!("Doctrine\\Tests\\Models\\CMS\\{right_class}");
    let qb = t.dm.create_query_builder()?;
    qb.from_document(&left_fqn, "a")?;
    let join = match join_type {
        "Inner" => qb.add_join_inner()?,
        "LeftOuter" => qb.add_join_left_outer()?,
        _ => qb.add_join_right_outer()?,
    };
    join.right()?
        .document(&right_fqn, "b")?
        .end()?
        .condition()?
        .equi("a.username", "b.username")?;
    qb.order_by()?.asc()?.field("a.username")?;
    if let Some(username) = username {
        qb.r#where()?.eq()?.field("a.username")?.literal(username)?;
    }
    let q = qb.get_query()?;
    let rows = q
        .get_phpcr_query()
        .execute()?
        .get_rows()?
        .collect::<Result<Vec<_>, _>>()?;
    // Test PHPCR results for reference
    assert_eq!(rows.len(), expected_paths.len());
    for (row, (a, b)) in rows.iter().zip(expected_paths) {
        assert_eq!(row.get_path(Some("a"))?, Some(format!("/functional/{a}")));
        assert_eq!(row.get_path(Some("b"))?, Some(format!("/functional/{b}")));
    }
    Ok(())
}

/// Verify that using an outer join on a document that is uniquely typed
/// results in the full expected result set.
#[test]
fn testUniqueNodeTypeOuterJoin() -> TestResult {
    let t = set_up()?;
    let qb =
        t.dm.create_query_builder()?
            .from_document(CMS_USER, "u")?
            .add_join_left_outer()?
            .right()?
            .document(CMS_PROFILE, "p")?
            .end()?
            .condition()?
            .equi("u.profiles", "p.uuid")?
            .end()?
            .end()?
            .r#where()?
            .or_x()?
            .eq()?
            .field("u.username")?
            .literal(Value::from("winstonsmith"))?
            .end()?
            .eq()?
            .field("p.data")?
            .literal(Value::from("testdata"))?
            .end()?
            .end()?
            .end()?
            .order_by()?
            .asc()?
            .field("u.username")?
            .end()?
            .end()?;
    let q = qb.get_query()?;
    let rows = q
        .get_phpcr_query()
        .execute()?
        .get_rows()?
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0].get_path(Some("u"))?.as_deref(),
        Some("/functional/dantleech")
    );
    assert_eq!(
        rows[1].get_path(Some("u"))?.as_deref(),
        Some("/functional/winstonsmith")
    );
    Ok(())
}
