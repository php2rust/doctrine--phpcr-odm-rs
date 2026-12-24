//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/DocumentRepositoryTest.php

use php2rs_doctrine_phpcr_odm::query::builder::NodeKind;

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_TEAM_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsTeamUser";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let session = dm.get_phpcr_session();
    let root = session.get_node("/", -1)?;
    if root.has_node("functional")? {
        root.get_node("functional")?.remove()?;
        session.save()?;
    }
    root.add_node("functional", None)?;
    session.save()?;
    Ok(Fixture { dm })
}

#[test]
fn testCreateQueryBuilder() -> TestResult {
    let t = set_up()?;
    let rep = t.dm.get_repository(CMS_USER)?;
    let qb = rep
        .0
        .base()
        .expect("a DocumentRepository")
        .create_query_builder("a")?;
    let from = qb.get_child_of_type("from")?;
    assert!(matches!(from.kind(), NodeKind::From));
    let source = from.get_child_of_type("source")?;
    let NodeKind::SourceDocument(source) = source.kind() else {
        panic!("a SourceDocument: {source:?}");
    };
    assert_eq!(source.get_alias(), "a");
    assert_eq!(qb.get_primary_alias().as_deref(), Some("a"));
    assert_eq!(source.get_document_fqn(), CMS_USER);
    Ok(())
}

#[test]
fn testLoadMany() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "beberlei")?;
    user1.assign("status", "active")?;
    user1.assign("name", "Benjamin")?;
    let user2 = new(CMS_USER, &[])?;
    user2.assign("username", "lsmith")?;
    user2.assign("status", "active")?;
    user2.assign("name", "Lukas")?;
    t.dm.persist(&user1)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    let users_repository = t.dm.get_repository(CMS_USER)?;
    let users =
        users_repository.find_many(&[text(&user1.read("id")?), text(&user2.read("id")?)])?;
    assert_same(&user1, users.at("/functional/beberlei")?);
    assert_same(&user2, users.at("/functional/lsmith")?);
    let users = users_repository.find_many(&[
        node(&user1.read("node")?).get_identifier()?,
        text(&user2.read("id")?)[1..].to_owned(),
    ])?;
    assert_same(&user1, users.at("/functional/beberlei")?);
    assert_same(&user2, users.at("/functional/lsmith")?);
    t.dm.clear()?;
    let users =
        users_repository.find_many(&[text(&user1.read("id")?), text(&user2.read("id")?)])?;
    assert!(users.has_key("/functional/beberlei")?);
    assert!(users.has_key("/functional/lsmith")?);
    assert_instance_of(CMS_USER, users.at("/functional/beberlei")?);
    assert_instance_of(CMS_USER, users.at("/functional/lsmith")?);
    assert_equals(
        user1.read("username")?,
        users.at("/functional/beberlei")?.read("username")?,
    );
    assert_equals(
        user2.read("username")?,
        users.at("/functional/lsmith")?.read("username")?,
    );
    t.dm.clear()?;
    // read second document into memory
    users_repository.find(&text(&user2.read("id")?))?;
    let users =
        users_repository.find_many(&[text(&user1.read("id")?), text(&user2.read("id")?)])?;
    assert_equals("/functional/beberlei", keys(&users)?.at(0)?);
    Ok(())
}

