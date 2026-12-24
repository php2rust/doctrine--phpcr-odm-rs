//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/SourceDocumentTest.php

use php2rs_doctrine_phpcr_odm::query::builder::{AbstractNode, NodeKind, SourceDocument};

use super::parent_node;
use crate::support::prelude::*;

const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

#[test]
fn testNode() -> TestResult {
    let kind = NodeKind::SourceDocument(SourceDocument::new("FooBar", "a")?);
    let instance = AbstractNode::new(Some(&parent_node()), kind);
    let NodeKind::SourceDocument(source) = instance.kind() else {
        panic!("{instance:?}");
    };
    assert_eq!(source.get_document_fqn(), "FooBar");
    assert_eq!(source.get_alias(), "a");
    Ok(())
}

#[test]
fn testEmptyAlias() -> TestResult {
    expect_exception(INVALID_ARGUMENT_EXCEPTION, None, || {
        SourceDocument::new("My\\Fqn", "").map(drop)
    })
}
