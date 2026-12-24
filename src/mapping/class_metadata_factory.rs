//! Creates the metadata of the document classes, with what a class
//! inherits from its mapped parents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/ClassMetadataFactory.php

use std::any::Any;
use std::fmt;
use std::sync::{Arc, RwLock, Weak};

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_event_manager::{EventDispatcher, EventListenerIntrospector, EventManager};
use php2rs_doctrine_persistence::event::LoadClassMetadataEventArgs;
use php2rs_doctrine_persistence::mapping::driver::MappingDriver;
use php2rs_doctrine_persistence::mapping::{
    AbstractClassMetadataFactory, ClassMetadata as PersistenceClassMetadata,
    ClassMetadataFactory as PersistenceFactory, ClassMetadataFactoryState, ReflectionService,
    abstract_factory as parent,
};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::class_table;
use crate::configuration::Configuration;
use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::event::{self, from_listener};
use crate::mapping::class_metadata::{ClassMetadata, ClassMetadataInfo, MANY_TO_ONE};
use crate::mapping::mapping_exception::MappingException;

/// `Doctrine\ODM\PHPCR\Mapping\ClassMetadataFactory`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\ClassMetadataFactory";

/// `new $factoryClass($dm)`. The document manager is not complete when it
/// makes its factory, so the constructor gets the parts that are.
pub type FactoryConstructor = Arc<
    dyn Fn(
            Weak<dyn DocumentManagerInterface>,
            &Arc<Configuration>,
            &Arc<EventManager>,
        ) -> Result<Arc<dyn PersistenceFactory>, Thrown>
        + Send
        + Sync,
>;

static CONSTRUCTORS: RwLock<Vec<(String, FactoryConstructor)>> = RwLock::new(Vec::new());

/// Declares the factory class `class`, for
/// [`Configuration::set_class_metadata_factory_name`].
pub fn register_factory(class: &str, constructor: FactoryConstructor) {
    let mut constructors = CONSTRUCTORS.write().ignore_poison();
    constructors.retain(|(known, _)| !known.eq_ignore_ascii_case(class));
    constructors.push((class.to_owned(), constructor));
}

/// `new $class($dm)`.
///
/// # Errors
///
/// PHP's `Error` for a class without a constructor.
pub(crate) fn create_factory(
    class: &str,
    dm: Weak<dyn DocumentManagerInterface>,
    configuration: &Arc<Configuration>,
    evm: &Arc<EventManager>,
) -> Result<Arc<dyn PersistenceFactory>, Thrown> {
    let class = class.trim_start_matches('\\');
    if class.eq_ignore_ascii_case(CLASS) {
        return Ok(default_factory(dm, configuration, evm));
    }
    let constructor = CONSTRUCTORS
        .read()
        .ignore_poison()
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(class))
        .map(|(_, constructor)| Arc::clone(constructor))
        .ok_or_else(|| Thrown::new("Error", format!("Class \"{class}\" not found"), 0))?;
    constructor(dm, configuration, evm)
}

/// `new ClassMetadataFactory($dm)` for a manager that is not complete.
pub(crate) fn default_factory(
    dm: Weak<dyn DocumentManagerInterface>,
    configuration: &Arc<Configuration>,
    evm: &Arc<EventManager>,
) -> Arc<dyn PersistenceFactory> {
    Arc::new(ClassMetadataFactory::for_manager(
        dm,
        configuration,
        Arc::clone(evm),
    ))
}

/// The metadata as the ODM's own class, which `getClassMetadata()` returns.
///
/// # Errors
///
/// PHP's `TypeError` for the metadata of another library.
pub(crate) fn downcast(
    metadata: Arc<dyn PersistenceClassMetadata>,
) -> Result<Arc<ClassMetadata>, Thrown> {
    (metadata as Arc<dyn Any + Send + Sync>)
        .downcast::<ClassMetadata>()
        .map_err(|_| {
            Thrown::new(
                "TypeError",
                "getClassMetadata(): Return value must be of type Doctrine\\ODM\\PHPCR\\Mapping\\ClassMetadata",
                0,
            )
        })
}

