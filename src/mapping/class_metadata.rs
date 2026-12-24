//! The mapping metadata of a document class.
//!
//! Upstream's object has public properties that the ODM reads everywhere
//! and that the drivers write. [`ClassMetadata`] is that object;
//! [`ClassMetadata::info`] gives a snapshot of its properties
//! ([`ClassMetadataInfo`]) and [`ClassMetadata::update`] changes them.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/ClassMetadata.php

use std::fmt;
use std::sync::{Arc, RwLock};

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::constants::Registry;
use php2rs_compatibility_tools::value::serialize::{Classes, Unserializer};
use php2rs_compatibility_tools::value::{
    Object, PhpArray, PhpObject, Thrown, Value, numeric, serialize,
};
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::mapping::{
    ClassMetadata as PersistenceClassMetadata, ReflectionService,
};
use php2rs_doctrine_persistence::php_reflection::{self, ReflectionClass, ReflectionProperty};
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::{ExceptionClass, RepositoryException};
use php2rs_phpcr_phpcr_utils::PathHelper;

use crate::exception::{BadMethodCallException, OutOfBoundsException};
use crate::mapping::mapping_array::Mapping;
use crate::mapping::mapping_exception::MappingException;
use crate::phpcr_exception::PHPCRException;
use crate::{event, instantiator, object};

/// `Doctrine\ODM\PHPCR\Mapping\ClassMetadata`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\ClassMetadata";

/// `ClassMetadata::MANY_TO_ONE`.
pub const MANY_TO_ONE: i64 = 4;
/// `ClassMetadata::MANY_TO_MANY`.
pub const MANY_TO_MANY: i64 = 8;

/// `ClassMetadata::CASCADE_PERSIST`.
pub const CASCADE_PERSIST: i64 = 1;
/// `ClassMetadata::CASCADE_REMOVE`.
pub const CASCADE_REMOVE: i64 = 2;
/// `ClassMetadata::CASCADE_MERGE`.
pub const CASCADE_MERGE: i64 = 4;
/// `ClassMetadata::CASCADE_DETACH`.
pub const CASCADE_DETACH: i64 = 8;
/// `ClassMetadata::CASCADE_REFRESH`.
pub const CASCADE_REFRESH: i64 = 16;
/// `ClassMetadata::CASCADE_TRANSLATION`.
pub const CASCADE_TRANSLATION: i64 = 32;
/// `ClassMetadata::CASCADE_ALL`.
pub const CASCADE_ALL: i64 = 255;

/// `ClassMetadata::GENERATOR_TYPE_NONE`: no generator is chosen yet.
pub const GENERATOR_TYPE_NONE: i64 = 0;
/// `ClassMetadata::GENERATOR_TYPE_REPOSITORY`: the repository gives the id.
pub const GENERATOR_TYPE_REPOSITORY: i64 = 1;
/// `ClassMetadata::GENERATOR_TYPE_ASSIGNED`: the application sets the id.
pub const GENERATOR_TYPE_ASSIGNED: i64 = 2;
/// `ClassMetadata::GENERATOR_TYPE_PARENT`: the parent and the node name.
pub const GENERATOR_TYPE_PARENT: i64 = 3;
/// `ClassMetadata::GENERATOR_TYPE_AUTO`: the parent and a generated name.
pub const GENERATOR_TYPE_AUTO: i64 = 4;

const VALID_VERSIONABLE_MAPPINGS: [&str; 2] = ["simple", "full"];

/// `constant('ClassMetadata::CASCADE_' . $name)`: `None` when it is not
/// defined.
pub(crate) fn cascade_constant(name: &str) -> Option<i64> {
    match name {
        "PERSIST" => Some(CASCADE_PERSIST),
        "REMOVE" => Some(CASCADE_REMOVE),
        "MERGE" => Some(CASCADE_MERGE),
        "DETACH" => Some(CASCADE_DETACH),
        "REFRESH" => Some(CASCADE_REFRESH),
        "TRANSLATION" => Some(CASCADE_TRANSLATION),
        "ALL" => Some(CASCADE_ALL),
        _ => None,
    }
}

/// The bits of a list of cascade modes: what every driver does.
pub(crate) fn cascade_mode<'a>(modes: impl IntoIterator<Item = &'a str>) -> Result<i64, Thrown> {
    modes.into_iter().try_fold(0, |cascade, mode| {
        cascade_constant(&mode.to_ascii_uppercase())
            .map(|bits| cascade | bits)
            .ok_or_else(|| {
                MappingException::thrown(format!("Cascade mode '{mode}' not supported."))
            })
    })
}

/// The PHPCR name that a mapping must have.
#[derive(Debug, Clone, Copy)]
enum PhpcrLabel {
    None,
    Property,
    NodeName,
}

impl PhpcrLabel {
    const fn key(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Property => Some("property"),
            Self::NodeName => Some("nodeName"),
        }
    }
}

fn push_unique(list: &mut Vec<String>, field_name: String) {
    if !list.contains(&field_name) {
        list.push(field_name);
    }
}

/// The properties of a [`ClassMetadata`].
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the properties of the PHP class"
)]
pub struct ClassMetadataInfo {
    /// `$reflFields`: the reflection of each mapped property.
    pub refl_fields: IndexMap<String, ReflectionProperty>,
    /// `$idGenerator`: one of the `GENERATOR_TYPE_` constants.
    pub id_generator: i64,
    /// `$identifier`: the field for the path of the document.
    pub identifier: Option<String>,
    /// `$uuidFieldName`: the field for the `jcr:uuid`.
    pub uuid_field_name: Option<String>,
    /// `$name`: the name of the document class.
    pub name: String,
    namespace: String,
    /// `$nodeType`: the primary type of the node.
    pub node_type: String,
    /// `$mixins`: additional mixin types.
    pub mixins: Vec<String>,
    /// `$inheritMixins`: whether the mixins of the parent class apply.
    pub inherit_mixins: bool,
    /// `$node`: the field for the PHPCR node.
    pub node: Option<String>,
    /// `$nodename`: the field for the name of the node.
    pub nodename: Option<String>,
    /// `$parentMapping`: the field for the parent document.
    pub parent_mapping: Option<String>,
    /// `$customRepositoryClassName`.
    pub custom_repository_class_name: Option<String>,
    /// `$fieldMappings`: the names of the mapped fields.
    pub field_mappings: Vec<String>,
    /// `$mappings`: every mapping by the name of its property.
    pub mappings: IndexMap<String, Mapping>,
    /// `$lifecycleCallbacks`: the callbacks of each event.
    pub lifecycle_callbacks: IndexMap<String, Vec<String>>,
    /// `$reflClass`.
    pub refl_class: Option<ReflectionClass>,
    /// `$isMappedSuperclass`.
    pub is_mapped_superclass: bool,
    /// `$referenceMappings`: the names of the reference fields.
    pub reference_mappings: Vec<String>,
    /// `$childMappings`: the names of the child fields.
    pub child_mappings: Vec<String>,
    /// `$childrenMappings`: the names of the children fields.
    pub children_mappings: Vec<String>,
    /// `$referrersMappings`: the names of the referrers fields.
    pub referrers_mappings: Vec<String>,
    /// `$mixedReferrersMappings`: the names of the mixed referrers fields.
    pub mixed_referrers_mappings: Vec<String>,
    /// `$localeMapping`: the field for the locale.
    pub locale_mapping: Option<String>,
    /// `$depthMapping`: the field for the depth.
    pub depth_mapping: Option<String>,
    /// `$versionNameField`: the field for the name of the version.
    pub version_name_field: Option<String>,
    /// `$versionCreatedField`: the field for the date of the version.
    pub version_created_field: Option<String>,
    /// `$translatableFields`: the names of the translated fields.
    pub translatable_fields: Vec<String>,
    /// `$versionable`: `simple`, `full`, or `None` for `false`.
    pub versionable: Option<String>,
    /// `$referenceable`.
    pub referenceable: bool,
    /// `$uniqueNodeType`.
    pub unique_node_type: bool,
    /// `$translator`: the key of the translation strategy.
    pub translator: Option<String>,
    /// `$parentClasses`: the mapped parent classes.
    pub parent_classes: Vec<String>,
    /// `$childClasses`: the classes that children can have.
    pub child_classes: Vec<String>,
    /// `$isLeaf`: the document cannot have children.
    pub is_leaf: bool,
    inherited_fields: IndexMap<String, String>,
}

