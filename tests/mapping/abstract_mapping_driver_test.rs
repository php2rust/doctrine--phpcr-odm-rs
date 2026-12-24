//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Mapping/AbstractMappingDriverTest.php tests/Doctrine/Tests/ODM/PHPCR/Mapping/AttributeDriverTest.php tests/Doctrine/Tests/ODM/PHPCR/Mapping/XmlDriverTest.php tests/Doctrine/Tests/ODM/PHPCR/Mapping/YamlDriverTest.php

use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_phpcr_odm::mapping::driver::{AttributeDriver, XmlDriver, YamlDriver};
use php2rs_doctrine_phpcr_odm::mapping::{ClassMetadataFactory, ClassMetadataInfo};

use super::{class_metadata, model, model_attribute_driver};
use crate::support::models;
use crate::support::prelude::*;

const CLASS_INHERITANCE_CHILD_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ClassInheritanceChildMappingObject";
const MAPPING_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingException";
const FIELD_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\FieldMappingObject";
const CMS_ARTICLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticle";
const NODENAME_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\NodenameMappingObject";
const PARENT_DOCUMENT_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ParentDocumentMappingObject";
const DEPTH_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\DepthMappingObject";
const PARENT_WITH_PRIVATE_PROPERTY_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ParentWithPrivatePropertyObject";
const PARENT_PRIVATE_PROPERTY_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ParentPrivatePropertyMappingObject";
const CHILD_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ChildMappingObject";
const CHILDREN_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ChildrenMappingObject";
const REPOSITORY_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\RepositoryMappingObject";
const DOCUMENT_REPOSITORY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\DocumentRepository";
const VERSIONABLE_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\VersionableMappingObject";
const REFERENCEABLE_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ReferenceableMappingObject";
const UNIQUE_NODE_TYPE_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\UniqueNodeTypeMappingObject";
const NODE_TYPE_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\NodeTypeMappingObject";
const MAPPED_SUPERCLASS_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\MappedSuperclassMappingObject";
const CLASS_INHERITANCE_PARENT_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ClassInheritanceParentMappingObject";
const NODE_MAPPING_OBJECT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\NodeMappingObject";
const REFERENCE_ONE_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ReferenceOneMappingObject";
const REFERENCE_MANY_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ReferenceManyMappingObject";
const REFERRERS_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ReferrersMappingObject";
const TRANSLATOR_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\TranslatorMappingObject";
const MIXIN_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\MixinMappingObject";
const REPLACE_MIXIN_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ReplaceMixinMappingObject";
const LIFECYCLE_CALLBACK_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\LifecycleCallbackMappingObject";
const STRING_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\StringMappingObject";
const STRING_EXTENDED_MAPPING_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\StringExtendedMappingObject";
const UUID_MAPPING_OBJECT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\UuidMappingObject";
const CHILD_CLASSES_OBJECT: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\ChildClassesObject";
const IS_LEAF_OBJECT: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\IsLeafObject";

/// `loadDriver()` of `AttributeDriverTest`, `XmlDriverTest` and
/// `YamlDriverTest`.
#[derive(Clone, Copy, Debug)]
enum Driver {
    Attribute,
    Xml,
    Yaml,
}

impl Driver {
    fn load(self) -> Arc<dyn MappingDriver> {
        models::register();
        match self {
            Self::Attribute => Arc::new(AttributeDriver::new(Vec::new())),
            Self::Xml => Arc::new(XmlDriver::create(vec![model("xml")])),
            Self::Yaml => Arc::new(YamlDriver::create(vec![model("yml")])),
        }
    }

    /// `loadDriverForTestMappingDocuments()`.
    fn load_for_test_mapping_documents(self) -> Arc<dyn MappingDriver> {
        models::register();
        match self {
            Self::Attribute => Arc::new(model_attribute_driver()),
            Self::Xml | Self::Yaml => self.load(),
        }
    }
}