/// `Doctrine\ODM\PHPCR\Mapping\ClassMetadataFactory`.
pub struct ClassMetadataFactory {
    state: ClassMetadataFactoryState<ClassMetadata>,
    dm: Weak<dyn DocumentManagerInterface>,
    driver: Option<Arc<dyn MappingDriver>>,
    evm: Arc<EventManager>,
}

impl fmt::Debug for ClassMetadataFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClassMetadataFactory")
            .finish_non_exhaustive()
    }
}

impl ClassMetadataFactory {
    /// `new ClassMetadataFactory($dm)`.
    pub fn new(dm: &Arc<dyn DocumentManagerInterface>) -> Self {
        Self::for_manager(
            Arc::downgrade(dm),
            &dm.get_configuration(),
            dm.get_event_manager(),
        )
    }

    /// The factory of a document manager that is not complete yet: PHP
    /// gives its `$this` away in its constructor.
    pub(crate) fn for_manager(
        dm: Weak<dyn DocumentManagerInterface>,
        configuration: &Configuration,
        evm: Arc<EventManager>,
    ) -> Self {
        class_table::register();
        let state = ClassMetadataFactoryState::new();
        state.set_cache_salt("__PHPCRODMCLASSMETADATA");
        let factory = Self {
            state,
            dm,
            driver: configuration.get_metadata_driver_impl(),
            evm,
        };
        if let Some(cache) = configuration.get_metadata_cache_impl() {
            factory.set_cache(cache);
        }
        factory
    }

    fn add_inherited_document_options(
        sub_class: &ClassMetadata,
        parent_class: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        sub_class.update(|class| {
            class.set_custom_repository_class_name(
                parent_class.custom_repository_class_name.as_deref(),
            )?;
            class.set_translator(parent_class.translator.as_deref());
            class.set_versioned(parent_class.versionable.as_deref())?;
            class.set_referenceable(parent_class.referenceable)?;
            class.set_node_type(parent_class.get_node_type());
            Ok(())
        })
    }

