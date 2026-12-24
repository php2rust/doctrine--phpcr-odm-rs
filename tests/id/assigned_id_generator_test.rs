//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Id/AssignedIdGeneratorTest.php

use php2rs_doctrine_phpcr_odm::id::{AssignedIdGenerator, IdGenerator};
use php2rs_phpcr_phpcr::mocks::MockSession;

use super::{document, metadata};
use crate::support::prelude::*;

const ID_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Id\\IdException";

fn generate(id: &str) -> TestResult<String> {
    let dm = mock_manager(MockSession::new())?;
    let document = document(Value::Null, "", id)?;
    AssignedIdGenerator.generate(&document, &metadata().info(), &dm.0, None)
}

#[test]
fn testGenerate() -> TestResult {
    assert_eq!(generate("moo")?, "moo");
    Ok(())
}

#[test]
fn testGenerateNoIdException() -> TestResult {
    expect_exception(ID_EXCEPTION, None, || generate("").map(drop))
}
