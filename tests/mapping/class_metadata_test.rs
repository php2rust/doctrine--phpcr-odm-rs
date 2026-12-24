//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Mapping/ClassMetadataTest.php

use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_phpcr_odm::mapping::class_metadata::{GENERATOR_TYPE_ASSIGNED, MANY_TO_ONE};
use php2rs_doctrine_phpcr_odm::mapping::driver::AttributeDriver;
use php2rs_doctrine_phpcr_odm::mapping::{ClassMetadataInfo, Mapping};

use super::class_metadata;
use crate::support::prelude::*;

const PERSON: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Person";
const CUSTOMER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Customer";
const ADDRESS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Address";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\DocumentRepository";
const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_USER_REPOSITORY: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUserRepository";
const CMS_ADDRESS: &str = "Doctrine\\Tests\\Models\\CMS\\CmsAddress";
const REPOSITORY_EXCEPTION: &str = "PHPCR\\RepositoryException";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const OUT_OF_BOUNDS_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\OutOfBoundsException";

const SERIALIZED: &str = include_str!("../data/mapping/person.serialized.txt");
const OLD_SERIALIZED: &str = include_str!("../data/mapping/person.old.serialized.txt");

// Upstream's tests hand one object on with `@depends`. These functions give
// it in the state that each of them leaves behind.

/// The state after `testMapFieldWithId`.
fn with_id() -> TestResult<ClassMetadata> {
    let cm = class_metadata(PERSON);
    let mapping = Mapping::from([
        ("fieldName", Value::from("id")),
        ("id", Value::from(true)),
        ("strategy", Value::from("assigned")),
    ]);
    cm.update(|cm| cm.map_field(mapping, None))?;
    Ok(cm)
}

/// The state after `testMapField`.
fn with_fields() -> TestResult<ClassMetadata> {
    let cm = with_id()?;
    for (name, r#type) in [("username", "string"), ("created", "datetime")] {
        let mapping = Mapping::from([
            ("fieldName", Value::from(name)),
            ("property", Value::from(name)),
            ("type", Value::from(r#type)),
        ]);
        cm.update(|cm| cm.map_field(mapping, None))?;
    }
    Ok(cm)
}

/// The state after `testSerialize`.
fn complete() -> TestResult<ClassMetadata> {
    let cm = with_fields()?;
    // `testMapFieldWithInheritance` loads the attributes into the same object.
    AttributeDriver::new(Vec::new()).load_metadata_for_class(PERSON, &cm)?;
    cm.update(|cm| {
        cm.set_custom_repository_class_name(Some("DocumentRepository"))?;
        cm.set_versioned(Some("simple"))?;
        cm.set_translator(Some("attribute"));
        cm.map_field(
            Mapping::from([
                ("fieldName", Value::from("locale")),
                ("type", Value::from("locale")),
            ]),
            None,
        )?;
        cm.map_field(
            Mapping::from([
                ("fieldName", Value::from("translatedField")),
                ("type", Value::from("string")),
                ("translated", Value::from(true)),
                ("multivalue", Value::from(false)),
                ("nullable", Value::from(false)),
            ]),
            None,
        )?;
        cm.set_unique_node_type(true);
        cm.add_lifecycle_callback("callback", "postLoad")?;
        cm.is_mapped_superclass = true;
        Ok(())
    })
    .map(|()| cm)
}

#[test]
fn testGetTypeOfField() -> TestResult {
    let cmi = class_metadata(PERSON);
    assert_eq!(cmi.info().get_type_of_field("some_field"), None);
    cmi.update(|cmi| {
        cmi.field_mappings.push("some_field".to_owned());
        let mapping = Mapping::from([("type", Value::from("some_type"))]);
        cmi.mappings.insert("some_field".to_owned(), mapping);
    });
    let field_type = cmi.info().get_type_of_field("some_field");
    assert_eq!(field_type.as_deref(), Some("some_type"));
    Ok(())
}

#[test]
fn testClassName() {
    let cm = class_metadata(PERSON);
    assert_eq!(cm.info().name, PERSON);
}

#[test]
fn testIsValidNodename() {
    for name in ["", "a:b:c", "a:", ":a", ":", "x/y"] {
        let error = ClassMetadataInfo::is_valid_nodename(name).expect("an exception");
        assert!(is_a(&error, REPOSITORY_EXCEPTION), "{name}: {error:?}");
    }
    assert!(ClassMetadataInfo::is_valid_nodename("a:b").is_none());
    assert!(ClassMetadataInfo::is_valid_nodename("b").is_none());
}

#[test]
fn testMapFieldWithId() -> TestResult {
    let cm = with_id()?.info();
    assert!(cm.mappings.contains_key("id"));
    assert_equals(
        map([
            ("id", Value::from(true)),
            ("property", Value::from("id")),
            ("type", Value::from("string")),
            ("fieldName", Value::from("id")),
            ("multivalue", Value::from(false)),
            ("strategy", Value::from("assigned")),
            ("nullable", Value::from(false)),
        ]),
        &cm.mappings["id"],
    );
    assert_eq!(cm.identifier.as_deref(), Some("id"));
    assert_eq!(cm.id_generator, GENERATOR_TYPE_ASSIGNED);
    Ok(())
}

#[test]
fn testHasFieldNull() {
    assert!(!class_metadata(PERSON).info().has_field(None));
}

#[test]
fn testGetAssociationNonexisting() -> TestResult {
    let cm = class_metadata(PERSON).info();
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.get_association("nonexisting").map(drop)
    })
}

