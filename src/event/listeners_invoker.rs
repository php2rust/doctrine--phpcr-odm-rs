//! Calls the lifecycle callbacks of a document and the listeners of the
//! event manager.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Event/ListenersInvoker.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_doctrine_event_manager::{
    EventArgs, EventDispatcher, EventListenerIntrospector, EventManager,
};

use crate::event::from_listener;
use crate::mapping::ClassMetadataInfo;
use crate::object;

/// `ListenersInvoker::INVOKE_NONE`.
pub const INVOKE_NONE: i64 = 0;
/// `ListenersInvoker::INVOKE_LISTENERS`: upstream has no document
/// listeners.
pub const INVOKE_LISTENERS: i64 = 1;
/// `ListenersInvoker::INVOKE_CALLBACKS`.
pub const INVOKE_CALLBACKS: i64 = 2;
/// `ListenersInvoker::INVOKE_MANAGER`.
pub const INVOKE_MANAGER: i64 = 4;

/// `Doctrine\ODM\PHPCR\Event\ListenersInvoker`.
#[derive(Clone)]
pub struct ListenersInvoker {
    event_manager: Arc<EventManager>,
}

impl fmt::Debug for ListenersInvoker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ListenersInvoker").finish_non_exhaustive()
    }
}

impl ListenersInvoker {
    /// `new ListenersInvoker($eventManager)`.
    pub const fn new(event_manager: Arc<EventManager>) -> Self {
        Self { event_manager }
    }

    /// `getSubscribedSystems()`: the `INVOKE_` bits of the systems that
    /// handle the event.
    pub fn get_subscribed_systems(&self, metadata: &ClassMetadataInfo, event_name: &str) -> i64 {
        let mut invoke = INVOKE_NONE;
        if metadata.has_lifecycle_callbacks(event_name) {
            invoke |= INVOKE_CALLBACKS;
        }
        if self.event_manager.has_listeners(event_name) {
            invoke |= INVOKE_MANAGER;
        }
        invoke
    }

    /// `invoke()`: dispatches the event to the systems in `invoke`.
    pub fn invoke(
        &self,
        metadata: &ClassMetadataInfo,
        event_name: &str,
        document: &Object,
        event: &dyn EventArgs,
        invoke: i64,
    ) -> Result<(), Thrown> {
        if invoke & INVOKE_CALLBACKS != 0 {
            for callback in metadata.get_lifecycle_callbacks(event_name) {
                object::call_method(document, callback, event)?;
            }
        }
        if invoke & INVOKE_MANAGER != 0 {
            self.event_manager
                .dispatch_event(event_name, Some(event))
                .map_err(from_listener)?;
        }
        Ok(())
    }
}
