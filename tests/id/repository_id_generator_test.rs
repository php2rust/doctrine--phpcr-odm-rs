//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Id/RepositoryIdGeneratorTest.php

use php2rs_doctrine_phpcr_odm::id::{IdGenerator, RepositoryIdGenerator};
use php2rs_phpcr_phpcr::mocks::MockSession;

use super::{document, metadata};
use crate::support::prelude::*;

const REPOSITORY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Id\\ObjectRepositoryId";
const EXCEPTION: &str = "Exception";

/// The id from a repository whose `generateId()` answers for the id `moo`
/// and fails for each other.
fn generate(id: &str) -> TestResult<String> {
    let dm = mock_manager(MockSession::new())?;
    let cm = metadata();
    cm.update(|cm| cm.custom_repository_class_name = Some(REPOSITORY.to_owned()));
    let info = cm.info();
    let factory = dm.get_metadata_factory();
    factory.set_metadata_for(&info.name, Arc::new(cm)).unwrap();
    RepositoryIdGenerator.generate(&document(Value::Null, "", id)?, &info, &dm.0, None)
}

#[test]
fn testGenerate() -> TestResult {
    assert_eq!(generate("moo")?, "generatedid");
    Ok(())
}

#[test]
fn testGenerateNoIdException() -> TestResult {
    expect_exception(EXCEPTION, None, || generate("other").map(drop))
}