fn load_metadata_for_class_name(
    driver: Driver,
    class_name: &str,
) -> TestResult<Arc<ClassMetadataInfo>> {
    let class = class_metadata(class_name);
    driver.load().load_metadata_for_class(class_name, &class)?;
    Ok(class.info())
}

/// The metadata of `ClassInheritanceChildMappingObject`, with the
/// identifier of its parent.
fn load_child(driver: Driver) -> TestResult<Arc<ClassMetadataInfo>> {
    let parent = load_metadata_for_class_name(driver, CLASS_INHERITANCE_PARENT_MAPPING_OBJECT)?;
    let identifier = parent.identifier.as_deref().expect("an identifier");
    let child = class_metadata(CLASS_INHERITANCE_CHILD_MAPPING_OBJECT);
    child.update(|child| child.map_id(parent.mappings[identifier].clone(), Some(&parent)))?;
    driver
        .load()
        .load_metadata_for_class(CLASS_INHERITANCE_CHILD_MAPPING_OBJECT, &child)?;
    Ok(child.info())
}

/// The metadata from a `ClassMetadataFactory` with the driver.
fn metadata_from_factory(driver: Driver, class_name: &str) -> TestResult<Arc<ClassMetadataInfo>> {
    let dm = create_document_manager()?;
    dm.get_configuration()
        .set_metadata_driver_impl(driver.load(), true);
    let factory = ClassMetadataFactory::new(&dm.0);
    metadata_for(&factory, class_name).map(|class| class.info())
}

#[rstest]
fn testLoadMetadataForNonDocumentThrowsException(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = class_metadata("stdClass");
    expect_exception(MAPPING_EXCEPTION, None, || {
        driver.load().load_metadata_for_class("stdClass", &class)
    })?;
    Ok(())
}

#[rstest]
fn testGetAllClassNamesIsIdempotent(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let original = driver
        .load_for_test_mapping_documents()
        .get_all_class_names()?;
    let after_test_reset = driver
        .load_for_test_mapping_documents()
        .get_all_class_names()?;
    assert_eq!(original, after_test_reset);
    Ok(())
}

#[rstest]
fn testGetAllClassNamesReturnsAlreadyLoadedClassesIfAppropriate(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let classes = driver
        .load_for_test_mapping_documents()
        .get_all_class_names()?;
    assert!(classes.iter().any(|class| class == FIELD_MAPPING_OBJECT));
    Ok(())
}

#[rstest]
fn testGetAllClassNamesReturnsOnlyTheAppropriateClasses(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let classes = driver
        .load_for_test_mapping_documents()
        .get_all_class_names()?;
    assert!(!classes.iter().any(|class| class == CMS_ARTICLE));
    Ok(())
}

#[rstest]
fn testLoadFieldMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_count(12, &class.field_mappings)?;
    assert!(class.mappings.contains_key("string"));
    assert_equals("string", class.mappings["string"].get("type"));
    assert!(class.mappings.contains_key("binary"));
    assert_equals("binary", class.mappings["binary"].get("type"));
    assert!(class.mappings.contains_key("long"));
    assert_equals("long", class.mappings["long"].get("type"));
    assert!(class.mappings.contains_key("int"));
    assert_equals("long", class.mappings["int"].get("type"));
    assert!(class.mappings.contains_key("decimal"));
    assert_equals("decimal", class.mappings["decimal"].get("type"));
    assert!(class.mappings.contains_key("double"));
    assert_equals("double", class.mappings["double"].get("type"));
    assert!(class.mappings.contains_key("float"));
    assert_equals("double", class.mappings["float"].get("type"));
    assert!(class.mappings.contains_key("date"));
    assert_equals("date", class.mappings["date"].get("type"));
    assert!(class.mappings.contains_key("boolean"));
    assert_equals("boolean", class.mappings["boolean"].get("type"));
    assert!(class.mappings.contains_key("name"));
    assert_equals("name", class.mappings["name"].get("type"));
    assert!(class.mappings.contains_key("path"));
    assert_equals("path", class.mappings["path"].get("type"));
    assert!(class.mappings.contains_key("uri"));
    assert_equals("uri", class.mappings["uri"].get("type"));
    Ok(())
}