impl ClassMetadataInfo {
    fn new(class_name: &str) -> Self {
        Self {
            name: class_name.to_owned(),
            node_type: "nt:unstructured".to_owned(),
            inherit_mixins: true,
            ..Self::default()
        }
    }

    /// `initializeReflection()`.
    pub fn initialize_reflection(
        &mut self,
        refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        self.refl_class = Some(refl_service.get_class(&self.name)?);
        self.namespace = refl_service.get_class_namespace(&self.name)?;
        Ok(())
    }

    /// `wakeupReflection()`: restores what [`ClassMetadata::serialize`]
    /// does not store.
    pub fn wakeup_reflection(
        &mut self,
        refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        self.initialize_reflection(refl_service)?;
        let mut field_names = self.get_field_names();
        field_names.extend(self.get_association_names());
        for field_name in field_names {
            let declared = self
                .mappings
                .get(&field_name)
                .and_then(|mapping| mapping.text("declared"));
            let refl_field =
                ReflectionProperty::new(declared.as_deref().unwrap_or(&self.name), &field_name)?;
            self.refl_fields.insert(field_name, refl_field);
        }
        Ok(())
    }

    /// `isValidNodename()`: `None` for a valid name, else the exception.
    pub fn is_valid_nodename(node_name: &str) -> Option<Thrown> {
        let parts: Vec<&str> = node_name.split(':').collect();
        let (first, second) = match parts.as_slice() {
            [first] => (*first, None),
            [first, second] => (*first, Some(*second)),
            _ => {
                return Some(RepositoryException::thrown(format!(
                    "Name contains illegal characters: {node_name}"
                )));
            }
        };
        if first.is_empty() {
            return Some(RepositoryException::thrown(format!(
                "Name may not be empty: {node_name}"
            )));
        }
        if let Err(error) = PathHelper::assert_valid_local_name(first, true) {
            return Some(error);
        }
        let second = second?;
        // The first part was the namespace prefix, also check the name.
        if let Err(error) = PathHelper::assert_valid_local_name(second, true) {
            return Some(error);
        }
        second.is_empty().then(|| {
            RepositoryException::thrown(format!("Local name may not be empty: {node_name}"))
        })
    }

    /// `validateIdentifier()`: the class has what its id strategy needs.
    pub fn validate_identifier(&mut self) -> Result<(), Thrown> {
        if self.is_mapped_superclass {
            return Ok(());
        }
        if self.is_id_generator_none() {
            self.determine_id_strategy();
        }
        let missing = match self.id_generator {
            GENERATOR_TYPE_PARENT => (self.parent_mapping.is_none() || self.nodename.is_none())
                .then_some("parent and nodename"),
            GENERATOR_TYPE_AUTO => self.parent_mapping.is_none().then_some("parent"),
            GENERATOR_TYPE_REPOSITORY => {
                if self.custom_repository_class_name.is_none() {
                    return Err(MappingException::repository_required(&self.name));
                }
                None
            }
            _ => self.identifier.is_none().then_some("identifier"),
        };
        missing.map_or(Ok(()), |what| {
            Err(MappingException::identifier_required(&self.name, what))
        })
    }

    /// `validateChildClasses()`: a leaf has no child classes.
    pub fn validate_child_classes(&self) -> Result<(), Thrown> {
        if self.is_leaf && !self.child_classes.is_empty() {
            return Err(MappingException::thrown(format!(
                "Cannot map a document as a leaf and define child classes for \"{}\"",
                self.name
            )));
        }
        Ok(())
    }

    /// `assertValidChildClass()`: a document of `class` can be a child.
    pub fn assert_valid_child_class(&self, class: &Self) -> Result<(), Thrown> {
        if self.is_leaf {
            return Err(OutOfBoundsException::thrown(format!(
                "Document \"{}\" has been mapped as a leaf. It cannot have children",
                self.name
            )));
        }
        let child_classes = self.get_child_classes();
        if child_classes.is_empty() {
            return Ok(());
        }
        for child_class in child_classes {
            if class.name == *child_class
                || class.get_reflection_class()?.is_subclass_of(child_class)
            {
                return Ok(());
            }
        }
        Err(OutOfBoundsException::thrown(format!(
            "Document \"{}\" does not allow children of type \"{}\". Allowed child classes \"{}\"",
            self.name,
            class.name,
            child_classes.join("\", \"")
        )))
    }

    /// `validateReferenceable()`: a UUID field needs a UUID.
    pub fn validate_referenceable(&self) -> Result<(), Thrown> {
        match &self.uuid_field_name {
            Some(field) if !self.referenceable && self.versionable.as_deref() != Some("full") => {
                Err(MappingException::not_referenceable(&self.name, field))
            }
            _ => Ok(()),
        }
    }

    /// `validateReferences()`: the target classes exist.
    pub fn validate_references(&self) -> Result<(), Thrown> {
        for mapping in self
            .reference_mappings
            .iter()
            .filter_map(|field_name| self.mappings.get(field_name))
        {
            let target = mapping.string("targetDocument");
            if mapping.is_truthy("targetDocument") && !type_exists(&target) {
                return Err(MappingException::invalid_target_document_class(
                    &target,
                    &self.name,
                    &mapping.field_name(),
                ));
            }
        }
        Ok(())
    }

    /// `validateTranslatables()`: translated fields need a translator.
    pub fn validate_translatables(&self) -> Result<(), Thrown> {
        if self.translator.is_none() && !self.translatable_fields.is_empty() {
            return Err(MappingException::no_translator_strategy(
                &self.name,
                &self.translatable_fields,
            ));
        }
        Ok(())
    }

    /// `validateLifecycleCallbacks()`: the methods exist.
    pub fn validate_lifecycle_callbacks(
        &self,
        refl_service: &dyn ReflectionService,
    ) -> Result<(), Thrown> {
        for callback in self.lifecycle_callbacks.values().flatten() {
            if !refl_service.has_public_method(&self.name, callback) {
                return Err(MappingException::lifecycle_callback_method_not_found(
                    &self.name, callback,
                ));
            }
        }
        Ok(())
    }

