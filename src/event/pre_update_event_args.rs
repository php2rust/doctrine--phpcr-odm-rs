//! The arguments of the `preUpdate` event.
//!
//! PHP passes the change set by reference, so that a listener can change
//! it. Here the event and the unit of work share it (`Handle`).
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Event/PreUpdateEventArgs.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Handle, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::ObjectManager;
use php2rs_doctrine_persistence::event::PreUpdateEventArgs as BasePreUpdateEventArgs;

use crate::change_set::ChangeSet;

/// `Doctrine\ODM\PHPCR\Event\PreUpdateEventArgs`.
pub struct PreUpdateEventArgs {
    base: BasePreUpdateEventArgs,
    document_change_set: ChangeSet,
}

impl fmt::Debug for PreUpdateEventArgs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PreUpdateEventArgs")
            .field("document_change_set", &self.document_change_set)
            .finish_non_exhaustive()
    }
}

impl PreUpdateEventArgs {
    /// `new PreUpdateEventArgs($document, $documentManager, $changeSet)`.
    pub fn new(
        document: Object,
        document_manager: Arc<dyn ObjectManager>,
        change_set: ChangeSet,
    ) -> Self {
        let fields = change_set
            .fields()
            .unwrap_or_else(|| Handle::new(PhpArray::new()));
        Self {
            base: BasePreUpdateEventArgs::new(document, document_manager, fields),
            document_change_set: change_set,
        }
    }

    /// The part that persistence's `PreUpdateEventArgs` declares.
    pub const fn base(&self) -> &BasePreUpdateEventArgs {
        &self.base
    }

    /// `getObject()`.
    pub fn get_object(&self) -> &Object {
        self.base.get_object()
    }

    /// `getObjectManager()`.
    pub fn get_object_manager(&self) -> &Arc<dyn ObjectManager> {
        self.base.get_object_manager()
    }

    /// `getEntityChangeSet()`: the changed fields.
    pub fn get_entity_change_set(&self) -> PhpArray {
        self.base.get_entity_change_set()
    }

    /// `hasChangedField()`.
    pub fn has_changed_field(&self, field: &str) -> bool {
        self.base.has_changed_field(field)
    }

    /// `getOldValue()`.
    pub fn get_old_value(&self, field: &str) -> Result<Value, Thrown> {
        self.base.get_old_value(field)
    }

    /// `getNewValue()`.
    pub fn get_new_value(&self, field: &str) -> Result<Value, Thrown> {
        self.base.get_new_value(field)
    }

    /// `setNewValue()`.
    pub fn set_new_value(&self, field: &str, value: impl Into<Value>) -> Result<(), Thrown> {
        self.base.set_new_value(field, value.into())
    }

    /// `getDocumentChangeSet()`: the changed fields and the new order of
    /// the children.
    pub fn get_document_change_set(&self) -> PhpArray {
        self.document_change_set.to_array()
    }
}

impl EventArgs for PreUpdateEventArgs {}
