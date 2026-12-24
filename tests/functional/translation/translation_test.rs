//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/Translation/TranslationTest.php

use php2rs_doctrine_phpcr_odm::mapping::ClassMetadataFactory;
use php2rs_doctrine_phpcr_odm::translation::{LOCALE_NAMESPACE, LOCALE_NAMESPACE_URI};

use crate::support::prelude::*;

const ARTICLE: &str = "Doctrine\\Tests\\Models\\Translation\\Article";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const NO_LOCALE_PROPERTY_ARTICLE: &str =
    "Doctrine\\Tests\\Models\\Translation\\NoLocalePropertyArticle";

struct Fixture {
    dm: Dm,
    workspace: Arc<dyn WorkspaceInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let workspace = dm.get_phpcr_session().get_workspace()?;
    Ok(Fixture { dm, workspace })
}

#[test]
fn testVariantNamespaceRegistered() -> TestResult {
    let t = set_up()?;
    let nr = t.workspace.get_namespace_registry()?;
    assert_eq!(nr.get_uri(LOCALE_NAMESPACE)?, LOCALE_NAMESPACE_URI);
    Ok(())
}

/// Test the attributes pertaining to translations are correctly loaded.
#[test]
fn testLoadAttributes() -> TestResult {
    let t = set_up()?;
    let factory = ClassMetadataFactory::new(&t.dm.0);
    let metadata = metadata_for(&factory, ARTICLE)?;
    assert_field_metadata_equals(false, &metadata, "author");
    assert_field_metadata_equals(false, &metadata, "publishDate");
    assert_field_metadata_equals(true, &metadata, "topic");
    assert_field_metadata_equals(true, &metadata, "text");
    assert_field_metadata_equals(true, &metadata, "assoc");
    assert_eq!(metadata.info().translator.as_deref(), Some("attribute"));
    assert_eq!(metadata.info().locale_mapping.as_deref(), Some("locale"));
    Ok(())
}

/// Test loading of a translatable document missing the Locale attribute.
#[test]
fn testLoadMissingLocaleAttribute() -> TestResult {
    let t = set_up()?;
    let factory = ClassMetadataFactory::new(&t.dm.0);
    expect_exception(MAPPING_EXCEPTION, None, || {
        metadata_for(&factory, NO_LOCALE_PROPERTY_ARTICLE)?;
        Ok(())
    })?;
    Ok(())
}

fn assert_field_metadata_equals(expected: bool, metadata: &ClassMetadata, field: &str) {
    let info = metadata.info();
    assert_equals(expected, info.mappings[field].get("translated"));
}
