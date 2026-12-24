//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Id/IdGeneratorTest.php

use php2rs_doctrine_phpcr_odm::id;
use php2rs_doctrine_phpcr_odm::mapping::class_metadata::{
    GENERATOR_TYPE_ASSIGNED, GENERATOR_TYPE_AUTO, GENERATOR_TYPE_PARENT, GENERATOR_TYPE_REPOSITORY,
};

use crate::support::prelude::*;

const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

/// The type of the generator: `Debug` writes its name.
fn generator(r#type: i64) -> TestResult<String> {
    id::create(r#type).map(|generator| format!("{generator:?}"))
}

#[test]
fn testCreateGeneratorTypeAssigned() -> TestResult {
    assert_eq!(generator(GENERATOR_TYPE_ASSIGNED)?, "AssignedIdGenerator");
    Ok(())
}

#[test]
fn testCreateGeneratorTypeRepository() -> TestResult {
    assert_eq!(
        generator(GENERATOR_TYPE_REPOSITORY)?,
        "RepositoryIdGenerator"
    );
    Ok(())
}

#[test]
fn testCreateGeneratorTypeParent() -> TestResult {
    assert_eq!(generator(GENERATOR_TYPE_PARENT)?, "ParentIdGenerator");
    Ok(())
}

#[test]
fn testCreateGeneratorTypeAuto() -> TestResult {
    assert_eq!(generator(GENERATOR_TYPE_AUTO)?, "AutoIdGenerator");
    Ok(())
}

#[test]
fn testCreateException() -> TestResult {
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || generator(42).map(drop))
}
