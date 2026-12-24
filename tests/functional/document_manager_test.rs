//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/DocumentManagerTest.php

use crate::support::prelude::*;

const TEST_USER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestUser";

struct Fixture {
    dm: Dm,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    Ok(Fixture { dm })
}

#[test]
fn testFindManyWithNonExistingUuuid() -> TestResult {
    let t = set_up()?;
    let user = new(TEST_USER, &[])?;
    user.assign("username", "test-name")?;
    user.assign("id", "/functional/test")?;
    t.dm.persist(&user)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let actual_uuid = user.read("uuid")?;
    let unused_uuid = UUIDHelper::generate_uuid();
    assert!(
        !t.dm
            .find(&class_of(&user), &text(&user.read("id")?))?
            .is_null()
    );
    assert!(!t.dm.find(&class_of(&user), &text(&actual_uuid))?.is_null());
    assert!(t.dm.find(&class_of(&user), &unused_uuid)?.is_null());
    let uuids = list([actual_uuid, Value::from(unused_uuid.as_str())]);
    let documents = t.dm.find_many(&class_of(&user), &texts(&uuids)?)?;
    assert_count(1, &documents)?;
    Ok(())
}