#[rstest]
fn testIdentifier(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("id", &class.identifier);
    Ok(())
}

#[rstest]
fn testStringFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("string", class.mappings["string"].get("property"));
    assert_equals("string", class.mappings["string"].get("type"));
    Ok(())
}

#[rstest]
fn testBinaryFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("binary", class.mappings["binary"].get("property"));
    assert_equals("binary", class.mappings["binary"].get("type"));
    Ok(())
}

#[rstest]
fn testLongFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("long", class.mappings["long"].get("property"));
    assert_equals("long", class.mappings["long"].get("type"));
    Ok(())
}

#[rstest]
fn testIntFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("int", class.mappings["int"].get("property"));
    assert_equals("long", class.mappings["int"].get("type"));
    Ok(())
}

#[rstest]
fn testDecimalFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("decimal", class.mappings["decimal"].get("property"));
    assert_equals("decimal", class.mappings["decimal"].get("type"));
    Ok(())
}

#[rstest]
fn testDoubleFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("double", class.mappings["double"].get("property"));
    assert_equals("double", class.mappings["double"].get("type"));
    Ok(())
}

#[rstest]
fn testFloatFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("float", class.mappings["float"].get("property"));
    assert_equals("double", class.mappings["float"].get("type"));
    Ok(())
}

#[rstest]
fn testDateFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("date", class.mappings["date"].get("property"));
    assert_equals("date", class.mappings["date"].get("type"));
    Ok(())
}

#[rstest]
fn testBooleanFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("boolean", class.mappings["boolean"].get("property"));
    assert_equals("boolean", class.mappings["boolean"].get("type"));
    Ok(())
}

#[rstest]
fn testNameFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("name", class.mappings["name"].get("property"));
    assert_equals("name", class.mappings["name"].get("type"));
    Ok(())
}

#[rstest]
fn testPathFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("path", class.mappings["path"].get("property"));
    assert_equals("path", class.mappings["path"].get("type"));
    Ok(())
}

#[rstest]
fn testUriFieldMappings(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, FIELD_MAPPING_OBJECT)?;
    assert_equals("uri", class.mappings["uri"].get("property"));
    assert_equals("uri", class.mappings["uri"].get("type"));
    Ok(())
}

#[rstest]
fn testLoadNodenameMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, NODENAME_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testNodenameMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, NODENAME_MAPPING_OBJECT)?;
    assert_equals("namefield", &class.nodename);
    Ok(())
}

#[rstest]
fn testLoadParentDocumentMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, PARENT_DOCUMENT_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testParentDocumentMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, PARENT_DOCUMENT_MAPPING_OBJECT)?;
    assert_equals("parent", &class.parent_mapping);
    Ok(())
}

#[rstest]
fn testLoadDepthMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, DEPTH_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testDepthMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, DEPTH_MAPPING_OBJECT)?;
    assert_same("depth", &class.depth_mapping);
    Ok(())
}

#[rstest]
fn testParentWithPrivatePropertyMapping(
    #[values(Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, PARENT_WITH_PRIVATE_PROPERTY_OBJECT)?;
    assert_same("foo", class.mappings["foo"].get("property"));
    assert_same("string", class.mappings["foo"].get("type"));
    let class = load_metadata_for_class_name(driver, PARENT_PRIVATE_PROPERTY_MAPPING_OBJECT)?;
    assert!(class.identifier.is_some());
    assert_eq!(class.field_mappings, [] as [String; 0]);
    let class = metadata_from_factory(driver, PARENT_PRIVATE_PROPERTY_MAPPING_OBJECT)?;
    assert_equals("foo", class.mappings["foo"].get("property"));
    assert_equals("string", class.mappings["foo"].get("type"));
    Ok(())
}