#[test]
fn testGetFieldNonexisting() -> TestResult {
    let cm = with_id()?.info();
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.get_field_mapping("nonexisting").map(drop)
    })
}

#[test]
fn testMapField() -> TestResult {
    let cm = with_fields()?.info();
    assert!(cm.mappings.contains_key("username"));
    assert!(cm.mappings.contains_key("created"));
    for (name, r#type) in [("username", "string"), ("created", "datetime")] {
        assert_equals(
            map([
                ("property", Value::from(name)),
                ("type", Value::from(r#type)),
                ("fieldName", Value::from(name)),
                ("multivalue", Value::from(false)),
                ("nullable", Value::from(false)),
            ]),
            &cm.mappings[name],
        );
    }
    Ok(())
}

/// Mapping should return translated fields.
#[test]
fn testMapFieldWithInheritance() -> TestResult {
    // Load parent document metadata.
    let cmp = with_id()?;
    let name = cmp.info().name.clone();
    AttributeDriver::new(Vec::new()).load_metadata_for_class(&name, &cmp)?;

    // Initialize subclass metadata.
    let cm = class_metadata(CUSTOMER);

    // Test that the translated field is being inherited.
    let mapping = Mapping::from([
        ("property", Value::from("translatedField")),
        ("fieldName", Value::from("translatedField")),
        ("translated", Value::from(true)),
    ]);
    cm.update(|cm| cm.map_field(mapping, Some(&cmp.info())))?;
    assert_eq!(cm.info().translatable_fields, ["translatedField"]);
    Ok(())
}

#[test]
fn testMapFieldWithoutNameThrowsException() -> TestResult {
    let cm = with_fields()?;
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.update(|cm| cm.map_field(Mapping::new(), None))
    })
}

#[test]
fn testMapNonExistingField() -> TestResult {
    let cm = with_fields()?;
    let mapping = Mapping::from([("fieldName", Value::from("notexisting"))]);
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.update(|cm| cm.map_field(mapping, None))
    })
}

#[test]
fn testMapChildInvalidName() -> TestResult {
    let cm = class_metadata(ADDRESS);
    let mapping = Mapping::from([
        ("fieldName", Value::from("child")),
        ("nodeName", Value::from("in/valid")),
    ]);
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.update(|cm| cm.map_child(mapping, None))
    })
}

