//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Id/ParentIdGeneratorTest.php

use php2rs_doctrine_phpcr_odm::id::{IdGenerator, ParentIdGenerator};
use php2rs_phpcr_phpcr::mocks::MockSession;

use super::{document, metadata};
use crate::support::prelude::*;

const PARENT_DUMMY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Id\\ParentDummy";
const ID_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Id\\IdException";

fn dm() -> TestResult<Dm> {
    let mut session = MockSession::new();
    session.expect_node_exists().returning(|_| Ok(false));
    mock_manager(session)
}

fn generate(dm: &Dm, parent: Value, nodename: &str, id: &str) -> TestResult<String> {
    let document = document(parent, nodename, id)?;
    ParentIdGenerator.generate(&document, &metadata().info(), &dm.0, None)
}

#[test]
fn testGenerate() -> TestResult {
    let dm = dm()?;
    let parent = new(PARENT_DUMMY, &[])?;
    dm.get_unit_of_work()
        .register_document(&object(&parent), "/miau")?;
    assert_eq!(generate(&dm, parent, "name", "/moo")?, "/miau/name");
    Ok(())
}

#[test]
fn testGenerateNoParent() -> TestResult {
    assert_eq!(generate(&dm()?, Value::Null, "name", "/moo")?, "/moo");
    Ok(())
}

#[test]
fn testGenerateNoName() -> TestResult {
    let dm = dm()?;
    let parent = new(PARENT_DUMMY, &[])?;
    assert_eq!(generate(&dm, parent, "", "/moo")?, "/moo");
    Ok(())
}

#[test]
fn testGenerateNoIdNoParentNoName() -> TestResult {
    let dm = dm()?;
    expect_exception(ID_EXCEPTION, None, || {
        generate(&dm, Value::Null, "", "").map(drop)
    })
}

#[test]
fn testGenerateNoIdNoParent() -> TestResult {
    let dm = dm()?;
    expect_exception(ID_EXCEPTION, None, || {
        generate(&dm, Value::Null, "name", "").map(drop)
    })
}

#[test]
fn testGenerateNoIdNoName() -> TestResult {
    let dm = dm()?;
    let parent = new(PARENT_DUMMY, &[])?;
    expect_exception(ID_EXCEPTION, None, || {
        generate(&dm, parent, "", "").map(drop)
    })
}
