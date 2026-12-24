//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Versioning/AttributesTest.php

use php2rs_doctrine_phpcr_odm::mapping::ClassMetadataFactory;

use crate::support::prelude::*;

const VERSIONABLE_ARTICLE: &str = "Doctrine\\Tests\\Models\\Versioning\\VersionableArticle";
const NON_VERSIONABLE_ARTICLE: &str = "Doctrine\\Tests\\Models\\Versioning\\NonVersionableArticle";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const INVALID_VERSIONABLE_ARTICLE: &str =
    "Doctrine\\Tests\\Models\\Versioning\\InvalidVersionableArticle";
const INCONSISTENT_VERSIONABLE_ARTICLE: &str =
    "Doctrine\\Tests\\Models\\Versioning\\InconsistentVersionableArticle";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    Ok(Fixture { dm })
}

/// Test the attributes pertaining to versioning are correctly loaded.
#[test]
fn testLoadAttributes() -> TestResult {
    let t = set_up()?;
    let factory = ClassMetadataFactory::new(&t.dm.0);
    // Check the attribute is correctly read if it is present
    let metadata = metadata_for(&factory, VERSIONABLE_ARTICLE)?;
    assert_eq!(metadata.info().versionable.as_deref(), Some("simple"));
    // Check the attribute is not set if it is not present
    let metadata = metadata_for(&factory, NON_VERSIONABLE_ARTICLE)?;
    assert_eq!(metadata.info().versionable, None);
    Ok(())
}

/// Test that using an invalid versionable attribute will not work.
#[test]
fn testLoadInvalidAttributes() -> TestResult {
    let t = set_up()?;
    let factory = ClassMetadataFactory::new(&t.dm.0);
    expect_exception(MAPPING_EXCEPTION, None, || {
        metadata_for(&factory, INVALID_VERSIONABLE_ARTICLE)?;
        Ok(())
    })?;
    Ok(())
}

/// Test that using the Version attribute on non-versionable documents will not work.
#[test]
fn testLoadInconsistentAttributes() -> TestResult {
    let t = set_up()?;
    let factory = ClassMetadataFactory::new(&t.dm.0);
    expect_exception(MAPPING_EXCEPTION, None, || {
        metadata_for(&factory, INCONSISTENT_VERSIONABLE_ARTICLE)?;
        Ok(())
    })?;
    Ok(())
}
