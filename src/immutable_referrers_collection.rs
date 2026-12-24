//! The referrers of a document through any property, which cannot be
//! changed.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/ImmutableReferrersCollection.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Object;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::persistent_collection::PersistentCollection;
use crate::referrers_collection::ReferrersCollection;

/// `Doctrine\ODM\PHPCR\ImmutableReferrersCollection`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\ImmutableReferrersCollection";

/// `Doctrine\ODM\PHPCR\ImmutableReferrersCollection`: a
/// [`ReferrersCollection`] whose methods for changes throw a
/// `BadMethodCallException`.
#[derive(Debug, Clone, Copy)]
pub struct ImmutableReferrersCollection;

impl ImmutableReferrersCollection {
    /// `new ImmutableReferrersCollection()`.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the class is a sort of PersistentCollection"
    )]
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        r#type: Option<&str>,
        locale: Option<&str>,
    ) -> Arc<PersistentCollection> {
        ReferrersCollection::immutable(CLASS, dm, document, r#type, locale)
    }
}
