//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Event/MoveEventArgsTest.php

use php2rs_doctrine_phpcr_odm::event::MoveEventArgs;
use php2rs_phpcr_phpcr::mocks::MockSession;

use crate::support::prelude::*;

struct Fixture {
    dm: Dm,
    object: Value,
    event_args: MoveEventArgs,
}

fn set_up() -> TestResult<Fixture> {
    let dm = mock_manager(MockSession::new())?;
    let std_object = std_class();
    let manager = Arc::clone(&dm.0);
    let event_args = MoveEventArgs::new(object(&std_object), manager, "source/path", "target/path");
    Ok(Fixture {
        dm,
        object: std_object,
        event_args,
    })
}

#[test]
fn testGetDocumentManager() -> TestResult {
    let t = set_up()?;
    assert!(same(&t.dm.0, t.event_args.get_object_manager()));
    Ok(())
}

#[test]
fn testGetDocument() -> TestResult {
    let t = set_up()?;
    assert!(Arc::ptr_eq(&object(&t.object), t.event_args.get_object()));
    Ok(())
}

#[test]
fn testGetSourcePath() -> TestResult {
    assert_eq!(set_up()?.event_args.get_source_path(), "source/path");
    Ok(())
}

#[test]
fn testGetTargetPath() -> TestResult {
    assert_eq!(set_up()?.event_args.get_target_path(), "target/path");
    Ok(())
}