    /// `setIdentifier()`.
    pub fn set_identifier(&mut self, identifier: &str) -> Result<(), Thrown> {
        if self
            .identifier
            .as_deref()
            .is_some_and(|known| known != identifier)
        {
            return Err(MappingException::thrown(
                "Cannot map the identifier to more than one property",
            ));
        }
        self.identifier = Some(identifier.to_owned());
        Ok(())
    }

    /// `setCustomRepositoryClassName()`: a name without a namespace is one
    /// in the namespace of the document.
    pub fn set_custom_repository_class_name(
        &mut self,
        repository_class_name: Option<&str>,
    ) -> Result<(), Thrown> {
        self.custom_repository_class_name = self.fully_qualified_class_name(repository_class_name);
        match &self.custom_repository_class_name {
            Some(class) if !class.is_empty() && !php_reflection::class_exists(class) => {
                Err(MappingException::repository_not_existing(&self.name, class))
            }
            _ => Ok(()),
        }
    }

    /// `hasLifecycleCallbacks()`.
    pub fn has_lifecycle_callbacks(&self, lifecycle_event: &str) -> bool {
        self.lifecycle_callbacks.contains_key(lifecycle_event)
    }

    /// `getLifecycleCallbacks()`.
    pub fn get_lifecycle_callbacks(&self, event: &str) -> &[String] {
        self.lifecycle_callbacks
            .get(event)
            .map_or(&[], Vec::as_slice)
    }

    /// `addLifecycleCallback()`.
    pub fn add_lifecycle_callback(&mut self, callback: &str, event: &str) -> Result<(), Thrown> {
        if !event::LIFECYCLE_CALLBACKS.contains(&event) {
            return Err(MappingException::thrown(format!(
                "{event} is not a valid lifecycle callback event"
            )));
        }
        self.lifecycle_callbacks
            .entry(event.to_owned())
            .or_default()
            .push(callback.to_owned());
        Ok(())
    }

    /// `setLifecycleCallbacks()`.
    pub fn set_lifecycle_callbacks(&mut self, callbacks: IndexMap<String, Vec<String>>) {
        self.lifecycle_callbacks = callbacks;
    }

    /// `setVersioned()`: `simple`, `full`, or `None` for `false`.
    pub fn set_versioned(&mut self, versionable: Option<&str>) -> Result<(), Thrown> {
        if let Some(versionable) = versionable
            && !VALID_VERSIONABLE_MAPPINGS.contains(&versionable)
        {
            return Err(MappingException::thrown(format!(
                "Invalid value in \"{}\" for the versionable mapping: \"{versionable}\"",
                self.name
            )));
        }
        self.versionable = versionable.map(str::to_owned);
        Ok(())
    }

    /// `setReferenceable()`: a child class cannot take it back.
    pub fn set_referenceable(&mut self, referenceable: bool) -> Result<(), Thrown> {
        if self.referenceable && !referenceable {
            return Err(MappingException::thrown(
                "Can not overwrite referenceable attribute to false in child class",
            ));
        }
        self.referenceable = referenceable;
        Ok(())
    }

    /// `setUniqueNodeType()`.
    pub const fn set_unique_node_type(&mut self, unique_node_type: bool) {
        self.unique_node_type = unique_node_type;
    }

    /// `hasUniqueNodeType()`.
    pub const fn has_unique_node_type(&self) -> bool {
        self.unique_node_type
    }

    /// `setNodeType()`.
    pub fn set_node_type(&mut self, node_type: &str) {
        node_type.clone_into(&mut self.node_type);
    }

    /// `getNodeType()`.
    pub fn get_node_type(&self) -> &str {
        &self.node_type
    }

    /// `setMixins()`.
    pub fn set_mixins(&mut self, mixins: Vec<String>) {
        self.mixins = mixins;
    }

    /// `getMixins()`.
    pub fn get_mixins(&self) -> &[String] {
        &self.mixins
    }

    /// `setInheritMixins()`.
    pub const fn set_inherit_mixins(&mut self, inherit_mixins: bool) {
        self.inherit_mixins = inherit_mixins;
    }

    /// `getInheritMixins()`.
    pub const fn get_inherit_mixins(&self) -> bool {
        self.inherit_mixins
    }

    /// `getReflectionProperties()`.
    pub const fn get_reflection_properties(&self) -> &IndexMap<String, ReflectionProperty> {
        &self.refl_fields
    }

