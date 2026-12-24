//! Document managers on a mocked session, and what the tests look at in
//! them.
//!
//! Upstream: none

use std::any::Any;
use std::ptr;
use std::sync::Mutex;

use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_persistence::event::LoadClassMetadataEventArgs;
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_phpcr_odm::DocumentManager;
use php2rs_phpcr_phpcr::mocks::MockSession;

use super::models;
use super::prelude::*;

/// A document manager on a session that panics for each call that it does
/// not expect.
pub fn mock_manager(session: MockSession) -> TestResult<Dm> {
    models::register();
    DocumentManager::create(Arc::new(session), None, None).map(|manager| Dm(manager as _))
}

/// The manager and the metadata of a `loadClassMetadata` event.
pub type Loaded = (Arc<dyn ObjectManager>, Arc<dyn PersistenceClassMetadata>);

/// `Doctrine\Tests\ODM\PHPCR\Mapping\Listener`.
#[derive(Default)]
pub struct Listener {
    pub loaded: Mutex<Option<Loaded>>,
}

impl EventListener for Listener {
    fn call(&self, name: &str, args: &dyn EventArgs) -> Result<(), ListenerError> {
        assert_eq!(name, event::LOAD_CLASS_METADATA);
        let args: &dyn Any = args;
        let args = args
            .downcast_ref::<LoadClassMetadataEventArgs>()
            .expect("the event");
        *self.loaded.lock().unwrap() = Some((
            Arc::clone(args.get_object_manager()),
            Arc::clone(args.get_class_metadata()),
        ));
        Ok(())
    }
}

/// `$a === $b` for two shared values.
pub fn same<A: ?Sized, B: ?Sized>(a: &Arc<A>, b: &Arc<B>) -> bool {
    ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b))
}
