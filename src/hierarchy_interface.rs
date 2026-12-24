//! A document that knows its parent.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/HierarchyInterface.php

use php2rs_compatibility_tools::value::{Object, Thrown};

/// The name of the interface, for `instanceof`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\HierarchyInterface";

/// `Doctrine\ODM\PHPCR\HierarchyInterface`, for the typed handles of
/// documents.
pub trait HierarchyInterface {
    /// The document under which this one is.
    fn get_parent_document(&self) -> Result<Option<Object>, Thrown>;

    /// Sets the document under which this one is.
    fn set_parent_document(&self, parent: &Object) -> Result<&Self, Thrown>;
}
