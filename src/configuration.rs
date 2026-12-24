//! The options of a document manager.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Configuration.php

use std::sync::{Arc, Mutex, MutexGuard};
use std::{env, fmt};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::cache::CacheItemPool;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::php_reflection::ReflectionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr_utils::UUIDHelper;

use crate::document_class_mapper::DocumentClassMapper;
use crate::document_class_mapper_interface::DocumentClassMapperInterface;
use crate::mapping::class_metadata_factory;
use crate::mapping::driver::BuiltinDocumentsDriver;
use crate::phpcr_exception::PHPCRException;
use crate::repository::{DefaultRepositoryFactory, RepositoryFactory};
use crate::{class_table, document_repository};

/// What makes the UUID of a new document.
pub type UuidGenerator = Arc<dyn Fn() -> String + Send + Sync>;

#[expect(
    clippy::struct_excessive_bools,
    reason = "each is an option of its own upstream"
)]
struct Attributes {
    write_doctrine_metadata: bool,
    validate_doctrine_metadata: bool,
    metadata_driver_impl: Option<Arc<dyn MappingDriver>>,
    metadata_cache_impl: Option<Arc<dyn CacheItemPool>>,
    document_class_mapper: Arc<dyn DocumentClassMapperInterface>,
    proxy_dir: Option<String>,
    proxy_namespace: String,
    auto_generate_proxy_classes: bool,
    class_metadata_factory_name: Option<String>,
    default_repository_class_name: Option<String>,
    repository_factory: Option<Arc<dyn RepositoryFactory>>,
    uuid_generator: Option<UuidGenerator>,
}

/// `Doctrine\ODM\PHPCR\Configuration`.
///
/// The setters take `&self`: a document manager shares its configuration
/// with the code that made it, as in PHP.
pub struct Configuration {
    attributes: Mutex<Attributes>,
}

impl fmt::Debug for Configuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attributes = self.lock();
        f.debug_struct("Configuration")
            .field("proxy_dir", &attributes.proxy_dir)
            .field("proxy_namespace", &attributes.proxy_namespace)
            .finish_non_exhaustive()
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Self::new()
    }
}