    /// `getReflectionProperty()`: PHP's `TypeError` for a field that is not
    /// mapped.
    pub fn get_reflection_property(&self, name: &str) -> Result<&ReflectionProperty, Thrown> {
        self.refl_fields.get(name).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!("{CLASS}::getReflectionProperty(): Return value must be of type ReflectionProperty, null returned"),
                0,
            )
        })
    }

    /// `getNamespace()`: the namespace of the document class.
    pub fn get_namespace(&self) -> &str {
        &self.namespace
    }

    /// `mapId()`.
    pub fn map_id(&mut self, mut mapping: Mapping, inherited: Option<&Self>) -> Result<(), Thrown> {
        if mapping.get("id").identical(&Value::Bool(true)) {
            mapping.set("type", "string");
            self.set_identifier(&mapping.field_name())?;
            if !mapping.get("strategy").is_null() {
                self.set_id_generator_by_name(&mapping.get("strategy"))?;
            }
        }
        self.validate_and_complete_field_mapping(mapping, inherited, false, PhpcrLabel::None)
            .map(drop)
    }

    /// `mapNode()`.
    pub fn map_node(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        mapping.set("type", "node");
        let mapping = self.validate_and_complete_field_mapping(
            mapping,
            inherited,
            false,
            PhpcrLabel::Property,
        )?;
        self.node = Some(mapping.field_name());
        Ok(())
    }

    /// Maps one of the fields that have no PHPCR property.
    fn map_special(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
        r#type: &str,
    ) -> Result<String, Thrown> {
        mapping.set("type", r#type);
        self.validate_and_complete_field_mapping(mapping, inherited, false, PhpcrLabel::None)
            .map(|mapping| mapping.field_name())
    }

    /// `mapNodename()`.
    pub fn map_nodename(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        self.nodename = Some(self.map_special(mapping, inherited, "nodename")?);
        Ok(())
    }

    /// `mapParentDocument()`.
    pub fn map_parent_document(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        default_cascade(&mut mapping);
        mapping.set("type", "parent");
        let mapping = self.validate_and_complete_field_mapping(
            mapping,
            inherited,
            false,
            PhpcrLabel::Property,
        )?;
        self.parent_mapping = Some(mapping.field_name());
        Ok(())
    }

    /// `mapChild()`.
    pub fn map_child(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        default_cascade(&mut mapping);
        mapping.set("type", "child");
        let mapping = self.validate_and_complete_field_mapping(
            mapping,
            inherited,
            false,
            PhpcrLabel::NodeName,
        )?;
        let node_name = mapping.string("nodeName");
        let field_name = mapping.field_name();
        if let Some(exception) = Self::is_valid_nodename(&node_name) {
            return Err(MappingException::illegal_child_name(
                &self.name,
                &field_name,
                &node_name,
                Some(exception),
            ));
        }
        push_unique(&mut self.child_mappings, field_name);
        Ok(())
    }

    /// `mapChildren()`.
    pub fn map_children(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        default_cascade(&mut mapping);
        mapping.set("type", "children");
        let mapping =
            self.validate_and_complete_field_mapping(mapping, inherited, false, PhpcrLabel::None)?;
        let field_name = mapping.field_name();
        let is_numeric = match mapping.get("fetchDepth") {
            Value::Int(_) | Value::Float(_) => true,
            Value::String(text) => numeric::is_numeric(text.as_bytes()),
            _ => false,
        };
        if !is_numeric {
            return Err(MappingException::thrown(format!(
                "fetchDepth option must be a numerical value (is \"{}\") on children mapping \"{field_name}\" of document {}",
                mapping.string("fetchDepth"),
                self.name
            )));
        }
        push_unique(&mut self.children_mappings, field_name);
        Ok(())
    }

    /// `mapReferrers()`.
    pub fn map_referrers(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        if !mapping.is_truthy("referencedBy") {
            return Err(MappingException::referrer_without_referenced_by(
                &self.name,
                &mapping.field_name(),
            ));
        }
        if !mapping.is_truthy("referringDocument") {
            return Err(MappingException::referrer_without_referring_document(
                &self.name,
                &mapping.field_name(),
            ));
        }
        default_cascade(&mut mapping);
        mapping.set("sourceDocument", self.name.as_str());
        let referring = self
            .fully_qualified_class_name(mapping.text("referringDocument").as_deref())
            .unwrap_or_default();
        mapping.set("referringDocument", referring);
        mapping.set("type", "referrers");
        let mapping =
            self.validate_and_complete_association_mapping(mapping, inherited, PhpcrLabel::None)?;
        push_unique(&mut self.referrers_mappings, mapping.field_name());
        Ok(())
    }

    /// `mapMixedReferrers()`.
    pub fn map_mixed_referrers(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        let reference_type = mapping.get("referenceType");
        let is_valid = match &reference_type {
            Value::Null => mapping.has("referenceType"),
            Value::String(text) => *text == *"weak" || *text == *"hard",
            _ => false,
        };
        if !is_valid {
            return Err(MappingException::thrown(format!(
                "You have to specify a \"referenceType\" for the \"{}\" mapping which must be null, \"weak\" or \"hard\": {}",
                self.name,
                mapping.string("referenceType")
            )));
        }
        if mapping.has("referencedBy") {
            return Err(MappingException::thrown(format!(
                "MixedReferrers has no referredBy attribute, use Referrers for this: \"{}\"",
                mapping.field_name()
            )));
        }
        if !mapping.is_truthy("cascade") {
            mapping.set("cascade", Value::Null);
        }
        let field_name = self.map_special(mapping, inherited, "mixedreferrers")?;
        push_unique(&mut self.mixed_referrers_mappings, field_name);
        Ok(())
    }

    /// `mapLocale()`.
    pub fn map_locale(&mut self, mapping: Mapping, inherited: Option<&Self>) -> Result<(), Thrown> {
        self.locale_mapping = Some(self.map_special(mapping, inherited, "locale")?);
        Ok(())
    }

    /// `mapDepth()`.
    pub fn map_depth(&mut self, mapping: Mapping, inherited: Option<&Self>) -> Result<(), Thrown> {
        self.depth_mapping = Some(self.map_special(mapping, inherited, "depth")?);
        Ok(())
    }

    /// `mapVersionName()`.
    pub fn map_version_name(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        self.version_name_field = Some(self.map_special(mapping, inherited, "versionname")?);
        Ok(())
    }

    /// `mapVersionCreated()`.
    pub fn map_version_created(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        self.version_created_field =
            Some(self.map_special(mapping, inherited, "versioncreated")?);
        Ok(())
    }

    /// `mapLifecycleCallbacks()`.
    pub fn map_lifecycle_callbacks(&mut self, mapping: IndexMap<String, Vec<String>>) {
        self.set_lifecycle_callbacks(mapping);
    }

    fn validate_and_complete_field_mapping(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
        is_field: bool,
        phpcr_label: PhpcrLabel,
    ) -> Result<Mapping, Thrown> {
        let field_name = mapping.field_name();
        if let Some(inherited) = inherited {
            if !mapping.has("inherited") {
                self.inherited_fields
                    .insert(field_name.clone(), inherited.name.clone());
            }
            if !mapping.has("declared") {
                mapping.set("declared", inherited.name.as_str());
            }
            let property = inherited.get_reflection_property(&field_name)?.clone();
            self.refl_fields.insert(field_name.clone(), property);
            self.mappings.insert(field_name, mapping.clone());
            return Ok(mapping);
        }

        if !mapping.is_truthy("fieldName") {
            return Err(MappingException::thrown(format!(
                "Mapping a property requires to specify the field name in \"{}\".",
                self.name
            )));
        }
        if !matches!(mapping.get("fieldName"), Value::String(_)) {
            return Err(MappingException::thrown(format!(
                "Field name must be of type string in \"{}\".",
                self.name
            )));
        }

        let refl_class = self.get_reflection_class()?;
        if !refl_class.has_property(&field_name) {
            return Err(MappingException::class_has_no_field(
                &self.name,
                &field_name,
            ));
        }
        let refl_prop = refl_class.get_property(&field_name)?;

        if !mapping.is_truthy("property") {
            mapping.set("property", field_name.as_str());
        }
        if let Some(label) = phpcr_label.key()
            && !mapping.is_truthy(label)
        {
            mapping.set(label, field_name.as_str());
        }

        if is_field && !mapping.get("assoc").is_null() {
            mapping.set("multivalue", true);
            let property = mapping.property();
            if !mapping.is_truthy("assoc") {
                mapping.set("assoc", format!("{property}Keys"));
            }
            mapping.set("assocNulls", format!("{property}Nulls"));
        }

        if let Some(known) = self.mappings.get(&field_name)
            && (!is_field
                || !mapping.is_truthy("type")
                || !known.get("type").identical(&mapping.get("type")))
        {
            return Err(MappingException::duplicate_field_mapping(
                &self.name,
                &field_name,
            ));
        }

        if !mapping.has("type") {
            return Err(MappingException::missing_type_definition(
                &self.name,
                &field_name,
            ));
        }
        if mapping.is_type("int") {
            mapping.set("type", "long");
        } else if mapping.is_type("float") {
            mapping.set("type", "double");
        }

        self.refl_fields.insert(field_name.clone(), refl_prop);
        self.mappings.insert(field_name, mapping.clone());
        Ok(mapping)
    }

    fn validate_and_complete_association_mapping(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
        phpcr_label: PhpcrLabel,
    ) -> Result<Mapping, Thrown> {
        let mut mapping =
            self.validate_and_complete_field_mapping(mapping, inherited, false, phpcr_label)?;
        if inherited.is_some() {
            return Ok(mapping);
        }

        mapping.set("sourceDocument", self.name.as_str());
        if mapping.has("targetDocument") {
            let target = self.fully_qualified_class_name(mapping.text("targetDocument").as_deref());
            mapping.set("targetDocument", target.map_or(Value::Null, Value::from));
        }
        if !mapping.is_truthy("strategy") {
            mapping.set("strategy", "weak");
        } else if !matches!(
            mapping.string("strategy").as_str(),
            "weak" | "hard" | "path"
        ) {
            return Err(MappingException::thrown(format!(
                "The attribute \"strategy\" for the \"{}\" association has to be either a null, \"weak\", \"hard\" or \"path\": \"{}\"",
                self.name,
                mapping.string("strategy")
            )));
        }
        default_cascade(&mut mapping);

        self.mappings.insert(mapping.field_name(), mapping.clone());
        Ok(mapping)
    }

    /// `validateClassMapping()`: the checks that need all mappings.
    pub fn validate_class_mapping(&mut self) -> Result<(), Thrown> {
        // Associative array fields need a separate property to store the
        // keys: the generated or given name must not be that of another
        // mapping.
        let mut assoc_fields: IndexMap<String, &str> = IndexMap::new();
        for field_name in &self.field_mappings {
            let Some(assoc) = self
                .mappings
                .get(field_name)
                .filter(|mapping| mapping.is_truthy("assoc"))
                .map(|mapping| mapping.string("assoc"))
            else {
                continue;
            };
            if self.mappings.contains_key(&assoc) {
                return Err(MappingException::assoc_overlapping_field_definition(
                    &self.name, field_name, &assoc,
                ));
            }
            if let Some(overlapping) = assoc_fields.get(&assoc) {
                return Err(MappingException::assoc_overlapping_assoc_definition(
                    &self.name,
                    field_name,
                    overlapping,
                ));
            }
            assoc_fields.insert(assoc, field_name);
        }

        for (annotation, field) in [
            ("@VersionName", &self.version_name_field),
            ("@VersionCreated", &self.version_created_field),
        ] {
            if let Some(field) = field
                && self.versionable.is_none()
            {
                return Err(MappingException::thrown(format!(
                    "You cannot use the {annotation} mapping on the non-versionable document {} (field = {field})",
                    self.name
                )));
            }
        }

        if !self.translatable_fields.is_empty() && self.locale_mapping.is_none() {
            return Err(MappingException::thrown(format!(
                "You must define a locale mapping for translatable document \"{}\"",
                self.name
            )));
        }

        self.validate_referrers()?;
        self.validate_identifier()
    }

    /// Mixed referrers are allowed on documents that are not
    /// referenceable: maybe `mix:referenceable` is just not mapped.
    fn validate_referrers(&self) -> Result<(), Thrown> {
        if self.referrers_mappings.is_empty() {
            return Ok(());
        }
        if !self.referenceable {
            return Err(MappingException::thrown(format!(
                "You can not have referrers mapped on document \"{}\" as the document is not referenceable",
                self.name
            )));
        }
        for mapping in self
            .referrers_mappings
            .iter()
            .filter_map(|name| self.mappings.get(name))
        {
            let referring = mapping.string("referringDocument");
            let field_name = mapping.field_name();
            // Only a check with reflection: more could run into endless
            // loops.
            if !type_exists(&referring) {
                return Err(MappingException::thrown(format!(
                    "Invalid referrer mapping on document \"{}\" for field \"{field_name}\": The referringDocument class \"{referring}\" does not exist",
                    self.name
                )));
            }
            let referenced_by = mapping.string("referencedBy");
            if !ReflectionClass::new(&referring)?.has_property(&referenced_by) {
                return Err(MappingException::thrown(format!(
                    "Invalid referrer mapping on document \"{}\" for field \"{field_name}\": The referringDocument \"{referring}\" has no property \"{referenced_by}\"",
                    self.name
                )));
            }
        }
        Ok(())
    }

    /// Determines the id strategy from the mapped fields.
    ///
    /// Upstream then throws when `getIdentifier()` is empty, but that is
    /// always an array of one: [`validate_identifier`](Self::validate_identifier)
    /// reports the missing identifier.
    const fn determine_id_strategy(&mut self) {
        self.id_generator = match (&self.parent_mapping, &self.nodename) {
            (Some(_), Some(_)) => GENERATOR_TYPE_PARENT,
            (Some(_), None) => GENERATOR_TYPE_AUTO,
            (None, _) => GENERATOR_TYPE_ASSIGNED,
        };
    }

    /// `mapManyToOne()`.
    pub fn map_many_to_one(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        self.map_reference(mapping, inherited, MANY_TO_ONE)
    }

    /// `mapManyToMany()`.
    pub fn map_many_to_many(
        &mut self,
        mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        self.map_reference(mapping, inherited, MANY_TO_MANY)
    }

    fn map_reference(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
        r#type: i64,
    ) -> Result<(), Thrown> {
        mapping.set("type", r#type);
        let mapping = self.validate_and_complete_association_mapping(
            mapping,
            inherited,
            PhpcrLabel::Property,
        )?;
        push_unique(&mut self.reference_mappings, mapping.field_name());
        Ok(())
    }

    /// `setIdGenerator()` with the name of a strategy or its number.
    fn set_id_generator_by_name(&mut self, generator: &Value) -> Result<(), Thrown> {
        self.id_generator = match generator {
            Value::Int(generator) => *generator,
            other => {
                let name = other
                    .to_php_string()
                    .map_or_default(|name| name.to_string_lossy().to_ascii_uppercase());
                match name.as_str() {
                    "NONE" => GENERATOR_TYPE_NONE,
                    "REPOSITORY" => GENERATOR_TYPE_REPOSITORY,
                    "ASSIGNED" => GENERATOR_TYPE_ASSIGNED,
                    "PARENT" => GENERATOR_TYPE_PARENT,
                    "AUTO" => GENERATOR_TYPE_AUTO,
                    _ => {
                        return Err(Thrown::new(
                            "Error",
                            format!("Undefined constant {CLASS}::GENERATOR_TYPE_{name}"),
                            0,
                        ));
                    }
                }
            }
        };
        Ok(())
    }

    /// `setTranslator()`.
    pub fn set_translator(&mut self, translator: Option<&str>) {
        self.translator = translator.map(str::to_owned);
    }

    /// `setParentClasses()`.
    pub fn set_parent_classes(&mut self, parent_classes: Vec<String>) {
        self.parent_classes = parent_classes;
    }

    /// `getParentClasses()`.
    pub fn get_parent_classes(&self) -> &[String] {
        &self.parent_classes
    }

    /// `getChildClasses()`: the classes that children can have; empty for
    /// any class.
    pub fn get_child_classes(&self) -> &[String] {
        &self.child_classes
    }

    /// `setChildClasses()`.
    pub fn set_child_classes(&mut self, child_classes: Vec<String>) {
        self.child_classes = child_classes;
    }

    /// `isLeaf()`.
    pub const fn is_leaf(&self) -> bool {
        self.is_leaf
    }

    /// `setIsLeaf()`.
    pub const fn set_is_leaf(&mut self, is_leaf: bool) {
        self.is_leaf = is_leaf;
    }

    /// `isIdGeneratorRepository()`.
    pub const fn is_id_generator_repository(&self) -> bool {
        self.id_generator == GENERATOR_TYPE_REPOSITORY
    }

    /// `isIdGeneratorNone()`.
    pub const fn is_id_generator_none(&self) -> bool {
        self.id_generator == GENERATOR_TYPE_NONE
    }

    /// `getReflectionClass()`: PHP's `Error` before
    /// [`initialize_reflection`](Self::initialize_reflection).
    pub fn get_reflection_class(&self) -> Result<&ReflectionClass, Thrown> {
        self.refl_class.as_ref().ok_or_else(|| {
            Thrown::new(
                "Error",
                format!(
                    "Typed property {CLASS}::$reflClass must not be accessed before initialization"
                ),
                0,
            )
        })
    }

    /// `isIdentifier()`.
    pub fn is_identifier(&self, field_name: &str) -> bool {
        self.identifier.as_deref() == Some(field_name)
    }

    /// `hasField()`: a mapped field that is not an association.
    pub fn has_field<'a>(&self, field_name: impl Into<Option<&'a str>>) -> bool {
        let Some(field_name) = field_name.into() else {
            return false;
        };
        self.field_mappings.iter().any(|known| known == field_name)
            || self.inherited_fields.contains_key(field_name)
            || [
                &self.identifier,
                &self.locale_mapping,
                &self.depth_mapping,
                &self.node,
                &self.nodename,
                &self.version_name_field,
                &self.version_created_field,
            ]
            .into_iter()
            .any(|known| known.as_deref() == Some(field_name))
    }

    /// `hasAssociation()`.
    pub fn has_association(&self, field_name: &str) -> bool {
        self.mappings.get(field_name).is_some_and(|mapping| {
            mapping.is_association(MANY_TO_ONE)
                || mapping.is_association(MANY_TO_MANY)
                || ["referrers", "mixedreferrers", "children", "child", "parent"]
                    .into_iter()
                    .any(|r#type| mapping.is_type(r#type))
        })
    }

    /// `getAssociation()`.
    pub fn get_association(&self, field_name: &str) -> Result<&Mapping, Thrown> {
        self.mappings
            .get(field_name)
            .filter(|_| self.has_association(field_name))
            .ok_or_else(|| MappingException::association_not_found(&self.name, field_name))
    }

    /// `isSingleValuedAssociation()`.
    pub fn is_single_valued_association(&self, field_name: &str) -> bool {
        self.child_mappings.iter().any(|known| known == field_name)
            || self.parent_mapping.as_deref() == Some(field_name)
            || self.is_reference_of(field_name, MANY_TO_ONE)
    }

    fn is_reference_of(&self, field_name: &str, r#type: i64) -> bool {
        self.reference_mappings
            .iter()
            .any(|known| known == field_name)
            && self
                .mappings
                .get(field_name)
                .is_some_and(|mapping| mapping.is_association(r#type))
    }

    /// `isCollectionValuedAssociation()`.
    pub fn is_collection_valued_association(&self, field_name: &str) -> bool {
        self.is_reference_of(field_name, MANY_TO_MANY)
            || [
                &self.referrers_mappings,
                &self.mixed_referrers_mappings,
                &self.children_mappings,
            ]
            .into_iter()
            .flatten()
            .any(|known| known == field_name)
    }

    /// `getFieldNames()`.
    pub fn get_field_names(&self) -> Vec<String> {
        let special = [
            &self.identifier,
            &self.uuid_field_name,
            &self.locale_mapping,
            &self.depth_mapping,
            &self.node,
            &self.nodename,
            &self.version_name_field,
            &self.version_created_field,
        ];
        self.field_mappings
            .iter()
            .chain(special.into_iter().flatten())
            .cloned()
            .collect()
    }

    /// `getAssociationNames()`.
    pub fn get_association_names(&self) -> Vec<String> {
        let mut associations: Vec<String> = Vec::new();
        for name in [
            &self.reference_mappings,
            &self.referrers_mappings,
            &self.mixed_referrers_mappings,
            &self.children_mappings,
            &self.child_mappings,
        ]
        .into_iter()
        .flatten()
        {
            push_unique(&mut associations, name.clone());
        }
        associations.extend(self.parent_mapping.clone());
        associations
    }

    /// `getTypeOfField()`: only for fields, not for associations.
    pub fn get_type_of_field(&self, field_name: &str) -> Option<String> {
        self.field_mappings
            .iter()
            .any(|known| known == field_name)
            .then(|| self.mappings.get(field_name)?.text("type"))
            .flatten()
    }

    /// `getAssociationTargetClass()`.
    pub fn get_association_target_class(&self, assoc_name: &str) -> Result<String, Thrown> {
        self.mappings
            .get(assoc_name)
            .filter(|mapping| mapping.is_truthy("targetDocument"))
            .map(|mapping| mapping.string("targetDocument"))
            .ok_or_else(|| {
                MappingException::thrown(format!(
                    "Association name expected, \"{assoc_name}\" is not an association in \"{}\".",
                    self.name
                ))
            })
    }

    /// `isInheritedField()`: the class that the field comes from.
    pub fn is_inherited_field(&self, field_name: &str) -> Option<&str> {
        self.inherited_fields.get(field_name).map(String::as_str)
    }

    /// `isNullable()`.
    pub fn is_nullable(&self, field_name: &str) -> Result<bool, Thrown> {
        Ok(self.get_field_mapping(field_name)?.is_truthy("nullable"))
    }

    /// `mapField()`.
    pub fn map_field(
        &mut self,
        mut mapping: Mapping,
        inherited: Option<&Self>,
    ) -> Result<(), Thrown> {
        let field_name = mapping.field_name();
        let is_true = |mapping: &Mapping, key: &str| mapping.get(key).identical(&Value::Bool(true));
        let parent_mapping = self.mappings.get(&field_name).cloned();

        if inherited.is_none() {
            if is_true(&mapping, "id") {
                mapping.set("type", "string");
                self.set_identifier(&field_name)?;
                if mapping.has("strategy") {
                    self.set_id_generator_by_name(&mapping.get("strategy"))?;
                }
            } else if is_true(&mapping, "uuid") {
                mapping.set("type", "string");
                mapping.set("property", "jcr:uuid");
            }

            if let Some(parent) = parent_mapping.as_ref().filter(|p| p.has("type")) {
                if mapping.has("type") && !parent.get("type").identical(&mapping.get("type")) {
                    return Err(MappingException::thrown(format!(
                        "You cannot change the type of a field via inheritance in \"{}\"",
                        self.name
                    )));
                }
                mapping.set("type", parent.get("type"));
            }
        }

        if mapping.property() == "jcr:uuid" {
            if self.uuid_field_name.is_some() {
                return Err(MappingException::thrown(format!(
                    "You can only designate a single \"Uuid\" field in \"{}\"",
                    self.name
                )));
            }
            self.uuid_field_name = Some(field_name);
        }

        if inherited.is_none() {
            if let Some(parent) = parent_mapping.as_ref().filter(|p| p.has("multivalue")) {
                mapping.set("multivalue", parent.get("multivalue"));
                if parent.has("assoc") {
                    mapping.set("assoc", parent.get("assoc"));
                }
            } else if !mapping.has("multivalue") {
                mapping.set("multivalue", false);
            }
            if !mapping.has("nullable") {
                let nullable = match parent_mapping.as_ref().map(|p| p.get("nullable")) {
                    None | Some(Value::Null) => Value::Bool(false),
                    Some(nullable) => nullable,
                };
                mapping.set("nullable", nullable);
            }
        }

        if mapping.is_truthy("translated")
            || parent_mapping
                .as_ref()
                .is_some_and(|parent| parent.is_truthy("translated"))
        {
            mapping.set("translated", true);
        }

        let mapping = self.validate_and_complete_field_mapping(
            mapping,
            inherited,
            true,
            PhpcrLabel::Property,
        )?;
        let field_name = mapping.field_name();

        // Add the field to the list of translatable fields.
        if mapping.is_truthy("translated") {
            push_unique(&mut self.translatable_fields, field_name.clone());
        }
        if parent_mapping.is_none() {
            self.field_mappings.push(field_name);
        }
        Ok(())
    }

    /// `newInstance()`: an object without a call of its constructor.
    pub fn new_instance(&self) -> Result<Object, Thrown> {
        instantiator::instantiate(&self.name)
    }

    /// `setIdentifierValue()`.
    pub fn set_identifier_value(&self, document: &Object, id: &str) -> Result<(), Thrown> {
        self.identifier
            .as_ref()
            .and_then(|identifier| self.refl_fields.get(identifier))
            .map_or(Ok(()), |property| {
                property.set_value(&**document, Value::from(id))
            })
    }

    /// `getIdentifierValue()`: empty when the field has no value.
    pub fn get_identifier_value(&self, document: &Object) -> Result<String, Thrown> {
        let Some(identifier) = &self.identifier else {
            return Err(PHPCRException::thrown(format!(
                "Class {} has no identifier field mapped. Please use $documentManager->getUnitOfWork()->getDocumentId($document) to get the id of arbitrary documents.",
                self.name
            )));
        };
        Ok(self
            .get_field_value(document, identifier)?
            .to_php_string()
            .map_or_default(|id| id.to_string_lossy().into_owned()))
    }

    /// `getIdentifierValues()`: empty without a mapped identifier.
    pub fn get_identifier_values(&self, document: &Object) -> Result<PhpArray, Thrown> {
        let mut values = PhpArray::new();
        if let Some(identifier) = &self.identifier {
            values.insert(
                identifier.as_str(),
                Value::from(self.get_identifier_value(document)?),
            );
        }
        Ok(values)
    }

    /// `setFieldValue()`: PHP's `Error` for a field that is not mapped.
    pub fn set_field_value(
        &self,
        document: &Object,
        field: &str,
        value: impl Into<Value>,
    ) -> Result<(), Thrown> {
        self.refl_fields
            .get(field)
            .ok_or_else(|| Thrown::new("Error", "Call to a member function setValue() on null", 0))?
            .set_value(&**document, value.into())
    }

    /// `getFieldValue()`: `null` for a field that is not mapped or not
    /// initialized.
    pub fn get_field_value(&self, document: &Object, field: &str) -> Result<Value, Thrown> {
        match self.refl_fields.get(field) {
            Some(property) if property.is_initialized(&**document) => {
                property.get_value(&**document)
            }
            _ => Ok(Value::Null),
        }
    }

    /// `getFieldMapping()`.
    pub fn get_field_mapping(&self, field_name: &str) -> Result<&Mapping, Thrown> {
        self.mappings
            .get(field_name)
            .filter(|_| self.has_field(field_name))
            .ok_or_else(|| MappingException::field_not_found(&self.name, field_name))
    }

    /// `invokeLifecycleCallbacks()`: calls the callbacks of the event on
    /// the document.
    pub fn invoke_lifecycle_callbacks(
        &self,
        lifecycle_event: &str,
        document: &Object,
        arguments: Option<&dyn EventArgs>,
    ) -> Result<(), Thrown> {
        for callback in self.get_lifecycle_callbacks(lifecycle_event) {
            match arguments {
                Some(arguments) => object::call_method(document, callback, arguments)?,
                None => object::invoke(document, callback, object::Call::default()).map(drop)?,
            }
        }
        Ok(())
    }

    /// `getUuidFieldName()`.
    pub fn get_uuid_field_name(&self) -> Option<&str> {
        self.uuid_field_name.as_deref()
    }

    /// `isUuid()`.
    pub fn is_uuid(&self, field_name: &str) -> bool {
        self.uuid_field_name.as_deref() == Some(field_name)
    }

    /// `fullyQualifiedClassName()`: a name without a namespace is one in
    /// the namespace of the document.
    #[expect(clippy::single_option_map, reason = "PHP takes and gives `null`")]
    pub fn fully_qualified_class_name(&self, class_name: Option<&str>) -> Option<String> {
        class_name.map(|class_name| {
            if self.namespace.is_empty() || class_name.contains('\\') {
                class_name.to_owned()
            } else {
                format!("{}\\{class_name}", self.namespace)
            }
        })
    }

    /// The properties that `__sleep()` names, with their values.
    fn sleep(&self) -> PhpArray {
        fn text(value: Option<&String>) -> Value {
            value.map_or(Value::Null, |value| Value::from(value.as_str()))
        }
        fn list(values: &[String]) -> Value {
            Value::Array(PhpArray::list(
                values.iter().map(|value| Value::from(value.as_str())),
            ))
        }
        // `$this->referenceMappings[$fieldName] = $fieldName`.
        fn map(values: &[String]) -> Value {
            Value::Array(
                values
                    .iter()
                    .map(|value| (value.as_str(), Value::from(value.as_str())))
                    .collect(),
            )
        }

        let mut out = PhpArray::new();
        out.insert("nodeType", Value::from(self.node_type.as_str()));
        out.insert("identifier", text(self.identifier.as_ref()));
        out.insert("name", Value::from(self.name.as_str()));
        out.insert("idGenerator", Value::Int(self.id_generator));
        out.insert(
            "mappings",
            Value::Array(
                self.mappings
                    .iter()
                    .map(|(name, mapping)| (name.as_str(), Value::from(mapping.clone())))
                    .collect(),
            ),
        );
        out.insert("fieldMappings", list(&self.field_mappings));
        out.insert("referenceMappings", map(&self.reference_mappings));
        out.insert("referrersMappings", map(&self.referrers_mappings));
        out.insert(
            "mixedReferrersMappings",
            map(&self.mixed_referrers_mappings),
        );
        out.insert("childrenMappings", map(&self.children_mappings));
        out.insert("childMappings", map(&self.child_mappings));

        let callbacks = Value::Array(
            self.lifecycle_callbacks
                .iter()
                .map(|(event, callbacks)| (event.as_str(), list(callbacks)))
                .collect(),
        );
        for (name, value) in [
            (
                "customRepositoryClassName",
                text(self.custom_repository_class_name.as_ref()),
            ),
            ("isMappedSuperclass", Value::Bool(self.is_mapped_superclass)),
            ("parentClasses", list(&self.parent_classes)),
            ("versionable", text(self.versionable.as_ref())),
            ("referenceable", Value::Bool(self.referenceable)),
            ("uniqueNodeType", Value::Bool(self.unique_node_type)),
            ("lifecycleCallbacks", callbacks),
            ("node", text(self.node.as_ref())),
            ("nodename", text(self.nodename.as_ref())),
            ("parentMapping", text(self.parent_mapping.as_ref())),
            ("uuidFieldName", text(self.uuid_field_name.as_ref())),
            ("mixins", list(&self.mixins)),
            ("inheritMixins", Value::Bool(self.inherit_mixins)),
            ("localeMapping", text(self.locale_mapping.as_ref())),
            ("depthMapping", text(self.depth_mapping.as_ref())),
            ("translator", text(self.translator.as_ref())),
            ("translatableFields", list(&self.translatable_fields)),
        ] {
            if value.is_truthy() {
                out.insert(name, value);
            }
        }
        out
    }

    /// The object that `unserialize()` gives for these properties.
    fn wake_up(properties: &PhpArray) -> Self {
        fn list(value: &Value) -> Vec<String> {
            value.as_array().map_or_else(Vec::new, |values| {
                values
                    .values()
                    .filter_map(Value::as_string)
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect()
            })
        }
        let source = Mapping::from(properties.clone());
        let pairs = |key: &str| {
            source.get(key).as_array().map_or_else(Vec::new, |array| {
                array
                    .iter()
                    .map(|(key, value)| (object::key_text(key), value.clone()))
                    .collect::<Vec<_>>()
            })
        };
        let bool_or = |key: &str, default: bool| {
            if source.has(key) {
                source.is_truthy(key)
            } else {
                default
            }
        };
        Self {
            node_type: source
                .text("nodeType")
                .unwrap_or_else(|| "nt:unstructured".to_owned()),
            identifier: source.text("identifier"),
            id_generator: source.int("idGenerator"),
            mappings: pairs("mappings")
                .into_iter()
                .filter_map(|(name, value)| Some((name, Mapping::from(value.as_array()?.clone()))))
                .collect(),
            field_mappings: list(&source.get("fieldMappings")),
            reference_mappings: list(&source.get("referenceMappings")),
            referrers_mappings: list(&source.get("referrersMappings")),
            mixed_referrers_mappings: list(&source.get("mixedReferrersMappings")),
            children_mappings: list(&source.get("childrenMappings")),
            child_mappings: list(&source.get("childMappings")),
            custom_repository_class_name: source.text("customRepositoryClassName"),
            is_mapped_superclass: bool_or("isMappedSuperclass", false),
            parent_classes: list(&source.get("parentClasses")),
            versionable: source.text("versionable").filter(|v| !v.is_empty()),
            referenceable: bool_or("referenceable", false),
            unique_node_type: bool_or("uniqueNodeType", false),
            lifecycle_callbacks: pairs("lifecycleCallbacks")
                .into_iter()
                .map(|(event, callbacks)| (event, list(&callbacks)))
                .collect(),
            node: source.text("node"),
            nodename: source.text("nodename"),
            parent_mapping: source.text("parentMapping"),
            uuid_field_name: source.text("uuidFieldName"),
            mixins: list(&source.get("mixins")),
            inherit_mixins: bool_or("inheritMixins", true),
            locale_mapping: source.text("localeMapping"),
            depth_mapping: source.text("depthMapping"),
            translator: source.text("translator"),
            translatable_fields: list(&source.get("translatableFields")),
            ..Self::new(&source.string("name"))
        }
    }
}

/// `class_exists($name) || interface_exists($name)`.
fn type_exists(name: &str) -> bool {
    php_reflection::class_exists(name) || php_reflection::interface_exists(name)
}

/// `if (empty($mapping['cascade'])) { $mapping['cascade'] = 0; }`.
fn default_cascade(mapping: &mut Mapping) {
    if !mapping.is_truthy("cascade") {
        mapping.set("cascade", 0);
    }
}

/// `Doctrine\ODM\PHPCR\Mapping\ClassMetadata`.
pub struct ClassMetadata {
    info: RwLock<Arc<ClassMetadataInfo>>,
}

impl fmt::Debug for ClassMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClassMetadata")
            .field("name", &self.info().name)
            .finish_non_exhaustive()
    }
}

impl ClassMetadata {
    /// `new ClassMetadata($className)`.
    pub fn new(class_name: &str) -> Self {
        Self::from(ClassMetadataInfo::new(class_name))
    }

    /// The properties as they are now.
    pub fn info(&self) -> Arc<ClassMetadataInfo> {
        Arc::clone(&self.info.read().ignore_poison())
    }

    /// Changes the properties. The changes that `change` did before an
    /// error stay, as in PHP.
    pub fn update<R>(&self, change: impl FnOnce(&mut ClassMetadataInfo) -> R) -> R {
        let mut info = self.info();
        let result = change(Arc::make_mut(&mut info));
        *self.info.write().ignore_poison() = info;
        result
    }

    /// `serialize($metadata)`.
    pub fn serialize(&self) -> String {
        let object = Value::new_object(Self::from(self.info().as_ref().clone()));
        serialize::serialize(&object).to_string_lossy().into_owned()
    }

    /// `unserialize($data)`; call
    /// [`wakeup_reflection`](ClassMetadataInfo::wakeup_reflection) next.
    /// `None` for data that is not a serialized `ClassMetadata`.
    pub fn unserialize(data: &str) -> Result<Option<Self>, Thrown> {
        let mut classes = Classes::default();
        classes.allow_with_try(
            CLASS,
            Arc::new(|properties: PhpArray| {
                Ok(Arc::new(Self::from(ClassMetadataInfo::wake_up(&properties))) as Object)
            }),
        );
        let constants = Registry::default();
        let value = Unserializer::new(&classes, &constants).unserialize(data.as_bytes())?;
        Ok(value
            .as_ref()
            .and_then(Value::as_object)
            .and_then(|object| object.downcast_ref::<Self>())
            .map(|class| Self::from(class.info().as_ref().clone())))
    }
}

impl From<ClassMetadataInfo> for ClassMetadata {
    fn from(info: ClassMetadataInfo) -> Self {
        Self {
            info: RwLock::new(Arc::new(info)),
        }
    }
}

impl PhpObject for ClassMetadata {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        self.info().sleep()
    }

    fn magic_serialize(&self) -> Option<PhpArray> {
        Some(self.info().sleep())
    }
}