#[test]
fn testFindBy() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "beberlei")?;
    user1.assign("status", "active")?;
    user1.assign("name", "Benjamin")?;
    let user2 = new(CMS_USER, &[])?;
    user2.assign("username", "lsmith")?;
    user2.assign("status", "active")?;
    user2.assign("name", "Lukas")?;
    t.dm.persist(&user1)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    let user_repository = t.dm.get_repository(CMS_USER)?;
    let users1 = user_repository.find_by(
        &map([("username", Value::from("beberlei"))]),
        None,
        None,
        None,
    )?;
    assert_count(1, &users1)?;
    assert_equals(
        user1.read("username")?,
        users1.at("/functional/beberlei")?.read("username")?,
    );
    let users2 =
        user_repository.find_by(&map([("status", Value::from("active"))]), None, None, None)?;
    assert_count(2, &users2)?;
    let users3 = user_repository.find_by(
        &map([("status", Value::from("active"))]),
        None,
        Some(1),
        None,
    )?;
    assert_count(1, &users3)?;
    let users4 = user_repository.find_by(
        &map([("status", Value::from("active"))]),
        Some(&map([("name", Value::from("asc"))])),
        Some(2),
        Some(0),
    )?;
    assert_same("/functional/beberlei", keys(&users4)?.at(0)?);
    let users5 = user_repository.find_by(
        &map([("status", Value::from("active"))]),
        Some(&map([("name", Value::from("asc"))])),
        Some(2),
        Some(1),
    )?;
    assert_same("/functional/lsmith", keys(&users5)?.at(0)?);
    // test descending order
    let users6 = user_repository.find_by(
        &map([("status", Value::from("active"))]),
        Some(&map([("name", Value::from("desc"))])),
        None,
        None,
    )?;
    assert_same("/functional/lsmith", keys(&users6)?.at(0)?);
    Ok(())
}

#[test]
fn testFindByOnNodename() -> TestResult {
    let t = set_up()?;
    let parent = new(CMS_USER, &[])?;
    parent.assign("username", "lsmith")?;
    parent.assign("status", "active")?;
    parent.assign("name", "Lukas")?;
    let user = new(CMS_TEAM_USER, &[])?;
    user.assign("username", "beberlei")?;
    user.assign("status", "active")?;
    user.assign("name", "Benjamin")?;
    user.assign("parent", &parent)?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    let users = t.dm.get_repository(CMS_TEAM_USER)?.find_by(
        &map([("nodename", Value::from("beberlei"))]),
        None,
        None,
        None,
    )?;
    assert_count(1, &users)?;
    assert_equals(
        user.read("username")?,
        users.at("/functional/lsmith/beberlei")?.read("username")?,
    );
    Ok(())
}

#[test]
fn testFindByOrderNonExistentDirectionString() -> TestResult {
    let t = set_up()?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.get_repository(CMS_TEAM_USER)?.find_by(
            &map([("nodename", Value::from("beberlei"))]),
            Some(&map([("username", Value::from("nowhere"))])),
            None,
            None,
        )?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFindByOrderNodename() -> TestResult {
    let t = set_up()?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.get_repository(CMS_TEAM_USER)?.find_by(
            &map([("nodename", Value::from("beberlei"))]),
            Some(&map([("nodename", Value::from("asc"))])),
            None,
            None,
        )?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFindByOnAssociation() -> TestResult {
    let t = set_up()?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.get_repository(CMS_TEAM_USER)?.find_by(
            &map([("parent", Value::from("/foo"))]),
            None,
            None,
            None,
        )?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFindByOrderAssociation() -> TestResult {
    let t = set_up()?;
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        t.dm.get_repository(CMS_TEAM_USER)?.find_by(
            &map([("username", Value::from("beberlei"))]),
            Some(&map([("parent", Value::from("asc"))])),
            None,
            None,
        )?;
        Ok(())
    })?;
    Ok(())
}

#[test]
fn testFindOneBy() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "beberlei")?;
    user1.assign("status", "active")?;
    user1.assign("name", "Benjamin")?;
    let user2 = new(CMS_USER, &[])?;
    user2.assign("username", "lsmith")?;
    user2.assign("status", "active")?;
    user2.assign("name", "Lukas")?;
    t.dm.persist(&user1)?;
    t.dm.persist(&user2)?;
    t.dm.flush()?;
    let users1 =
        t.dm.get_repository(CMS_USER)?
            .find_one_by(&map([("username", Value::from("beberlei"))]))?;
    assert_instance_of(CMS_USER, &users1);
    assert_equals(user1.read("username")?, users1.read("username")?);
    let users2 =
        t.dm.get_repository(CMS_USER)?
            .find_one_by(&map([("username", Value::from("obama"))]))?;
    assert!(users2.is_null());
    Ok(())
}