#[rstest]
fn testLoadChildMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, CHILD_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testChildMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, CHILD_MAPPING_OBJECT)?;
    assert_count(2, &class.child_mappings)?;
    assert!(class.mappings.contains_key("child1"));
    assert_same("first", class.mappings["child1"].get("nodeName"));
    assert!(class.mappings.contains_key("child2"));
    assert_same("second", class.mappings["child2"].get("nodeName"));
    Ok(())
}

#[rstest]
fn testLoadChildrenMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, CHILDREN_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testChildrenMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, CHILDREN_MAPPING_OBJECT)?;
    assert_count(2, &class.children_mappings)?;
    assert!(class.mappings.contains_key("all"));
    assert!(class.mappings["all"].get("filter").is_null());
    assert!(class.mappings.contains_key("some"));
    assert_same(list(["*some*"]), class.mappings["some"].get("filter"));
    assert_same(2, class.mappings["some"].get("fetchDepth"));
    assert_same(3, class.mappings["some"].get("cascade"));
    Ok(())
}

#[rstest]
fn testLoadRepositoryMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REPOSITORY_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testRepositoryMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REPOSITORY_MAPPING_OBJECT)?;
    assert_same(DOCUMENT_REPOSITORY, &class.custom_repository_class_name);
    assert_same(true, class.is_id_generator_repository());
    Ok(())
}

#[rstest]
fn testLoadVersionableMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, VERSIONABLE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testVersionableMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, VERSIONABLE_MAPPING_OBJECT)?;
    assert_same("simple", &class.versionable);
    assert_same("versionName", &class.version_name_field);
    assert_same("versionCreated", &class.version_created_field);
    Ok(())
}

#[rstest]
fn testLoadReferenceableMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REFERENCEABLE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testReferenceableMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REFERENCEABLE_MAPPING_OBJECT)?;
    assert_same(true, class.referenceable);
    Ok(())
}

#[rstest]
fn testLoadUniqueNodeTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, UNIQUE_NODE_TYPE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testUniqueNodeTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, UNIQUE_NODE_TYPE_MAPPING_OBJECT)?;
    assert_same(true, class.unique_node_type);
    Ok(())
}

#[rstest]
fn testLoadNodeTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, NODE_TYPE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testNodeTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, NODE_TYPE_MAPPING_OBJECT)?;
    assert_same("nt:test", &class.node_type);
    Ok(())
}

#[rstest]
fn testLoadMappedSuperclassTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, MAPPED_SUPERCLASS_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testMappedSuperclassTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, MAPPED_SUPERCLASS_MAPPING_OBJECT)?;
    assert_same(true, class.is_mapped_superclass);
    assert_same("phpcr:test", &class.node_type);
    assert_same(DOCUMENT_REPOSITORY, &class.custom_repository_class_name);
    assert_same("children", &class.translator);
    assert_same(list(["mix:one", "mix:two"]), &class.mixins);
    assert_same("simple", &class.versionable);
    assert_same(true, class.referenceable);
    assert_same("id", &class.identifier);
    Ok(())
}

#[rstest]
fn testLoadMappedSuperclassChildTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_child(driver).map(drop)
}

#[rstest]
fn testMappedSuperclassChildTypeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_child(driver)?;
    assert_same("id", &class.identifier);
    Ok(())
}

#[rstest]
fn testLoadNodeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, NODE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testNodeMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, NODE_MAPPING_OBJECT)?;
    assert_same("node", &class.node);
    Ok(())
}

