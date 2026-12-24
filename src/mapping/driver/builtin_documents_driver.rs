//! Adds the documents of the ODM itself to another driver.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/Driver/BuiltinDocumentsDriver.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::mapping::ClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{ClassLocator, ClassNames, MappingDriver};

use crate::mapping::driver::attribute_driver::AttributeDriver;
use crate::{class_table, document};

/// `Doctrine\ODM\PHPCR\Mapping\Driver\BuiltinDocumentsDriver`.
pub struct BuiltinDocumentsDriver {
    wrapped_driver: Arc<dyn MappingDriver>,
    builtin_driver: AttributeDriver,
}

impl fmt::Debug for BuiltinDocumentsDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuiltinDocumentsDriver")
            .finish_non_exhaustive()
    }
}

impl BuiltinDocumentsDriver {
    /// `BuiltinDocumentsDriver::NAME_SPACE`.
    pub const NAME_SPACE: &str = "Doctrine\\ODM\\PHPCR\\Document";

    /// `new BuiltinDocumentsDriver($wrappedDriver)`.
    pub fn new(wrapped_driver: Arc<dyn MappingDriver>) -> Self {
        class_table::register();
        let builtin: Arc<dyn ClassLocator> = Arc::new(ClassNames::new(document::CLASSES));
        Self {
            wrapped_driver,
            builtin_driver: AttributeDriver::new(builtin),
        }
    }

    fn driver_of(&self, class_name: &str) -> &dyn MappingDriver {
        if class_name.starts_with(Self::NAME_SPACE) {
            &self.builtin_driver
        } else {
            &*self.wrapped_driver
        }
    }
}

impl MappingDriver for BuiltinDocumentsDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn ClassMetadata,
    ) -> Result<(), Thrown> {
        self.driver_of(class_name)
            .load_metadata_for_class(class_name, metadata)
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        let mut names = self.builtin_driver.get_all_class_names()?;
        names.extend(self.wrapped_driver.get_all_class_names()?);
        Ok(names)
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        self.driver_of(class_name).is_transient(class_name)
    }
}
