//! Reads the mapping from the attributes of the classes.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/Driver/AttributeDriver.php

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{
    ClassLocator, ColocatedMappingDriver, MappingDriver,
};
use php2rs_doctrine_persistence::php_reflection::{
    self, ClassInfo, ReflectionClass, ReflectionProperty,
};

use crate::event;
use crate::mapping::attributes::{Document, MappedSuperclass, MappingAttribute};
use crate::mapping::class_metadata::{ClassMetadataInfo, cascade_mode};
use crate::mapping::driver::attribute_reader::AttributeReader;
use crate::mapping::driver::odm_metadata;
use crate::mapping::mapping_array::Mapping;
use crate::mapping::mapping_exception::MappingException;

const CLASS: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\Driver\\AttributeDriver";

/// Where the driver finds the document classes: `array|ClassLocator`.
pub enum Paths {
    /// Directories with class files.
    Paths(Vec<String>),
    /// An object that knows the classes.
    Locator(Arc<dyn ClassLocator>),
}

impl fmt::Debug for Paths {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Paths(paths) => f.debug_tuple("Paths").field(paths).finish(),
            Self::Locator(_) => f.debug_tuple("Locator").finish(),
        }
    }
}

impl From<Vec<String>> for Paths {
    fn from(paths: Vec<String>) -> Self {
        Self::Paths(paths)
    }
}

impl<const N: usize> From<[&str; N]> for Paths {
    fn from(paths: [&str; N]) -> Self {
        Self::Paths(paths.into_iter().map(str::to_owned).collect())
    }
}

impl From<Arc<dyn ClassLocator>> for Paths {
    fn from(locator: Arc<dyn ClassLocator>) -> Self {
        Self::Locator(locator)
    }
}

/// `Doctrine\ODM\PHPCR\Mapping\Driver\AttributeDriver`.
pub struct AttributeDriver {
    colocated: ColocatedMappingDriver,
}

impl fmt::Debug for AttributeDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AttributeDriver")
            .field("paths", &self.colocated.get_paths())
            .finish_non_exhaustive()
    }
}

impl AttributeDriver {
    /// `new AttributeDriver($paths)`.
    pub fn new(paths: impl Into<Paths>) -> Self {
        let colocated = ColocatedMappingDriver::new(CLASS);
        match paths.into() {
            Paths::Paths(paths) => colocated.add_paths(&paths),
            Paths::Locator(locator) => colocated.set_class_locator(locator),
        }
        Self { colocated }
    }

    /// The methods of `ColocatedMappingDriver`: paths, exclude paths and
    /// file extension.
    pub const fn colocated(&self) -> &ColocatedMappingDriver {
        &self.colocated
    }
}

fn is_transient(class_name: &str) -> Result<bool, Thrown> {
    let attributes = AttributeReader::get_class_attributes(&ReflectionClass::new(class_name)?)?;
    Ok(attributes.get::<Document>().is_none() && attributes.get::<MappedSuperclass>().is_none())
}

impl MappingDriver for AttributeDriver {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> Result<(), Thrown> {
        odm_metadata(CLASS, metadata)?.update(|metadata| load(class_name, metadata))
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.colocated.get_all_class_names(is_transient)
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        is_transient(class_name)
    }
}

fn load(class_name: &str, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let class = metadata.get_reflection_class()?.clone();
    let attributes = AttributeReader::get_class_attributes(&class)?;

    // Evaluate the document attribute.
    let document = if let Some(document) = attributes.get::<Document>() {
        document
    } else if let Some(MappedSuperclass(document)) = attributes.get::<MappedSuperclass>() {
        metadata.is_mapped_superclass = true;
        document
    } else {
        return Err(MappingException::class_is_not_a_valid_document(class_name));
    };
    load_document(document, metadata)?;

    for property in properties(&class) {
        if metadata.is_inherited_field(property.get_name()).is_some()
            && metadata.name != property.class()
        {
            continue;
        }
        load_property(&property, metadata)?;
    }

    let own_methods = php_reflection::class_info(class.get_name());
    for method in own_methods.iter().flat_map(|info| info.methods()) {
        if !method.is_public() {
            continue;
        }
        for attribute in
            AttributeReader::get_method_attributes(&metadata.name, method.name())?.iter()
        {
            let event = match attribute {
                MappingAttribute::PrePersist(_) => event::PRE_PERSIST,
                MappingAttribute::PostPersist(_) => event::POST_PERSIST,
                MappingAttribute::PreUpdate(_) => event::PRE_UPDATE,
                MappingAttribute::PostUpdate(_) => event::POST_UPDATE,
                MappingAttribute::PreRemove(_) => event::PRE_REMOVE,
                MappingAttribute::PostRemove(_) => event::POST_REMOVE,
                MappingAttribute::PostLoad(_) => event::POST_LOAD,
                _ => continue,
            };
            metadata.add_lifecycle_callback(method.name(), event)?;
        }
    }

    metadata.validate_class_mapping()
}

