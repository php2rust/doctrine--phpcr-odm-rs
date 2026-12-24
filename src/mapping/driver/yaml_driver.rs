//! Reads the mapping from YAML files.
//!
//! The driver is persistence's [`FileDriver`] on [`YamlDriver`] (the two
//! abstract methods); [`YamlDriver::create`] is the constructor.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/Driver/YamlDriver.php

use std::fs;
use std::path::Path;

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{FileDriver, FileDriverImpl, FileDriverLocator};
use php2rs_phpcr_phpcr::ExceptionClass;
use symfony_yaml::{Flags, ParseException};

use crate::event;
use crate::exception::InvalidArgumentException;
use crate::mapping::class_metadata::{ClassMetadataInfo, cascade_mode};
use crate::mapping::driver::{convert_exception, odm_metadata};
use crate::mapping::mapping_array::Mapping;
use crate::mapping::mapping_exception::MappingException;
use crate::object::key_text;

const CLASS: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\Driver\\YamlDriver";

/// `Doctrine\ODM\PHPCR\Mapping\Driver\YamlDriver`.
#[derive(Debug, Clone, Copy, Default)]
pub struct YamlDriver;

impl YamlDriver {
    /// `YamlDriver::DEFAULT_FILE_EXTENSION`.
    pub const DEFAULT_FILE_EXTENSION: &str = ".dcm.yml";

    /// `new YamlDriver($locator)`.
    pub fn create(locator: impl Into<FileDriverLocator>) -> FileDriver<Self> {
        Self::with_extension(locator, Self::DEFAULT_FILE_EXTENSION)
    }

    /// `new YamlDriver($locator, $fileExtension)`.
    pub fn with_extension(
        locator: impl Into<FileDriverLocator>,
        file_extension: &str,
    ) -> FileDriver<Self> {
        FileDriver::new(Self, locator, Some(file_extension))
    }
}

impl FileDriverImpl for YamlDriver {
    /// The configuration of one class.
    type Element = Mapping;

    fn load_mapping_file(&self, file: &str) -> Result<Vec<(String, Mapping)>, Thrown> {
        if !Path::new(file).is_file() {
            return Err(InvalidArgumentException::thrown(format!(
                "File \"{file}\" not found"
            )));
        }
        let source = fs::read(file).map_err(|error| {
            Thrown::new(
                "ErrorException",
                format!("file_get_contents({file}): Failed to open stream: {error}"),
                0,
            )
        })?;
        match symfony_yaml::parse(&source, Flags::default()).map_err(ParseException::into_thrown)? {
            Value::Array(classes) => Ok(classes
                .iter()
                .map(|(class, element)| (key_text(class), as_mapping(element)))
                .collect()),
            other => Err(Thrown::new(
                "TypeError",
                format!(
                    "{CLASS}::loadMappingFile(): Return value must be of type array, {} returned",
                    other.debug_type()
                ),
                0,
            )),
        }
    }