impl Configuration {
    /// `new Configuration()`.
    pub fn new() -> Self {
        class_table::register();
        Self {
            attributes: Mutex::new(Attributes {
                write_doctrine_metadata: true,
                validate_doctrine_metadata: true,
                metadata_driver_impl: None,
                metadata_cache_impl: None,
                document_class_mapper: Arc::new(DocumentClassMapper),
                proxy_dir: None,
                proxy_namespace: "MyPHPCRProxyNS".to_owned(),
                auto_generate_proxy_classes: true,
                class_metadata_factory_name: None,
                default_repository_class_name: None,
                repository_factory: None,
                uuid_generator: None,
            }),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Attributes> {
        self.attributes.lock().ignore_poison()
    }

    /// Sets whether a loaded document must be of the class that the caller
    /// asks for.
    pub fn set_validate_doctrine_metadata(&self, validate_doctrine_metadata: bool) {
        self.lock().validate_doctrine_metadata = validate_doctrine_metadata;
    }

    /// Whether a loaded document must be of the class that the caller asks
    /// for.
    pub fn get_validate_doctrine_metadata(&self) -> bool {
        self.lock().validate_doctrine_metadata
    }

    /// Sets whether the ODM writes the class of a document into its node.
    pub fn set_write_doctrine_metadata(&self, write_doctrine_metadata: bool) {
        self.lock().write_doctrine_metadata = write_doctrine_metadata;
    }

    /// Whether the ODM writes the class of a document into its node.
    pub fn get_write_doctrine_metadata(&self) -> bool {
        self.lock().write_doctrine_metadata
    }

    /// Sets the mapping driver. It gets the mappings of the built-in
    /// documents too, unless `use_built_in_documents_driver` is false.
    pub fn set_metadata_driver_impl(
        &self,
        driver_impl: Arc<dyn MappingDriver>,
        use_built_in_documents_driver: bool,
    ) {
        let driver_impl = if use_built_in_documents_driver {
            Arc::new(BuiltinDocumentsDriver::new(driver_impl))
        } else {
            driver_impl
        };
        self.lock().metadata_driver_impl = Some(driver_impl);
    }

    /// The mapping driver.
    pub fn get_metadata_driver_impl(&self) -> Option<Arc<dyn MappingDriver>> {
        self.lock().metadata_driver_impl.clone()
    }

    /// Sets the cache for the metadata.
    pub fn set_metadata_cache_impl(&self, metadata_cache_impl: Arc<dyn CacheItemPool>) {
        self.lock().metadata_cache_impl = Some(metadata_cache_impl);
    }

    /// The cache for the metadata.
    pub fn get_metadata_cache_impl(&self) -> Option<Arc<dyn CacheItemPool>> {
        self.lock().metadata_cache_impl.clone()
    }

    /// The document class mapper.
    pub fn get_document_class_mapper(&self) -> Arc<dyn DocumentClassMapperInterface> {
        Arc::clone(&self.lock().document_class_mapper)
    }

    /// Sets the document class mapper.
    pub fn set_document_class_mapper(
        &self,
        document_class_mapper: Arc<dyn DocumentClassMapperInterface>,
    ) {
        self.lock().document_class_mapper = document_class_mapper;
    }

    /// Sets the directory for the files of the proxy classes.
    pub fn set_proxy_dir(&self, dir: &str) {
        self.lock().proxy_dir = Some(dir.to_owned());
    }

    /// The directory for the files of the proxy classes: the system's
    /// temporary directory by default.
    pub fn get_proxy_dir(&self) -> String {
        self.lock()
            .proxy_dir
            .get_or_insert_with(|| env::temp_dir().to_string_lossy().into_owned())
            .clone()
    }

    /// Sets the namespace of the proxy classes.
    pub fn set_proxy_namespace(&self, namespace: &str) {
        namespace.clone_into(&mut self.lock().proxy_namespace);
    }

    /// The namespace of the proxy classes.
    pub fn get_proxy_namespace(&self) -> String {
        self.lock().proxy_namespace.clone()
    }

    /// Sets whether PHP writes the files of proxy classes on their first
    /// use. This port needs no files.
    pub fn set_auto_generate_proxy_classes(&self, auto_generate: bool) {
        self.lock().auto_generate_proxy_classes = auto_generate;
    }

    /// See [`set_auto_generate_proxy_classes`](Self::set_auto_generate_proxy_classes).
    pub fn get_auto_generate_proxy_classes(&self) -> bool {
        self.lock().auto_generate_proxy_classes
    }

    /// Sets the class of the metadata factory: a name for which
    /// [`class_metadata_factory::register_factory`] has a constructor.
    pub fn set_class_metadata_factory_name(&self, cmf_name: &str) {
        self.lock().class_metadata_factory_name = Some(cmf_name.to_owned());
    }

    /// The class of the metadata factory.
    pub fn get_class_metadata_factory_name(&self) -> String {
        self.lock()
            .class_metadata_factory_name
            .clone()
            .unwrap_or_else(|| class_metadata_factory::CLASS.to_owned())
    }

    /// Sets the class of the repositories of documents that name none: a
    /// name for which [`repository::register_repository`] has a
    /// constructor.
    ///
    /// # Errors
    ///
    /// `PHPCRException` for a class that is not an `ObjectRepository`.
    ///
    /// [`repository::register_repository`]: crate::repository::register_repository
    pub fn set_default_repository_class_name(&self, class_name: &str) -> Result<(), Thrown> {
        let is_repository = ReflectionClass::new(class_name)?
            .implements_interface("Doctrine\\Persistence\\ObjectRepository")?;
        if !is_repository {
            return Err(PHPCRException::invalid_document_repository(class_name));
        }
        self.lock().default_repository_class_name = Some(class_name.to_owned());
        Ok(())
    }

    /// The class of the repositories of documents that name none.
    pub fn get_default_repository_class_name(&self) -> String {
        self.lock()
            .default_repository_class_name
            .clone()
            .unwrap_or_else(|| document_repository::CLASS.to_owned())
    }

    /// Sets the repository factory.
    pub fn set_repository_factory(&self, repository_factory: Arc<dyn RepositoryFactory>) {
        self.lock().repository_factory = Some(repository_factory);
    }

    /// The repository factory: a new default one when none is set.
    pub fn get_repository_factory(&self) -> Arc<dyn RepositoryFactory> {
        self.lock()
            .repository_factory
            .clone()
            .unwrap_or_else(|| Arc::new(DefaultRepositoryFactory::new()))
    }

    /// Sets what makes the UUIDs of new documents.
    pub fn set_uuid_generator(&self, generator: UuidGenerator) {
        self.lock().uuid_generator = Some(generator);
    }

    /// What makes the UUIDs of new documents.
    pub fn get_uuid_generator(&self) -> UuidGenerator {
        self.lock()
            .uuid_generator
            .clone()
            .unwrap_or_else(|| Arc::new(UUIDHelper::generate_uuid))
    }
}
