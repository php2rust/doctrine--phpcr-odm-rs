//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Mapping/ClassMetadataFactoryTest.php

use std::any::Any;

use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;
use php2rs_doctrine_persistence::mapping::driver::{Included, PHPDriver, register_mapping_file};
use php2rs_doctrine_phpcr_odm::mapping::{ClassMetadataFactory, ClassMetadataInfo, Mapping};

use super::{model, model_attribute_driver};
use crate::support::prelude::*;

const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";

/// `Doctrine\Tests\ODM\PHPCR\Mapping\Model\$name`.
fn class(name: &str) -> String {
    format!("Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\{name}")
}

/// `getMetadataFor()`.
fn get_metadata_for(dm: &Dm, fqn: &str) -> TestResult<Arc<ClassMetadata>> {
    let configuration = dm.get_configuration();
    configuration.set_metadata_driver_impl(Arc::new(model_attribute_driver()), true);
    metadata_for(&ClassMetadataFactory::new(&dm.0), fqn)
}

/// The metadata of a class of the `Model` folder.
fn model_metadata(name: &str) -> TestResult<Arc<ClassMetadataInfo>> {
    get_metadata_for(&create_document_manager()?, &class(name)).map(|meta| meta.info())
}

#[test]
fn testNotMappedThrowsException() -> TestResult {
    let dm = create_document_manager()?;
    let cmf = ClassMetadataFactory::new(&dm.0);
    expect_exception(MAPPING_EXCEPTION, None, || {
        metadata_for(&cmf, "unknown").map(drop)
    })
}

#[test]
fn testGetMapping() -> TestResult {
    let dm = create_document_manager()?;
    let cmf = ClassMetadataFactory::new(&dm.0);
    let cm = Arc::new(ClassMetadata::new("stdClass"));
    AbstractClassMetadataFactory::set_metadata_for(&cmf, "stdClass", Arc::clone(&cm));
    assert!(AbstractClassMetadataFactory::has_metadata_for(
        &cmf, "stdClass"
    ));
    assert!(Arc::ptr_eq(&cm, &metadata_for(&cmf, "stdClass")?));
    Ok(())
}

#[test]
fn testGetAllMetadata() -> TestResult {
    let dm = create_document_manager()?;
    let folder = model("php");
    let file = format!(
        "{folder}/{}.php",
        class("VersionableMappingObject").replace('\\', ".")
    );
    register_mapping_file(
        &file,
        Arc::new(|metadata| {
            let metadata: Option<&dyn Any> = metadata.map(|metadata| metadata as _);
            if let Some(metadata) = metadata.and_then(|any| any.downcast_ref::<ClassMetadata>()) {
                metadata.update(|metadata| {
                    metadata.set_versioned(Some("simple"))?;
                    let id = Mapping::from([
                        ("fieldName", Value::from("id")),
                        ("id", Value::from(true)),
                    ]);
                    metadata.map_id(id, None)
                })?;
            }
            Ok(Included::Value(Value::from(1)))
        }),
    );
    let configuration = dm.get_configuration();
    configuration.set_metadata_driver_impl(Arc::new(PHPDriver::new(vec![folder])), true);
    let cmf = ClassMetadataFactory::new(&dm.0);
    let cm = Arc::new(ClassMetadata::new("stdClass"));
    AbstractClassMetadataFactory::set_metadata_for(&cmf, "stdClass", cm);
    // Upstream only looks at the type of the answer.
    let metadata = AbstractClassMetadataFactory::get_all_metadata(&cmf)?;
    let last = metadata.last().map(|class| class.info().name.clone());
    assert_eq!(last, Some(class("VersionableMappingObject")));
    Ok(())
}

#[test]
fn testLoadMetadataReferenceableChildOverriddenAsFalse() -> TestResult {
    expect_exception(MAPPING_EXCEPTION, None, || {
        model_metadata("ReferenceableChildReferenceableFalseMappingObject").map(drop)
    })
}

#[test]
fn testLoadMetadataDefaults() -> TestResult {
    let meta = model_metadata("DefaultMappingObject")?;
    assert!(!meta.referenceable);
    assert_eq!(meta.translator, None);
    assert_eq!(meta.node_type, "nt:unstructured");
    assert_eq!(meta.versionable, None);
    assert_eq!(meta.custom_repository_class_name, None);
    Ok(())
}

#[test]
fn testLoadMetadataClassInheritanceChild() -> TestResult {
    let meta = model_metadata("ClassInheritanceChildMappingObject")?;
    assert!(meta.referenceable);
    assert_eq!(meta.translator.as_deref(), Some("foo"));
    assert_eq!(meta.node_type, "nt:test");
    assert_eq!(meta.mixins, ["mix:foo", "mix:bar"]);
    assert_eq!(meta.versionable.as_deref(), Some("simple"));
    assert_equals(
        class("DocumentRepository"),
        &meta.custom_repository_class_name,
    );
    Ok(())
}

#[test]
fn testLoadInheritedMixins() -> TestResult {
    let meta = model_metadata("InheritedMixinMappingObject")?;
    assert_eq!(meta.mixins.len(), 2);
    assert!(meta.mixins.iter().any(|mixin| mixin == "mix:lastModified"));
    assert!(meta.mixins.iter().any(|mixin| mixin == "mix:title"));
    Ok(())
}

#[test]
fn testLoadMetadataClassInheritanceChildCanOverride() -> TestResult {
    let meta = model_metadata("ClassInheritanceChildOverridesMappingObject")?;
    assert!(meta.referenceable);
    assert_eq!(meta.translator.as_deref(), Some("bar"));
    assert_eq!(meta.node_type, "nt:test-override");
    assert_eq!(meta.mixins, ["mix:baz"]);
    assert_eq!(meta.versionable.as_deref(), Some("full"));
    assert_equals(
        class("BarfooRepository"),
        &meta.custom_repository_class_name,
    );
    Ok(())
}

#[test]
fn testValidateUuidNotReferenceable() -> TestResult {
    expect_exception(MAPPING_EXCEPTION, Some("is not referenceable"), || {
        model_metadata("UuidMappingObjectNotReferenceable").map(drop)
    })
}

#[test]
fn testValidateTranslatableNoStrategy() -> TestResult {
    expect_exception(MAPPING_EXCEPTION, None, || {
        model_metadata("TranslatorMappingObjectNoStrategy").map(drop)
    })
}

#[test]
fn testValidateChildClassesIfLeafConflict() -> TestResult {
    let message = format!(
        "Cannot map a document as a leaf and define child classes for \"{}\"",
        class("ChildClassesAndLeafObject")
    );
    expect_exception(MAPPING_EXCEPTION, Some(&message), || {
        model_metadata("ChildClassesAndLeafObject").map(drop)
    })
}

#[test]
fn testValidateTranslatable() -> TestResult {
    model_metadata("TranslatorMappingObject").map(drop)
}

#[test]
fn testLoadClassMetadataEvent() -> TestResult {
    let dm = create_document_manager()?;
    let listener = Arc::new(Listener::default());
    let events = dm.get_event_manager();
    events.add_event_listener(&[event::LOAD_CLASS_METADATA], Arc::clone(&listener) as _);

    let meta = get_metadata_for(&dm, &class("DefaultMappingObject"))?;
    let (listener_dm, listener_meta) = listener.loaded.lock().unwrap().clone().expect("a call");
    assert!(same(&dm.0, &listener_dm));
    assert!(same(&meta, &listener_meta));
    Ok(())
}