#[test]
fn testMapChildrenInvalidFetchDepth() -> TestResult {
    let cm = class_metadata(PERSON);
    let mapping = Mapping::from([
        ("fieldName", Value::from("address")),
        ("fetchDepth", Value::from("invalid")),
    ]);
    expect_exception(MAPPING_EXCEPTION, None, || {
        cm.update(|cm| cm.map_children(mapping, None))
    })
}

#[test]
fn testReflectionProperties() -> TestResult {
    let cm = with_fields()?.info();
    assert!(cm.refl_fields.contains_key("username"));
    assert!(cm.refl_fields.contains_key("created"));
    Ok(())
}

#[test]
fn testNewInstance() -> TestResult {
    let cm = with_fields()?.info();
    let instance1 = Value::Object(cm.new_instance()?);
    let instance2 = Value::Object(cm.new_instance()?);
    assert_instance_of(PERSON, &instance1);
    assert_not_same(&instance1, &instance2);
    Ok(())
}

#[test]
fn testSerialize() -> TestResult {
    assert_eq!(complete()?.serialize(), SERIALIZED.trim_end());
    Ok(())
}

#[test]
fn testUnserialize() -> TestResult {
    let cm = ClassMetadata::unserialize(OLD_SERIALIZED.trim_end())?.expect("a ClassMetadata");
    let cm = cm.info();
    assert_eq!(cm.get_lifecycle_callbacks("postLoad"), ["callback"]);
    assert!(cm.is_mapped_superclass);
    assert_eq!(cm.versionable.as_deref(), Some("simple"));
    assert!(cm.unique_node_type);
    assert!(cm.inherit_mixins);
    let repository = cm.custom_repository_class_name.as_deref();
    assert_eq!(repository, Some(DOCUMENT_REPOSITORY));
    Ok(())
}

#[test]
fn testMapAssociationManyToOne() -> TestResult {
    let cm = class_metadata(PERSON);
    let mapping = Mapping::from([
        ("fieldName", Value::from("address")),
        ("targetDocument", Value::from(ADDRESS)),
    ]);
    cm.update(|cm| cm.map_many_to_one(mapping, None))?;
    let cm = cm.info();
    assert!(cm.mappings.contains_key("address"));
    assert_equals(
        map([
            ("fieldName", Value::from("address")),
            ("targetDocument", Value::from(ADDRESS)),
            ("sourceDocument", Value::from(PERSON)),
            ("type", Value::from(MANY_TO_ONE)),
            ("strategy", Value::from("weak")),
            ("cascade", Value::Null),
            ("property", Value::from("address")),
        ]),
        &cm.mappings["address"],
    );
    Ok(())
}

#[test]
fn testClassMetadataInstanceSerialization() -> TestResult {
    let cm = class_metadata(CMS_USER);

    // Test initial state
    let initial = cm.info();
    assert!(initial.refl_fields.is_empty());
    assert_eq!(initial.name, CMS_USER);
    assert_eq!(initial.parent_classes, [] as [String; 0]);
    assert_eq!(initial.reference_mappings, [] as [String; 0]);

    // Customize state
    let mapping = Mapping::from([
        ("fieldName", Value::from("address")),
        ("targetDocument", Value::from("CmsAddress")),
        ("mappedBy", Value::from("foo")),
    ]);
    cm.update(|cm| {
        cm.set_parent_classes(vec!["UserParent".to_owned()]);
        cm.set_custom_repository_class_name(Some("CmsUserRepository"))?;
        cm.set_node_type("foo:bar");
        cm.map_many_to_one(mapping, None)
    })?;
    assert_eq!(cm.info().reference_mappings.len(), 1);

    let cm = ClassMetadata::unserialize(&cm.serialize())?.expect("a ClassMetadata");
    cm.update(|cm| cm.wakeup_reflection(&RuntimeReflectionService))?;

    // Check state
    let cm = cm.info();
    assert!(!cm.refl_fields.is_empty());
    assert_eq!(cm.get_namespace(), "Doctrine\\Tests\\Models\\CMS");
    assert_eq!(cm.name, CMS_USER);
    assert_eq!(cm.parent_classes, ["UserParent"]);
    let repository = cm.custom_repository_class_name.as_deref();
    assert_eq!(repository, Some(CMS_USER_REPOSITORY));
    assert_eq!(cm.get_node_type(), "foo:bar");
    assert_equals(MANY_TO_ONE, cm.mappings["address"].get("type"));
    assert_eq!(cm.reference_mappings.len(), 1);
    assert!(cm.has_association("address"));
    assert_eq!(cm.get_association_target_class("address")?, CMS_ADDRESS);
    Ok(())
}

