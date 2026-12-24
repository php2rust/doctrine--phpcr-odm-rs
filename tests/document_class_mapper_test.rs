//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/DocumentClassMapperTest.php

use php2rs_doctrine_phpcr_odm::{DocumentClassMapper, DocumentClassMapperInterface};
use php2rs_phpcr_phpcr::OneOrMany;
use php2rs_phpcr_phpcr::mocks::{MockNode, MockProperty, MockSession};

use crate::support::prelude::*;

const CLASS_GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
const CLASS_TEST_1: &str = "Test\\Class1";
const CLASS_TEST_2: &str = "Test\\Class2";
const CLASS_TEST_3: &str = "Test\\Class3";
const BASE_CLASS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\BaseClass";
const EXTENDING_CLASS: &str = "Doctrine\\Tests\\ODM\\PHPCR\\ExtendingClass";
const CLASS_MISMATCH_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\ClassMismatchException";

fn dm() -> TestResult<Dm> {
    mock_manager(MockSession::new())
}

/// The class name for a node.
fn get_class_name(node: MockNode, class_name: Option<&str>) -> TestResult<String> {
    let node: Arc<dyn NodeInterface> = Arc::new(node);
    DocumentClassMapper.get_class_name(&dm()?.0, &node, class_name)
}

/// A node that has no class information on it whatsoever.
fn node_without_class() -> MockNode {
    let mut node = MockNode::new();
    node.expect_has_property().returning(|_| Ok(false));
    node
}

/// `mockNodeHasClass()`.
fn node_has_class(class: &'static str) -> MockNode {
    let mut node = MockNode::new();
    node.expect_has_property()
        .withf(|name| name == "phpcr:class")
        .times(1)
        .returning(|_| Ok(true));
    node.expect_get_property()
        .withf(|name| name == "phpcr:class")
        .times(1)
        .returning(move |_| {
            let mut property = MockProperty::new();
            property
                .expect_get_string()
                .times(1)
                .returning(move || Ok(OneOrMany::One(class.into())));
            Ok(Arc::new(property))
        });
    node.expect_get_path()
        .returning(|| Ok("/path/to/node".to_owned()));
    node
}

#[test]
fn testGetClassNameGeneric() -> TestResult {
    assert_eq!(get_class_name(node_without_class(), None)?, CLASS_GENERIC);
    Ok(())
}

/// The node has no class information on it whatsoever.
#[test]
fn testGetClassNameOnlySpecified() -> TestResult {
    let class_name = get_class_name(node_without_class(), Some(BASE_CLASS))?;
    assert_eq!(class_name, BASE_CLASS);
    Ok(())
}

#[test]
fn testGetClassNameNull() -> TestResult {
    let class_name = get_class_name(node_has_class(BASE_CLASS), None)?;
    assert_eq!(class_name, BASE_CLASS);
    Ok(())
}

#[test]
fn testGetClassNameMatch() -> TestResult {
    let class_name = get_class_name(node_has_class(BASE_CLASS), Some(BASE_CLASS))?;
    assert_eq!(class_name, BASE_CLASS);
    Ok(())
}

#[test]
fn testGetClassNameExtend() -> TestResult {
    let class_name = get_class_name(node_has_class(EXTENDING_CLASS), Some(BASE_CLASS))?;
    assert_eq!(class_name, EXTENDING_CLASS);
    Ok(())
}

#[test]
fn testGetClassNameMismatch() -> TestResult {
    expect_exception(CLASS_MISMATCH_EXCEPTION, None, || {
        get_class_name(node_has_class(BASE_CLASS), Some(EXTENDING_CLASS)).map(drop)
    })
}

#[test]
fn testWriteMetadataWhenClassIsGeneric() -> TestResult {
    let mut node = MockNode::new();
    node.expect_set_property().never();
    let node: Arc<dyn NodeInterface> = Arc::new(node);
    DocumentClassMapper.write_metadata(&dm()?.0, &node, CLASS_GENERIC)
}

#[test]
fn testWriteMetadata() -> TestResult {
    let parent_classes = [CLASS_TEST_2, CLASS_TEST_3];
    let mut sequence = mockall::Sequence::new();
    let mut node = MockNode::new();
    for (property, expected) in [
        ("phpcr:class", Value::from(CLASS_TEST_1)),
        ("phpcr:classparents", list(parent_classes)),
    ] {
        node.expect_set_property()
            .withf(move |name, value, r#type| {
                name == property
                    && value.identical(&expected)
                    && *r#type == Some(PropertyType::STRING)
            })
            .times(1)
            .in_sequence(&mut sequence)
            .returning(|_, _, _| Ok(Arc::new(MockProperty::new())));
    }
    let metadata = ClassMetadata::new(CLASS_TEST_1);
    metadata.update(|metadata| {
        metadata.set_parent_classes(parent_classes.map(str::to_owned).to_vec());
    });
    let dm = dm()?;
    let factory = dm.get_metadata_factory();
    factory
        .set_metadata_for(CLASS_TEST_1, Arc::new(metadata))
        .unwrap();
    let node: Arc<dyn NodeInterface> = Arc::new(node);
    DocumentClassMapper.write_metadata(&dm.0, &node, CLASS_TEST_1)
}

#[test]
fn testValidateClassNameValid() -> TestResult {
    let dm = dm()?;
    let generic = object(&new(CLASS_GENERIC, &[])?);
    DocumentClassMapper.validate_class_name(&dm.0, &generic, generic.class())
}

#[test]
fn testValidateClassNameInvalid() -> TestResult {
    let dm = create_document_manager()?;
    let generic = new(CLASS_GENERIC, &[])?;
    generic.assign("id", "/id")?;
    expect_exception(CLASS_MISMATCH_EXCEPTION, Some("/id"), || {
        DocumentClassMapper.validate_class_name(&dm.0, &object(&generic), "Other\\Class")
    })
}

/// `expandClassName()` is private: the class of a node without class
/// information is the expanded name.
#[rstest]
#[case(
    "Foobar/BarFoo/Document/Foobar",
    "Foobar/BarFoo/Document/Foobar",
    false
)]
#[case("Foobar:Barfoo", "Foobar\\Barfoo", true)]
fn testExpandClassName(
    #[case] class_name: &str,
    #[case] fq_class_name: &str,
    #[case] is_alias: bool,
) -> TestResult {
    let dm = dm()?;
    if is_alias {
        let factory = dm.get_metadata_factory();
        factory
            .set_metadata_for(class_name, Arc::new(ClassMetadata::new(fq_class_name)))
            .unwrap();
    }
    let node: Arc<dyn NodeInterface> = Arc::new(node_without_class());
    let res = DocumentClassMapper.get_class_name(&dm.0, &node, Some(class_name))?;
    assert_eq!(res, fq_class_name);
    Ok(())
}
