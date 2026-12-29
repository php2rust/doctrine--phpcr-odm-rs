//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/DocumentManagerTest.php

use php2rs_doctrine_persistence::ObjectManager;
use php2rs_doctrine_phpcr_odm::{Configuration, DocumentManager, document_manager_of};
use php2rs_phpcr_phpcr::ItemNotFoundException;
use php2rs_phpcr_phpcr::exception::ExceptionClass;
use php2rs_phpcr_phpcr::mocks::{
    MockQueryManager, MockQueryObjectModelFactory, MockSession, MockWorkspace,
};

use crate::support::prelude::*;

const DOCUMENT_REPOSITORY: &str = "Doctrine\\ODM\\PHPCR\\DocumentRepository";
const BARFOO_REPOSITORY: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\BarfooRepository";
const PHPCR_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\PHPCRException";

/// A session without a node for any UUID.
fn session_without_node(uuid: &str) -> MockSession {
    let message = format!("403: {uuid}");
    let mut session = MockSession::new();
    session
        .expect_get_node_by_identifier()
        .times(1)
        .returning(move |_| Err(ItemNotFoundException::thrown(message.as_str())));
    session
}

#[test]
fn testFind() -> TestResult {
    let fake_uuid = UUIDHelper::generate_uuid();
    let dm = mock_manager(session_without_node(&fake_uuid))?;
    assert!(dm.find(None, &fake_uuid)?.is_null());
    Ok(())
}

#[test]
fn testFindTranslation() -> TestResult {
    let fake_uuid = UUIDHelper::generate_uuid();
    let dm = mock_manager(session_without_node(&fake_uuid))?;
    let non_existent =
        DocumentManagerInterface::find_translation(&*dm.0, None, &fake_uuid, "en", true)?;
    assert!(non_existent.is_none());
    Ok(())
}

#[test]
fn testNewInstanceFromConfiguration() -> TestResult {
    let config = Arc::new(Configuration::new());
    let session = Arc::new(MockSession::new());
    let dm: Arc<DocumentManager> =
        DocumentManager::create(session, Some(Arc::clone(&config)), None)?;
    assert!(Arc::ptr_eq(&config, &dm.get_configuration()));
    Ok(())
}

#[test]
fn an_object_manager_gives_the_document_manager() -> TestResult {
    let dm = DocumentManager::create(Arc::new(MockSession::new()), None, None)?;
    let manager: Arc<dyn ObjectManager> = Arc::clone(&dm) as _;
    let config = document_manager_of(manager).map(|dm| dm.get_configuration());
    assert!(config.is_some_and(|config| Arc::ptr_eq(&config, &dm.get_configuration())));
    Ok(())
}

/// PHP reads the private `$dm` of the factory. Here the factory shows its
/// manager in the event for a loaded class.
#[test]
fn testGetMetadataFactory() -> TestResult {
    let dm = create_document_manager()?;
    let listener = Arc::new(Listener::default());
    let events = dm.get_event_manager();
    events.add_event_listener(&[event::LOAD_CLASS_METADATA], Arc::clone(&listener) as _);
    let factory = dm.get_metadata_factory();
    factory.get_metadata_for("Doctrine\\Tests\\Models\\CMS\\CmsUser")?;
    let (listener_dm, _) = listener.loaded.lock().unwrap().clone().expect("a call");
    assert!(same(&dm.0, &listener_dm));
    Ok(())
}

#[test]
fn testGetClassMetadataFor() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let metadata = Arc::new(ClassMetadata::new("stdClass"));
    let cmf = dm.get_metadata_factory();
    cmf.set_metadata_for("stdClass", Arc::clone(&metadata) as _)
        .unwrap();
    assert!(Arc::ptr_eq(
        &metadata,
        &dm.get_document_metadata("stdClass")?
    ));
    Ok(())
}

#[test]
fn testContains() -> TestResult {
    let mut session = MockSession::new();
    session.expect_node_exists().returning(|_| Ok(false));
    let dm = mock_manager(session)?;
    let obj = std_class();
    dm.get_unit_of_work()
        .register_document(&object(&obj), "/foo")?;
    assert!(dm.contains(&obj)?);
    Ok(())
}

/// The class `DocumentManagerGetClassMetadata` of upstream gives other
/// metadata at each call and fails at the third. Here the metadata of
/// `foo` changes before the third call.
#[test]
fn testGetRepository() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let cmf = dm.get_metadata_factory();
    cmf.set_metadata_for("foo", Arc::new(ClassMetadata::new("stdClass")))
        .unwrap();
    let metadata = ClassMetadata::new("stdClass");
    metadata.update(|metadata| {
        metadata.custom_repository_class_name = Some(BARFOO_REPOSITORY.to_owned());
    });
    let metadata = Arc::new(metadata);
    cmf.set_metadata_for("foo2", Arc::clone(&metadata) as _)
        .unwrap();

    let foo = dm.get_document_repository("foo")?;
    assert_eq!(foo.class(), DOCUMENT_REPOSITORY);
    assert_eq!(
        dm.get_document_repository("foo2")?.class(),
        BARFOO_REPOSITORY
    );

    // call again to test the cache
    cmf.set_metadata_for("foo", metadata).unwrap();
    let again = dm.get_document_repository("foo")?;
    assert_eq!(again.class(), DOCUMENT_REPOSITORY);
    assert!(Arc::ptr_eq(&foo, &again));
    Ok(())
}

#[test]
fn testEscapeFullText() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let string = dm.escape_full_text("Some{String}Wit\"h[]Illegal^^^Chara\\cte?rs:!");
    assert_eq!(
        string,
        "Some\\{String\\}Wit\"h\\[\\]Illegal\\^\\^\\^Chara\\cte\\?rs\\:\\!"
    );
    Ok(())
}

#[test]
fn testCreateQueryBuilder() -> TestResult {
    let qomf = Arc::new(MockQueryObjectModelFactory::new());
    let mut query_manager = MockQueryManager::new();
    query_manager
        .expect_get_qom_factory()
        .times(1)
        .returning(move || Ok(Arc::clone(&qomf) as _));
    let query_manager = Arc::new(query_manager);
    let mut workspace = MockWorkspace::new();
    workspace
        .expect_get_query_manager()
        .times(1)
        .returning(move || Ok(Arc::clone(&query_manager) as _));
    let workspace = Arc::new(workspace);
    let mut session = MockSession::new();
    session
        .expect_get_workspace()
        .times(1)
        .returning(move || Ok(Arc::clone(&workspace) as _));
    let dm = mock_manager(session)?;
    let _qb: QueryBuilder = dm.create_query_builder()?;
    Ok(())
}

#[test]
fn testGetDocumentIdReturnsValueOfUnitOfWork() -> TestResult {
    let mut session = MockSession::new();
    session.expect_node_exists().returning(|_| Ok(false));
    let dm = mock_manager(session)?;
    let obj = std_class();
    dm.get_unit_of_work()
        .register_document(&object(&obj), "/foo")?;
    assert_eq!(dm.get_document_id(&obj)?, "/foo");
    Ok(())
}

#[test]
fn testGetDocumentIdForNonManagedDocumentsReturnsNull() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    expect_exception(PHPCR_EXCEPTION, None, || {
        dm.get_document_id(&std_class()).map(drop)
    })
}
