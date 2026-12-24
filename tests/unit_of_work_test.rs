//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/UnitOfWorkTest.php

use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
use php2rs_doctrine_phpcr_odm::DocumentManager;
use php2rs_doctrine_phpcr_odm::mapping::Mapping;
use php2rs_doctrine_phpcr_odm::mapping::class_metadata::GENERATOR_TYPE_ASSIGNED;
use php2rs_doctrine_phpcr_odm::unit_of_work::{DocumentState, Hints};
use php2rs_phpcr_phpcr::mocks::{MockNode, MockSession};

use crate::support::models;
use crate::support::prelude::*;

const USER: &str = "Doctrine\\Tests\\ODM\\PHPCR\\UoWUser";
const UUID_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\UuidTestObj";

/// The manager, with the metadata of the class.
fn set_up(session: Arc<dyn SessionInterface>) -> TestResult<Dm> {
    models::register();
    let dm = Dm(DocumentManager::create(session, None, None)?);
    let metadata = ClassMetadata::new(USER);
    metadata.update(|metadata| {
        metadata.initialize_reflection(&RuntimeReflectionService)?;
        metadata.map_id(
            Mapping::from([("fieldName", Value::from("id")), ("id", Value::from(true))]),
            None,
        )?;
        metadata.id_generator = GENERATOR_TYPE_ASSIGNED;
        metadata.map_field(
            Mapping::from([
                ("fieldName", Value::from("username")),
                ("type", Value::from("string")),
            ]),
            None,
        )
    })?;
    dm.get_metadata_factory()
        .set_metadata_for(USER, Arc::new(metadata))
        .unwrap();
    Ok(dm)
}

/// `createNode()`: the session has the node at the path.
fn create_node(
    session: &dyn SessionInterface,
    id: &str,
    username: &str,
) -> TestResult<Arc<dyn NodeInterface>> {
    let node = NodeHelper::create_path(session, id)?;
    node.set_property("username", &Value::from(username), None)?;
    Ok(node)
}

fn user() -> TestResult<Value> {
    let user = new(USER, &[])?;
    user.assign("username", "bar")?;
    user.assign("id", "/somepath")?;
    Ok(user)
}

fn get_or_create(uow: &UnitOfWork, node: &Arc<dyn NodeInterface>) -> TestResult<Object> {
    uow.get_or_create_document(Some(USER), node, &Hints::default())
        .map(|document| document.expect("a document"))
}

#[test]
fn testGetOrCreateDocument() -> TestResult {
    let session = session()?;
    let node = create_node(&*session, "/somepath", "foo")?;
    let dm = set_up(session)?;
    let uow = dm.get_unit_of_work();
    let user = get_or_create(&uow, &node)?;
    assert_eq!(user.class(), USER);
    assert_equals("foo", Value::Object(Arc::clone(&user)).read("username")?);
    assert_eq!(uow.get_document_state(&user)?, DocumentState::Managed);
    assert_eq!(uow.get_document_id(&user)?, "/somepath");
    Ok(())
}

#[test]
fn testGetOrCreateDocumentUsingIdentityMap() -> TestResult {
    let session = session()?;
    let node = create_node(&*session, "/somepath", "foo")?;
    let dm = set_up(session)?;
    let uow = dm.get_unit_of_work();
    let user1 = get_or_create(&uow, &node)?;
    let user2 = get_or_create(&uow, &node)?;
    assert!(Arc::ptr_eq(&user1, &user2));
    Ok(())
}

#[test]
fn testGetDocumentById() -> TestResult {
    let session = session()?;
    let node = create_node(&*session, "/somepath", "foo")?;
    let dm = set_up(session)?;
    let uow = dm.get_unit_of_work();
    let user1 = get_or_create(&uow, &node)?;
    let user2 = uow.get_document_by_id("/somepath").expect("a document");
    assert!(Arc::ptr_eq(&user1, &user2));
    Ok(())
}

#[test]
fn testScheduleInsertion() -> TestResult {
    let dm = set_up(session()?)?;
    dm.get_unit_of_work().schedule_insert(&object(&user()?))
}

#[test]
fn testScheduleInsertCancelsScheduleRemove() -> TestResult {
    let dm = set_up(session()?)?;
    let uow = dm.get_unit_of_work();
    let object = object(&user()?);
    uow.schedule_insert(&object)?;
    uow.schedule_remove(&object)?;
    assert_eq!(uow.get_document_state(&object)?, DocumentState::Removed);
    uow.schedule_insert(&object)?;
    assert_eq!(uow.get_document_state(&object)?, DocumentState::Managed);
    Ok(())
}

/// `generateUuid()` is private: the UUID is the identifier of a new
/// document.
#[test]
fn testUuid() -> TestResult {
    let uuid_of = |dm: &Dm, id: &str| -> TestResult<String> {
        let document = new(UUID_TEST_OBJ, &[])?;
        document.assign("id", id)?;
        dm.persist(&document)?;
        dm.flush()?;
        document.read("uuid1").map(|uuid| text(&uuid))
    };
    assert!(UUIDHelper::is_uuid(&uuid_of(
        &create_document_manager()?,
        "/generated"
    )?));

    let uuid = "12345678-1234-4234-8234-123456789abc";
    let dm = create_document_manager()?;
    let config = dm.get_configuration();
    config.set_uuid_generator(Arc::new(move || uuid.to_owned()));
    let dm = Dm(DocumentManager::create(session()?, Some(config), None)?);
    assert_eq!(uuid_of(&dm, "/like-a-uuid")?, uuid);
    Ok(())
}

/// Test the registering of a version of a document, state should be set to
/// `STATE_FROZEN`.
#[test]
fn testRegisterDocumentForVersion() -> TestResult {
    // create a node of type frozenNode (which is a version)
    let frozen_node = || {
        let mut node = MockNode::new();
        node.expect_get_path()
            .returning(|| Ok("/version/doc".to_owned()));
        node.expect_is_node_type()
            .returning(|name| Ok(name == "nt:frozenNode"));
        node.expect_has_property().returning(|_| Ok(false));
        node
    };
    let mut session = MockSession::new();
    session.expect_node_exists().returning(|_| Ok(true));
    session
        .expect_get_node()
        .returning(move |_, _| Ok(Arc::new(frozen_node())));
    let dm = set_up(Arc::new(session))?;
    let uow = dm.get_unit_of_work();
    let document = object(&new(USER, &[])?);
    uow.register_document(&document, "/version/doc")?;
    let state = uow.get_document_state(&document)?;
    let message = "A version of a document is frozen as expected";
    assert_eq!(state, DocumentState::Frozen, "{message}");
    Ok(())
}

#[test]
fn testComputeSingleDocumentChangeSetForRemovedDocument() -> TestResult {
    let dm = set_up(session()?)?;
    let uow = dm.get_unit_of_work();
    let object = object(&user()?);
    uow.schedule_remove(&object)?;

    // Should not throw "InvalidArgumentException: Document has to be managed for single computation"
    uow.compute_single_document_change_set(&object)
}
