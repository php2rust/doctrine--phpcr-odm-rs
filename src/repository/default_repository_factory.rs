//! The repository factory that keeps what it made.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Repository/DefaultRepositoryFactory.php

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use super::{DocumentRepositoryInterface, RepositoryFactory, create_repository};
use crate::document_manager_interface::DocumentManagerInterface;

/// `Doctrine\ODM\PHPCR\Repository\DefaultRepositoryFactory`.
#[derive(Default)]
pub struct DefaultRepositoryFactory {
    repository_list: Mutex<HashMap<String, Arc<dyn DocumentRepositoryInterface>>>,
}

impl fmt::Debug for DefaultRepositoryFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DefaultRepositoryFactory")
            .finish_non_exhaustive()
    }
}

impl DefaultRepositoryFactory {
    /// `new DefaultRepositoryFactory()`.
    pub fn new() -> Self {
        Self::default()
    }
}

impl RepositoryFactory for DefaultRepositoryFactory {
    fn get_repository(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        document_class: &str,
    ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown> {
        let document_class = document_class.trim_start_matches('\\');
        let known = self
            .repository_list
            .lock()
            .ignore_poison()
            .get(document_class)
            .cloned();
        if let Some(repository) = known {
            return Ok(repository);
        }
        let metadata = dm.get_document_metadata(document_class)?;
        let class_name = metadata
            .info()
            .custom_repository_class_name
            .clone()
            .unwrap_or_else(|| dm.get_configuration().get_default_repository_class_name());
        let repository = create_repository(&class_name, dm, &metadata)?;
        self.repository_list
            .lock()
            .ignore_poison()
            .insert(document_class.to_owned(), Arc::clone(&repository));
        Ok(repository)
    }
}
