//! The arguments of the `preMove` and `postMove` events.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Event/MoveEventArgs.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Object;
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::ObjectManager;
use php2rs_doctrine_persistence::event::LifecycleEventArgs;

/// `Doctrine\ODM\PHPCR\Event\MoveEventArgs`.
pub struct MoveEventArgs {
    lifecycle: LifecycleEventArgs,
    source_path: String,
    target_path: String,
}

impl fmt::Debug for MoveEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MoveEventArgs")
            .field("source_path", &self.source_path)
            .field("target_path", &self.target_path)
            .finish_non_exhaustive()
    }
}

impl MoveEventArgs {
    /// `new MoveEventArgs($document, $dm, $sourcePath, $targetPath)`.
    pub fn new(
        document: Object,
        dm: Arc<dyn ObjectManager>,
        source_path: &str,
        target_path: &str,
    ) -> Self {
        Self {
            lifecycle: LifecycleEventArgs::new(document, dm),
            source_path: source_path.to_owned(),
            target_path: target_path.to_owned(),
        }
    }

    /// The part that `LifecycleEventArgs` declares.
    pub const fn lifecycle(&self) -> &LifecycleEventArgs {
        &self.lifecycle
    }

    /// `getObject()`.
    pub fn get_object(&self) -> &Object {
        self.lifecycle.get_object()
    }

    /// `getObjectManager()`.
    pub fn get_object_manager(&self) -> &Arc<dyn ObjectManager> {
        self.lifecycle.get_object_manager()
    }

    /// `getSourcePath()`: the path before the move.
    pub fn get_source_path(&self) -> &str {
        &self.source_path
    }

    /// `getTargetPath()`: the path after the move.
    pub fn get_target_path(&self) -> &str {
        &self.target_path
    }
}

impl EventArgs for MoveEventArgs {}