    fn add_inherited_fields(
        sub_class: &ClassMetadata,
        parent_class: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        let mapping = |field_name: &str| {
            parent_class
                .mappings
                .get(field_name)
                .cloned()
                .unwrap_or_default()
        };
        let inherited = Some(parent_class);
        sub_class.update(|class| {
            for field_name in &parent_class.field_mappings {
                class.map_field(mapping(field_name), inherited)?;
            }
            for field_name in &parent_class.reference_mappings {
                let mapping = mapping(field_name);
                if mapping.is_association(MANY_TO_ONE) {
                    class.map_many_to_one(mapping, inherited)?;
                } else {
                    class.map_many_to_many(mapping, inherited)?;
                }
            }
            for field_name in &parent_class.child_mappings {
                class.map_child(mapping(field_name), inherited)?;
            }
            for field_name in &parent_class.children_mappings {
                class.map_children(mapping(field_name), inherited)?;
            }
            for field_name in &parent_class.referrers_mappings {
                class.map_referrers(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.identifier {
                class.map_id(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.node {
                class.map_node(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.nodename {
                class.map_nodename(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.parent_mapping {
                class.map_parent_document(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.locale_mapping {
                class.map_locale(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.depth_mapping {
                class.map_depth(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.version_name_field {
                class.map_version_name(mapping(field_name), inherited)?;
            }
            if let Some(field_name) = &parent_class.version_created_field {
                class.map_version_created(mapping(field_name), inherited)?;
            }
            if !parent_class.lifecycle_callbacks.is_empty() {
                class.map_lifecycle_callbacks(parent_class.lifecycle_callbacks.clone());
            }

            class.set_referenceable(parent_class.referenceable)?;

            // Versionable defaults to false: only set on the child class if
            // it is not false.
            if let Some(versionable) = &parent_class.versionable {
                class.set_versioned(Some(versionable))?;
            }

            class.set_translator(parent_class.translator.as_deref());
            class.set_node_type(&parent_class.node_type);
            class.set_custom_repository_class_name(
                parent_class.custom_repository_class_name.as_deref(),
            )
        })
    }

    /// `validateRuntimeMetadata()`.
    fn validate_runtime_metadata(&self, metadata: &ClassMetadata) -> Result<(), Thrown> {
        metadata.update(ClassMetadataInfo::validate_identifier)?;
        let class = metadata.info();
        class.validate_referenceable()?;
        class.validate_references()?;
        class.validate_child_classes()?;
        class.validate_lifecycle_callbacks(&*self.get_reflection_service())?;
        class.validate_translatables()
    }
}

impl AbstractClassMetadataFactory for ClassMetadataFactory {
    type Metadata = ClassMetadata;

    fn factory_state(&self) -> &ClassMetadataFactoryState<ClassMetadata> {
        &self.state
    }

    fn initialize(&self) -> Result<(), Thrown> {
        self.state.set_initialized(true);
        Ok(())
    }

    /// `getDriver()`: PHP's `TypeError` when the configuration has none.
    fn get_driver(&self) -> Result<Arc<dyn MappingDriver>, Thrown> {
        self.driver.clone().ok_or_else(|| {
            Thrown::new(
                "TypeError",
                "Doctrine\\ODM\\PHPCR\\Mapping\\ClassMetadataFactory::getDriver(): Return value must be of type Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver, null returned",
                0,
            )
        })
    }

    fn wakeup_reflection(
        &self,
        class: &Arc<ClassMetadata>,
        refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        class.update(|class| class.wakeup_reflection(refl_service))
    }

    fn initialize_reflection(
        &self,
        class: &Arc<ClassMetadata>,
        refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        class.update(|class| class.initialize_reflection(refl_service))
    }

    fn is_entity(&self, class: &ClassMetadata) -> bool {
        !class.info().is_mapped_superclass
    }

    fn do_load_metadata(
        &self,
        class: &Arc<ClassMetadata>,
        parent: Option<&Arc<ClassMetadata>>,
        _root_entity_found: bool,
        _non_superclass_parents: &[String],
    ) -> Result<(), Thrown> {
        let parent = parent.map(|parent| parent.info());
        if let Some(parent) = &parent {
            Self::add_inherited_document_options(class, parent)?;
            Self::add_inherited_fields(class, parent)?;
        }

        self.get_driver()?
            .load_metadata_for_class(&class.get_name(), &**class)?;

        // The metadata of this class is loaded: the mixins of the parent
        // may have to come in.
        if let Some(parent) = &parent {
            class.update(|class| {
                if class.get_inherit_mixins() {
                    let mut mixins = parent.get_mixins().to_vec();
                    mixins.extend_from_slice(class.get_mixins());
                    class.set_mixins(mixins);
                }
            });
        }

        if self.evm.has_listeners(event::LOAD_CLASS_METADATA) {
            let dm = upgrade(&self.dm)?;
            let args = LoadClassMetadataEventArgs::new(
                Arc::clone(class) as Arc<dyn PersistenceClassMetadata>,
                dm,
            );
            self.evm
                .dispatch_event(event::LOAD_CLASS_METADATA, Some(&args))
                .map_err(from_listener)?;
        }

        self.validate_runtime_metadata(class)?;
        let parent_classes = self.get_parent_classes(&class.get_name())?;
        class.update(|class| class.set_parent_classes(parent_classes));
        Ok(())
    }

    fn new_class_metadata_instance(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown> {
        Ok(Arc::new(ClassMetadata::new(class_name)))
    }

    fn load_metadata(&self, class_name: &str) -> Result<Vec<String>, Thrown> {
        if php_reflection::class_exists(class_name) {
            return parent::load_metadata(self, class_name);
        }
        Err(MappingException::class_not_found(class_name))
    }
}