fn load_document(document: &Document, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    if let Some(referenceable) = document.referenceable {
        metadata.set_referenceable(referenceable)?;
    }
    if let Some(versionable) = &document.versionable {
        metadata.set_versioned(Some(versionable))?;
    }
    if let Some(unique_node_type) = document.unique_node_type {
        metadata.set_unique_node_type(unique_node_type);
    }
    if let Some(mixins) = &document.mixins {
        metadata.set_mixins(mixins.clone());
    }
    if let Some(inherit_mixins) = document.inherit_mixins {
        metadata.set_inherit_mixins(inherit_mixins);
    }
    if let Some(node_type) = &document.node_type {
        metadata.set_node_type(node_type);
    }
    if let Some(repository_class) = &document.repository_class {
        metadata.set_custom_repository_class_name(Some(repository_class))?;
    }
    if let Some(translator) = &document.translator {
        metadata.set_translator(Some(translator));
    }
    if let Some(child_classes) = &document.child_classes {
        metadata.set_child_classes(child_classes.clone());
    }
    if let Some(is_leaf) = document.is_leaf {
        metadata.set_is_leaf(is_leaf);
    }
    Ok(())
}

/// Maps a property. A second attribute gets the mapping of the first one
/// with its own values on top, as upstream's loop does.
fn load_property(
    property: &ReflectionProperty,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    let mut mapping = Mapping::new().with("fieldName", property.get_name());
    for attribute in AttributeReader::get_property_attributes(property)?.iter() {
        let cascade = match attribute {
            MappingAttribute::ParentDocument(attribute) => Some(&attribute.cascade),
            MappingAttribute::Child(attribute) => Some(&attribute.cascade),
            MappingAttribute::Children(attribute) => Some(&attribute.cascade),
            MappingAttribute::ReferenceOne(attribute) => Some(&attribute.0.cascade),
            MappingAttribute::ReferenceMany(attribute) => Some(&attribute.0.cascade),
            MappingAttribute::Referrers(attribute) => Some(&attribute.cascade),
            _ => None,
        };
        let map: fn(
            &mut ClassMetadataInfo,
            Mapping,
            Option<&ClassMetadataInfo>,
        ) -> Result<(), Thrown> = match attribute {
            MappingAttribute::Field(_) | MappingAttribute::Uuid(_) => ClassMetadataInfo::map_field,
            MappingAttribute::Id(_) => ClassMetadataInfo::map_id,
            MappingAttribute::Node(_) => ClassMetadataInfo::map_node,
            MappingAttribute::Nodename(_) => ClassMetadataInfo::map_nodename,
            MappingAttribute::ParentDocument(_) => ClassMetadataInfo::map_parent_document,
            MappingAttribute::Child(_) => ClassMetadataInfo::map_child,
            MappingAttribute::Children(_) => ClassMetadataInfo::map_children,
            MappingAttribute::ReferenceOne(_) => ClassMetadataInfo::map_many_to_one,
            MappingAttribute::ReferenceMany(_) => ClassMetadataInfo::map_many_to_many,
            MappingAttribute::Referrers(_) => ClassMetadataInfo::map_referrers,
            MappingAttribute::MixedReferrers(_) => ClassMetadataInfo::map_mixed_referrers,
            MappingAttribute::Locale(_) => ClassMetadataInfo::map_locale,
            MappingAttribute::Depth(_) => ClassMetadataInfo::map_depth,
            MappingAttribute::VersionName(_) => ClassMetadataInfo::map_version_name,
            MappingAttribute::VersionCreated(_) => ClassMetadataInfo::map_version_created,
            _ => continue,
        };

        mapping.merge(&attribute.properties());
        if let Some(cascade) = cascade {
            let modes = cascade.iter().flatten().map(String::as_str);
            mapping.set("cascade", cascade_mode(modes)?);
        }
        map(metadata, mapping.clone(), None)?;
    }
    Ok(())
}

/// `ReflectionClass::getProperties()`: the own properties of the class,
/// then those of its parents that are not private.
pub fn properties(class: &ReflectionClass) -> Vec<ReflectionProperty> {
    let mut properties: Vec<ReflectionProperty> = Vec::new();
    let mut current: Option<Arc<ClassInfo>> = php_reflection::class_info(class.get_name());
    while let Some(info) = current {
        for property in info.properties() {
            if properties
                .iter()
                .any(|known| known.get_name() == property.name())
            {
                continue;
            }
            if let Ok(property) = ReflectionProperty::new(info.name(), property.name())
                && (info.name() == class.get_name() || !property.is_private())
            {
                properties.push(property);
            }
        }
        current = info.parent().and_then(php_reflection::class_info);
    }
    properties
}