#[test]
fn testClassMetadataInstanceSerializationTranslationProperties() -> TestResult {
    let cm = ClassMetadata::unserialize(&complete()?.serialize())?.expect("a ClassMetadata");
    cm.update(|cm| cm.wakeup_reflection(&RuntimeReflectionService))?;

    // Check properties needed for translations
    let cm = cm.info();
    assert_eq!(cm.translator.as_deref(), Some("attribute"));
    assert!(
        cm.translatable_fields
            .iter()
            .any(|field| field == "translatedField")
    );
    assert_eq!(cm.locale_mapping.as_deref(), Some("locale"));
    Ok(())
}

/// It should throw an exception if given a child class FQN when the
/// metadata is for a leaf.
#[test]
fn testAssertValidChildClassesIsLeaf() -> TestResult {
    let cm = ClassMetadata::new(PERSON);
    let child_cm = ClassMetadata::new("stdClass").info();
    cm.update(|cm| cm.set_is_leaf(true));
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some("has been mapped as a leaf"),
        || cm.info().assert_valid_child_class(&child_cm),
    )
}

/// It should return early if the mapped child classes value is an empty
/// array (i.e. any child classes are permitted).
#[test]
fn testAssertValidChildClassesEmpty() -> TestResult {
    let cm = ClassMetadata::new(PERSON);
    let child_cm = ClassMetadata::new("stdClass").info();
    cm.update(|cm| cm.set_child_classes(Vec::new()));
    cm.info().assert_valid_child_class(&child_cm)
}

/// It should return early if the given class is an allowed child class.
#[test]
fn testAssertValidChildClassesAllowed() -> TestResult {
    let cm = ClassMetadata::new(PERSON);
    cm.update(|cm| cm.set_child_classes(vec!["stdClass".to_owned()]));
    let child_cm = class_metadata("stdClass").info();
    cm.info().assert_valid_child_class(&child_cm)
}

/// It should return early if the given class is an instance of an allowed
/// class.
#[test]
fn testAssertValidChildClassInstance() -> TestResult {
    let cm = class_metadata(PERSON);
    let child_cm = class_metadata(CUSTOMER).info();
    cm.update(|cm| cm.set_child_classes(vec![PERSON.to_owned()]));
    cm.info().assert_valid_child_class(&child_cm)
}

/// It should return early if the given class implements an allowed
/// interface.
#[test]
fn testAssertValidChildClassInterface() -> TestResult {
    let cm = class_metadata(PERSON);
    let child_cm = class_metadata("ArrayAccess").info();
    cm.update(|cm| cm.set_child_classes(vec!["ArrayAccess".to_owned()]));
    cm.info().assert_valid_child_class(&child_cm)
}

/// It should throw an exception if the given class is not allowed.
#[test]
fn testAssertValidChildClassesNotAllowed() -> TestResult {
    let cm = class_metadata(PERSON);
    let child_cm = class_metadata("stdClass").info();
    cm.update(|cm| cm.set_child_classes(vec![PERSON.to_owned()]));
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some("does not allow children of type \"stdClass\""),
        || cm.info().assert_valid_child_class(&child_cm),
    )
}
