//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/AbstractLeafNodeTest.php

use php2rs_doctrine_phpcr_odm::query::builder::Field;

use crate::support::prelude::*;

const RUNTIME_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\RuntimeException";

/// `explodeField()` is protected: a `Field` has its two parts.
#[test]
fn testExplodeField() -> TestResult {
    let field = Field::new("foo.bar")?;
    assert_eq!((field.get_alias(), field.get_field()), ("foo", "bar"));
    for field_spec in ["foobar", "foobar.foobar.foobar"] {
        expect_exception(
            RUNTIME_EXCEPTION,
            Some("Invalid field specification"),
            || Field::new(field_spec).map(drop),
        )?;
    }
    Ok(())
}
