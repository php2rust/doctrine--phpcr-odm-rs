//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/ProtectedPropertyTest.php

use crate::support::prelude::*;

const UNSUPPORTED_REPOSITORY_OPERATION_EXCEPTION: &str =
    "PHPCR\\UnsupportedRepositoryOperationException";
const PROTECTED_PROPERTY_TEST_OBJ: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ProtectedPropertyTestObj";
const CONSTRAINT_VIOLATION_EXCEPTION: &str = "PHPCR\\NodeType\\ConstraintViolationException";
const PROTECTED_PROPERTY_TEST_OBJ2: &str =
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ProtectedPropertyTestObj2";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let session = dm.get_phpcr_session();

    let cnd = "<test='http://test.fr'>\n[test:protected_property_test] > nt:hierarchyNode\n  - reference (REFERENCE)\n  - changeme (STRING)";
    let cnd2 = "<test='http://test.fr'>\n[test:protected_property_test2] > nt:hierarchyNode\n  - reference (REFERENCE)\n  - reference2 (REFERENCE)";
    let ntm = session.get_workspace()?.get_node_type_manager()?;
    let result: TestResult = (|| {
        drop(ntm.register_node_types_cnd(cnd, true)?);
        drop(ntm.register_node_types_cnd(cnd2, true)?);
        Ok(())
    })();
    match result {
        Err(error) if is_a(&error, UNSUPPORTED_REPOSITORY_OPERATION_EXCEPTION) => {
            panic!("skipped");
        }
        result => result?,
    }
    Ok(Fixture { dm })
}

#[test]
fn testPersistDocumentWithReferenceAndProtectedProperty() -> TestResult {
    let t = set_up()?;
    let object = new(PROTECTED_PROPERTY_TEST_OBJ, &[])?;
    object.assign("id", "/functional/pp")?;
    let result: TestResult = (|| {
        t.dm.persist(&object)?;
        t.dm.flush()?;
        t.dm.clear()?;
        Ok(())
    })();
    match result {
        Err(error) if is_a(&error, CONSTRAINT_VIOLATION_EXCEPTION) => {
            panic!(
                "{}",
                format!(
                    "A ConstraintViolationException has been thrown when persisting document (\"{}\").",
                    error.message.to_string_lossy().into_owned()
                )
            );
        }
        result => result?,
    }
    assert!(true);
    Ok(())
}

#[test]
fn testPersistDocumentWithSeveralReferencesAndProtectedProperty() -> TestResult {
    let t = set_up()?;
    let object = new(PROTECTED_PROPERTY_TEST_OBJ2, &[])?;
    object.assign("id", "/functional/pp")?;
    let result: TestResult = (|| {
        t.dm.persist(&object)?;
        t.dm.flush()?;
        t.dm.clear()?;
        Ok(())
    })();
    match result {
        Err(error) if is_a(&error, CONSTRAINT_VIOLATION_EXCEPTION) => {
            panic!(
                "{}",
                format!(
                    "A ConstraintViolationException has been thrown when persisting document (\"{}\").",
                    error.message.to_string_lossy().into_owned()
                )
            );
        }
        result => result?,
    }
    assert!(true);
    Ok(())
}

#[test]
fn testModificationWithProtectedProperty() -> TestResult {
    let t = set_up()?;
    let object = new(PROTECTED_PROPERTY_TEST_OBJ, &[])?;
    object.assign("id", "/functional/pp")?;
    let result: TestResult = (|| {
        t.dm.persist(&object)?;
        t.dm.flush()?;
        object.assign("changeme", "changed")?;
        t.dm.flush()?;
        t.dm.clear()?;
        Ok(())
    })();
    match result {
        Err(error) if is_a(&error, CONSTRAINT_VIOLATION_EXCEPTION) => {
            panic!(
                "{}",
                format!(
                    "A ConstraintViolationException has been thrown when persisting document (\"{}\").",
                    error.message.to_string_lossy().into_owned()
                )
            );
        }
        result => result?,
    }
    assert!(true);
    Ok(())
}

/// `$document->$name` from outside the class. Upstream: none.
#[test]
fn only_public_properties_are_read_from_outside() -> TestResult {
    let Value::Object(article) = new("Doctrine\\Tests\\Models\\Translation\\Article", &[])? else {
        panic!("an object");
    };
    assert!(article.try_property(b"settings")?.is_none());
    assert!(article.try_property(b"topic")?.is_some());
    Ok(())
}
