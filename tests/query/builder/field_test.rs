//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/FieldTest.php

use php2rs_doctrine_phpcr_odm::query::builder::{AbstractNode, Field, NodeKind};

use super::parent_node;
use crate::support::prelude::*;

#[test]
fn testNode() -> TestResult {
    let instance = AbstractNode::new(
        Some(&parent_node()),
        NodeKind::Field(Field::new("a.FooBar")?),
    );
    let NodeKind::Field(field) = instance.kind() else {
        panic!("{instance:?}");
    };
    assert_eq!(field.get_alias(), "a");
    assert_eq!(field.get_field(), "FooBar");
    Ok(())
}
