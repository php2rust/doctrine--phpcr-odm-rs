//! The names of the events, and the event arguments.
//!
//! The arguments of the other events are those of doctrine/persistence.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Event.php

mod listeners_invoker;
mod move_event_args;
mod pre_update_event_args;

pub use listeners_invoker::{
    INVOKE_CALLBACKS, INVOKE_LISTENERS, INVOKE_MANAGER, INVOKE_NONE, ListenersInvoker,
};
pub use move_event_args::MoveEventArgs;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_event_manager::ListenerError;
pub use php2rs_doctrine_persistence::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, ManagerEventArgs, OnClearEventArgs,
};
pub use pre_update_event_args::PreUpdateEventArgs;

/// `Event::prePersist`: before a document is persisted for the first time.
pub const PRE_PERSIST: &str = "prePersist";
/// `Event::preRemove`: before a document is removed.
pub const PRE_REMOVE: &str = "preRemove";
/// `Event::preUpdate`: before a changed document is written.
pub const PRE_UPDATE: &str = "preUpdate";
/// `Event::preMove`: before a document is moved.
pub const PRE_MOVE: &str = "preMove";
/// `Event::postRemove`: after a document was removed.
pub const POST_REMOVE: &str = "postRemove";
/// `Event::postPersist`: after a new document was written.
pub const POST_PERSIST: &str = "postPersist";
/// `Event::postUpdate`: after a changed document was written.
pub const POST_UPDATE: &str = "postUpdate";
/// `Event::postMove`: after a document was moved.
pub const POST_MOVE: &str = "postMove";
/// `Event::postLoad`: after a document was loaded.
pub const POST_LOAD: &str = "postLoad";
/// `Event::preFlush`: at the start of a flush.
pub const PRE_FLUSH: &str = "preFlush";
/// `Event::postFlush`: after the session was saved.
pub const POST_FLUSH: &str = "postFlush";
/// `Event::endFlush`: after the events of all documents.
pub const END_FLUSH: &str = "endFlush";
/// `Event::onFlush`: after the change sets are computed.
pub const ON_FLUSH: &str = "onFlush";
/// `Event::onClear`: the document manager is cleared.
pub const ON_CLEAR: &str = "onClear";
/// `Event::loadClassMetadata`: after the metadata of a class was loaded.
pub const LOAD_CLASS_METADATA: &str = "loadClassMetadata";
/// `Event::postLoadTranslation`: after a translation was loaded.
pub const POST_LOAD_TRANSLATION: &str = "postLoadTranslation";
/// `Event::preCreateTranslation`: before a translation is added.
pub const PRE_CREATE_TRANSLATION: &str = "preCreateTranslation";
/// `Event::preUpdateTranslation`: before a translation is written again.
pub const PRE_UPDATE_TRANSLATION: &str = "preUpdateTranslation";
/// `Event::preRemoveTranslation`: before a translation is removed.
pub const PRE_REMOVE_TRANSLATION: &str = "preRemoveTranslation";
/// `Event::postRemoveTranslation`: after a translation was removed.
pub const POST_REMOVE_TRANSLATION: &str = "postRemoveTranslation";

/// `Event::$lifecycleCallbacks`: the events that a document's own method
/// can handle.
pub const LIFECYCLE_CALLBACKS: [&str; 14] = [
    PRE_PERSIST,
    PRE_REMOVE,
    PRE_UPDATE,
    PRE_MOVE,
    POST_REMOVE,
    POST_PERSIST,
    POST_UPDATE,
    POST_MOVE,
    POST_LOAD,
    POST_LOAD_TRANSLATION,
    PRE_CREATE_TRANSLATION,
    PRE_UPDATE_TRANSLATION,
    PRE_REMOVE_TRANSLATION,
    POST_REMOVE_TRANSLATION,
];

/// `constant('Doctrine\ODM\PHPCR\Event::' . $name)`.
///
/// # Errors
///
/// PHP's `Error` for a constant that is not defined.
pub fn constant(name: &str) -> Result<&'static str, Thrown> {
    LIFECYCLE_CALLBACKS
        .into_iter()
        .chain([
            PRE_FLUSH,
            POST_FLUSH,
            END_FLUSH,
            ON_FLUSH,
            ON_CLEAR,
            LOAD_CLASS_METADATA,
        ])
        .find(|event| *event == name)
        .ok_or_else(|| {
            Thrown::new(
                "Error",
                format!("Undefined constant Doctrine\\ODM\\PHPCR\\Event::{name}"),
                0,
            )
        })
}

/// What a listener threw. An error that is not a [`Thrown`] becomes a
/// `RuntimeException` with its message.
pub fn from_listener(error: ListenerError) -> Thrown {
    match error.downcast::<Thrown>() {
        Ok(thrown) => *thrown,
        Err(error) => Thrown::new("RuntimeException", error.to_string(), 0),
    }
}