impl PersistenceClassMetadata for ClassMetadata {
    fn get_name(&self) -> String {
        self.info().name.clone()
    }

    /// `getIdentifier()`: empty when no identifier is mapped, where PHP
    /// gives `[null]`.
    fn get_identifier(&self) -> Vec<String> {
        self.info().identifier.iter().cloned().collect()
    }

    fn get_reflection_class(&self) -> Result<ReflectionClass, Thrown> {
        self.info().get_reflection_class().cloned()
    }

    fn is_identifier(&self, field_name: &str) -> bool {
        self.info().is_identifier(field_name)
    }

    fn has_field(&self, field_name: &str) -> bool {
        self.info().has_field(field_name)
    }

    fn has_association(&self, field_name: &str) -> bool {
        self.info().has_association(field_name)
    }

    fn is_single_valued_association(&self, field_name: &str) -> bool {
        self.info().is_single_valued_association(field_name)
    }

    fn is_collection_valued_association(&self, field_name: &str) -> bool {
        self.info().is_collection_valued_association(field_name)
    }

    fn get_field_names(&self) -> Vec<String> {
        self.info().get_field_names()
    }

    fn get_identifier_field_names(&self) -> Vec<String> {
        self.get_identifier()
    }

    fn get_association_names(&self) -> Vec<String> {
        self.info().get_association_names()
    }

    fn get_type_of_field(&self, field_name: &str) -> Result<Option<String>, Thrown> {
        Ok(self.info().get_type_of_field(field_name))
    }

    fn get_association_target_class(&self, assoc_name: &str) -> Result<Option<String>, Thrown> {
        self.info()
            .get_association_target_class(assoc_name)
            .map(Some)
    }

    fn is_association_inverse_side(&self, _assoc_name: &str) -> bool {
        false
    }

    fn get_association_mapped_by_target_field(&self, _assoc_name: &str) -> Result<String, Thrown> {
        Err(BadMethodCallException::thrown(format!(
            "{CLASS}::getAssociationMappedByTargetField not yet implemented in \"{}\"",
            self.info().name
        )))
    }

    fn get_identifier_values(&self, object: &Object) -> Result<PhpArray, Thrown> {
        self.info().get_identifier_values(object)
    }
}