#[rstest]
fn testLoadReferenceOneMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REFERENCE_ONE_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testReferenceOneMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REFERENCE_ONE_MAPPING_OBJECT)?;
    assert_count(2, &class.reference_mappings)?;
    assert!(class.mappings.contains_key("referenceOneWeak"));
    assert_count(2, class.get_association_names())?;
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        class.get_association_target_class("referenceOneWeak")?,
    );
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        class.get_association_target_class("referenceOneHard")?,
    );
    let reference_one_weak = &class.mappings["referenceOneWeak"];
    assert_equals("referenceOneWeak", reference_one_weak.get("fieldName"));
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        reference_one_weak.get("targetDocument"),
    );
    assert_equals("weak", reference_one_weak.get("strategy"));
    assert_equals(
        REFERENCE_ONE_MAPPING_OBJECT,
        reference_one_weak.get("sourceDocument"),
    );
    assert_equals(4, reference_one_weak.get("type"));
    let reference_one_hard = &class.mappings["referenceOneHard"];
    assert_equals("referenceOneHard", reference_one_hard.get("fieldName"));
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        reference_one_hard.get("targetDocument"),
    );
    assert_equals("hard", reference_one_hard.get("strategy"));
    assert_equals(
        REFERENCE_ONE_MAPPING_OBJECT,
        reference_one_hard.get("sourceDocument"),
    );
    assert_equals(4, reference_one_hard.get("type"));
    Ok(())
}

#[rstest]
fn testLoadReferenceManyMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REFERENCE_MANY_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testReferenceManyMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REFERENCE_MANY_MAPPING_OBJECT)?;
    assert_count(2, &class.reference_mappings)?;
    assert!(class.mappings.contains_key("referenceManyWeak"));
    assert_count(2, class.get_association_names())?;
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        class.get_association_target_class("referenceManyWeak")?,
    );
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        class.get_association_target_class("referenceManyHard")?,
    );
    let reference_many_weak = &class.mappings["referenceManyWeak"];
    assert_equals("referenceManyWeak", reference_many_weak.get("fieldName"));
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        reference_many_weak.get("targetDocument"),
    );
    assert_equals("weak", reference_many_weak.get("strategy"));
    assert_equals(
        REFERENCE_MANY_MAPPING_OBJECT,
        reference_many_weak.get("sourceDocument"),
    );
    assert_equals(8, reference_many_weak.get("type"));
    let reference_many_hard = &class.mappings["referenceManyHard"];
    assert_equals("referenceManyHard", reference_many_hard.get("fieldName"));
    assert_equals(
        "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\myDocument",
        reference_many_hard.get("targetDocument"),
    );
    assert_equals("hard", reference_many_hard.get("strategy"));
    assert_equals(
        REFERENCE_MANY_MAPPING_OBJECT,
        reference_many_hard.get("sourceDocument"),
    );
    assert_equals(8, reference_many_hard.get("type"));
    Ok(())
}

#[rstest]
fn testLoadReferrersMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REFERRERS_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testReferrersMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REFERRERS_MAPPING_OBJECT)?;
    let filtered = &class.mappings["filteredReferrers"];
    assert_equals("referrers", filtered.get("type"));
    assert_equals("filteredReferrers", filtered.get("fieldName"));
    assert_equals("referenceManyWeak", filtered.get("referencedBy"));
    Ok(())
}

#[rstest]
fn testMixedReferrersMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REFERRERS_MAPPING_OBJECT)?;
    let all = &class.mappings["allReferrers"];
    assert_equals("mixedreferrers", all.get("type"));
    assert_equals("allReferrers", all.get("fieldName"));
    assert!(all.get("referenceType").is_null());
    let hard = &class.mappings["hardReferrers"];
    assert_equals("mixedreferrers", hard.get("type"));
    assert_equals("hardReferrers", hard.get("fieldName"));
    assert_equals("hard", hard.get("referenceType"));
    let weak = &class.mappings["weakReferrers"];
    assert_equals("mixedreferrers", weak.get("type"));
    assert_equals("weakReferrers", weak.get("fieldName"));
    assert_equals("weak", weak.get("referenceType"));
    Ok(())
}

#[rstest]
fn testLoadTranslatorMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, TRANSLATOR_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testTranslatorMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, TRANSLATOR_MAPPING_OBJECT)?;
    assert_equals("attribute", &class.translator);
    assert_equals("doclocale", &class.locale_mapping);
    assert_count(2, &class.translatable_fields)?;
    assert_contains("topic", &class.translatable_fields)?;
    assert_contains("image", &class.translatable_fields)?;
    Ok(())
}

