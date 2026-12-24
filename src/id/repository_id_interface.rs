//! A repository that makes the ids of its documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Id/RepositoryIdInterface.php

use php2rs_compatibility_tools::value::{Object, Thrown};

/// `Doctrine\ODM\PHPCR\Id\RepositoryIdInterface`.
pub trait RepositoryIdInterface {
    /// The id for the document.
    fn generate_id(&self, document: &Object, parent: Option<&Object>) -> Result<String, Thrown>;
}