    fn load_metadata_for_class(
        &self,
        driver: &FileDriver<Self>,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> Result<(), Thrown> {
        let metadata = odm_metadata(CLASS, metadata)?;
        let element = driver.get_element(class_name).map_err(convert_exception)?;
        if element.as_array().is_empty() {
            return Ok(());
        }
        metadata.update(|metadata| {
            load_document(&element, metadata)?;
            load_fields(&element, metadata)?;
            load_hierarchy(&element, metadata)?;
            load_references(&element, class_name, metadata)?;
            load_rest(&element, metadata)?;
            metadata.validate_class_mapping()
        })
    }
}

fn as_mapping(value: &Value) -> Mapping {
    Mapping::from(value.as_array().cloned().unwrap_or_default())
}

/// `foreach ($element[$key] as $name => $value)`, when it is set.
fn entries(element: &Mapping, key: &str) -> Vec<(String, Value)> {
    element.get(key).as_array().map_or_default(|entries| {
        entries
            .iter()
            .map(|(name, value)| (key_text(name), value.clone()))
            .collect()
    })
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().map_or_default(|values| {
        values
            .values()
            .filter_map(Value::to_php_string)
            .map(|text| text.to_string_lossy().into_owned())
            .collect()
    })
}

/// `isset($mapping['cascade']) ? $this->getCascadeMode(…) : 0`.
fn cascade(mapping: &Mapping) -> Result<i64, Thrown> {
    match mapping.get("cascade") {
        Value::Null => Ok(0),
        cascade @ Value::Array(_) => cascade_mode(texts(&cascade).iter().map(String::as_str)),
        other => Err(Thrown::new(
            "TypeError",
            format!(
                "{CLASS}::getCascadeMode(): Argument #1 ($cascadeElement) must be of type array, {} given",
                other.debug_type()
            ),
            0,
        )),
    }
}

fn load_document(element: &Mapping, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    if let Some(repository_class) = element.text("repositoryClass") {
        metadata.set_custom_repository_class_name(Some(&repository_class))?;
    }
    if let Some(translator) = element.text("translator") {
        metadata.set_translator(Some(&translator));
    }
    if element.is_truthy("versionable") {
        metadata.set_versioned(Some(&element.string("versionable")))?;
    }
    if element.is_truthy("referenceable") {
        metadata.set_referenceable(true)?;
    }
    if element.is_truthy("uniqueNodeType") {
        metadata.set_unique_node_type(true);
    }
    if !element.get("mixins").is_null() {
        metadata.set_mixins(texts(&element.get("mixins")));
    }
    if !element.get("inheritMixins").is_null() {
        metadata.set_inherit_mixins(element.is_truthy("inheritMixins"));
    }
    if let Some(node_type) = element.text("nodeType") {
        metadata.set_node_type(&node_type);
    }
    if element.text("type").as_deref() == Some("mappedSuperclass") {
        metadata.is_mapped_superclass = true;
    }
    Ok(())
}

/// The mapping of an entry: a text is the value of `short`.
fn entry(name: &str, value: &Value, short: &str) -> Mapping {
    let mut mapping = match value {
        Value::String(_) => Mapping::new().with(short, value.clone()),
        other => as_mapping(other),
    };
    if !mapping.has("fieldName") {
        mapping.set("fieldName", name);
    }
    mapping
}

fn load_fields(element: &Mapping, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let field = |field_name: Value| Mapping::new().with("fieldName", field_name);

    for (name, value) in entries(element, "fields") {
        metadata.map_field(entry(&name, &value, "type"), None)?;
    }
    if !element.get("uuid").is_null() {
        metadata.map_field(field(element.get("uuid")).with("uuid", true), None)?;
    }
    match element.get("id") {
        Value::Null => {}
        Value::Array(id) => {
            let id = Mapping::from(id);
            if id.get("fieldName").is_null() {
                return Err(MappingException::thrown(
                    "Missing fieldName property for id field",
                ));
            }
            let mut mapping = field(id.get("fieldName")).with("id", true);
            let strategy = as_mapping(&id.get("generator")).get("strategy");
            if !strategy.is_null() {
                mapping.set("strategy", strategy);
            }
            metadata.map_id(mapping, None)?;
        }
        id => metadata.map_id(field(id).with("id", true), None)?,
    }
    if !element.get("node").is_null() {
        metadata.map_node(field(element.get("node")), None)?;
    }
    if !element.get("nodename").is_null() {
        metadata.map_nodename(field(element.get("nodename")), None)?;
    }
    Ok(())
}

fn load_hierarchy(element: &Mapping, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    if !element.get("parentdocument").is_null() {
        let mapping = Mapping::new()
            .with("fieldName", element.get("parentdocument"))
            .with("cascade", cascade(element)?);
        metadata.map_parent_document(mapping, None)?;
    }
    for (name, value) in entries(element, "child") {
        let mut mapping = entry(&name, &value, "nodeName");
        mapping.set("cascade", cascade(&mapping)?);
        metadata.map_child(mapping, None)?;
    }
    for (name, value) in entries(element, "children") {
        let mut mapping = entry(&name, &value, "filter");
        match mapping.get("filter") {
            Value::Null => mapping.set("filter", Value::Null),
            filter @ Value::String(_) => {
                mapping.set("filter", Value::Array(PhpArray::list([filter])));
            }
            _ => {}
        }
        if !mapping.has("fetchDepth") {
            mapping.set("fetchDepth", -1);
        }
        if !mapping.has("ignoreUntranslated") {
            mapping.set("ignoreUntranslated", false);
        }
        mapping.set("cascade", cascade(&mapping)?);
        metadata.map_children(mapping, None)?;
    }
    Ok(())
}

/// `addMappingFromReference()`: the mapping of a reference.
fn reference_mapping(name: &str, reference: &Value) -> Result<Mapping, Thrown> {
    let reference = as_mapping(reference);
    let mut mapping = Mapping::new().with("fieldName", name);
    mapping.merge(reference.as_array());
    mapping.set("cascade", cascade(&reference)?);
    mapping.set("name", reference.get("name"));
    if !mapping.has("targetDocument") {
        mapping.set("targetDocument", Value::Null);
    }
    Ok(mapping)
}

fn load_references(
    element: &Mapping,
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    for (name, reference) in entries(element, "referenceOne") {
        metadata.map_many_to_one(reference_mapping(&name, &reference)?, None)?;
    }
    for (name, reference) in entries(element, "referenceMany") {
        metadata.map_many_to_many(reference_mapping(&name, &reference)?, None)?;
    }
    if !element.get("locale").is_null() {
        let mapping = Mapping::new().with("fieldName", element.get("locale"));
        metadata.map_locale(mapping, None)?;
    }
    if !element.get("depth").is_null() {
        let mapping = Mapping::new().with("fieldName", element.get("depth"));
        metadata.map_depth(mapping, None)?;
    }
    for (name, attributes) in entries(element, "mixedReferrers") {
        let mapping = Mapping::new().with("fieldName", name).with(
            "referenceType",
            as_mapping(&attributes).get("referenceType"),
        );
        metadata.map_mixed_referrers(mapping, None)?;
    }
    for (name, attributes) in entries(element, "referrers") {
        let attributes = as_mapping(&attributes);
        let required = |key: &str| match attributes.get(key) {
            Value::Null => Err(MappingException::thrown(format!(
                "{class_name} is missing the {key} attribute for the referrer field {name}"
            ))),
            value => Ok(value),
        };
        let mapping = Mapping::new()
            .with("fieldName", name.as_str())
            .with("referencedBy", required("referencedBy")?)
            .with("referringDocument", required("referringDocument")?)
            .with("cascade", cascade(&attributes)?);
        metadata.map_referrers(mapping, None)?;
    }
    Ok(())
}

fn load_rest(element: &Mapping, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    if !element.get("versionName").is_null() {
        let mapping = Mapping::new().with("fieldName", element.get("versionName"));
        metadata.map_version_name(mapping, None)?;
    }
    if !element.get("versionCreated").is_null() {
        let mapping = Mapping::new().with("fieldName", element.get("versionCreated"));
        metadata.map_version_created(mapping, None)?;
    }
    for (r#type, methods) in entries(element, "lifecycleCallbacks") {
        for method in texts(&methods) {
            metadata.add_lifecycle_callback(&method, event::constant(&r#type)?)?;
        }
    }
    if !element.get("child_classes").is_null() {
        metadata.set_child_classes(texts(&element.get("child_classes")));
    }
    if !element.get("is_leaf").is_null() {
        metadata.set_is_leaf(element.is_truthy("is_leaf"));
    }
    Ok(())
}
