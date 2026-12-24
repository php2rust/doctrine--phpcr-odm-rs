//! Decides which class a node is a document of.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/DocumentClassMapperInterface.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_phpcr_phpcr::NodeInterface;

use crate::document_manager_interface::DocumentManagerInterface;

/// `Doctrine\ODM\PHPCR\DocumentClassMapperInterface`.
pub trait DocumentClassMapperInterface: fmt::Debug + Send + Sync {
    /// The class of the document for `node`. `class_name` is the class that
    /// the caller expects.
    ///
    /// # Errors
    ///
    /// `ClassMismatchException` when the node is a document of a class that
    /// does not extend `class_name`.
    fn get_class_name(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        node: &Arc<dyn NodeInterface>,
        class_name: Option<&str>,
    ) -> Result<String, Thrown>;

    /// Writes into the node what [`get_class_name`](Self::get_class_name)
    /// needs.
    fn write_metadata(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        node: &Arc<dyn NodeInterface>,
        class_name: &str,
    ) -> Result<(), Thrown>;

    /// Checks that the document is an instance of the class.
    ///
    /// # Errors
    ///
    /// `ClassMismatchException` when it is not.
    fn validate_class_name(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        class_name: &str,
    ) -> Result<(), Thrown>;
}