#[rstest]
fn testLoadMixinMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, MIXIN_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testMixinMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, MIXIN_MAPPING_OBJECT)?;
    assert_count(1, &class.mixins)?;
    assert_contains("mix:lastModified", &class.mixins)?;
    Ok(())
}

#[rstest]
fn testLoadReplaceMixinMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, REPLACE_MIXIN_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testReplaceMixinMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, REPLACE_MIXIN_MAPPING_OBJECT)?;
    assert_count(1, &class.mixins)?;
    assert_contains("mix:lastModified", &class.mixins)?;
    Ok(())
}

#[rstest]
fn testLoadLifecycleCallbackMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, LIFECYCLE_CALLBACK_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testLifecycleCallbackMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, LIFECYCLE_CALLBACK_MAPPING_OBJECT)?;
    assert_eq!(class.lifecycle_callbacks.len(), 7);
    assert_equals("preRemoveFunc", &class.lifecycle_callbacks["preRemove"][0]);
    assert_equals(
        "postRemoveFunc",
        &class.lifecycle_callbacks["postRemove"][0],
    );
    assert_equals(
        "prePersistFunc",
        &class.lifecycle_callbacks["prePersist"][0],
    );
    assert_equals(
        "postPersistFunc",
        &class.lifecycle_callbacks["postPersist"][0],
    );
    assert_equals("preUpdateFunc", &class.lifecycle_callbacks["preUpdate"][0]);
    assert_equals(
        "postUpdateFunc",
        &class.lifecycle_callbacks["postUpdate"][0],
    );
    assert_equals("postLoadFunc", &class.lifecycle_callbacks["postLoad"][0]);
    Ok(())
}

#[rstest]
fn testStringExtendedMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, STRING_MAPPING_OBJECT)?;
    let class = metadata_from_factory(driver, STRING_EXTENDED_MAPPING_OBJECT)?;
    assert_equals(
        "stringAssoc",
        class.mappings["stringAssoc"].get("fieldName"),
    );
    assert_equals("string", class.mappings["stringAssoc"].get("type"));
    assert_same(true, class.mappings["stringAssoc"].get("translated"));
    assert_same(true, class.mappings["stringAssoc"].get("multivalue"));
    assert_equals(
        "stringAssocKeys",
        class.mappings["stringAssoc"].get("assoc"),
    );
    assert_equals(
        "stringAssocNulls",
        class.mappings["stringAssoc"].get("assocNulls"),
    );
    Ok(())
}

#[rstest]
fn testUuidMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, UUID_MAPPING_OBJECT)?;
    assert_equals("uuid", &class.uuid_field_name);
    assert_equals("string", class.mappings["uuid"].get("type"));
    assert_equals("jcr:uuid", class.mappings["uuid"].get("property"));
    Ok(())
}

#[rstest]
fn testLoadUuidMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, UUID_MAPPING_OBJECT)?;
    Ok(())
}

/// A document that is not referenceable must not have a uuid mapped.
#[rstest]
fn testUuidMappingNonReferenceable(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, UUID_MAPPING_OBJECT)?;
    Ok(())
}

#[rstest]
fn testLoadChildClassesMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, CHILD_CLASSES_OBJECT)?;
    Ok(())
}

#[rstest]
fn testChildClassesMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, CHILD_CLASSES_OBJECT)?;
    assert_equals(list(["stdClass"]), class.get_child_classes());
    Ok(())
}

#[rstest]
fn testLoadIsLeafMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    load_metadata_for_class_name(driver, IS_LEAF_OBJECT)?;
    Ok(())
}

#[rstest]
fn testIsLeafMapping(
    #[values(Driver::Attribute, Driver::Xml, Driver::Yaml)] driver: Driver,
) -> TestResult {
    let class = load_metadata_for_class_name(driver, IS_LEAF_OBJECT)?;
    assert_same(true, class.is_leaf());
    Ok(())
}
