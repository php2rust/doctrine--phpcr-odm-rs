//! Reads the mapping from XML files.
//!
//! The driver is persistence's [`FileDriver`] on [`XmlDriver`] (the two
//! abstract methods); [`XmlDriver::create`] is the constructor. The files
//! are read with `php2rs_compatibility_tools::dom`, and the tree as `SimpleXML` reads it: the
//! elements and attributes without a prefix.
//!
//! Upstream compares the text `'false'` with an XML object, which is never
//! identical. So `referenceable`, `uniqueNodeType` and `inherit` are true
//! for every value, and `versionable="false"` is an error. The port keeps
//! that.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/Driver/XmlDriver.php

use std::fs;
use std::sync::Arc;

use php2rs_compatibility_tools::dom;
use php2rs_compatibility_tools::dom::{Document, LoadOptions, NodeId, NodeType};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, ops};
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{FileDriver, FileDriverImpl, FileDriverLocator};
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::event;
use crate::mapping::class_metadata::{ClassMetadataInfo, cascade_mode};
use crate::mapping::driver::{convert_exception, odm_metadata};
use crate::mapping::mapping_array::Mapping;
use crate::mapping::mapping_exception::MappingException;

const CLASS: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\Driver\\XmlDriver";

/// An element of a mapping file: `SimpleXMLElement`.
#[derive(Debug, Clone)]
pub struct XmlElement {
    document: Arc<Document>,
    node: NodeId,
}

impl XmlElement {
    fn get_name(&self) -> &str {
        self.document.local_name(self.node).unwrap_or_default()
    }

    /// The attributes without a prefix, in the order of the document.
    fn attributes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.document
            .attributes(self.node)
            .iter()
            .filter(|attribute| attribute.prefix.is_none())
            .map(|attribute| (attribute.local_name.as_str(), attribute.value.as_str()))
    }

    /// `$element[$name] ?? null`.
    fn attr(&self, name: &str) -> Option<&str> {
        self.attributes()
            .find_map(|(known, value)| (known == name).then_some(value))
    }

    /// `(string) $element[$name]`.
    fn string(&self, name: &str) -> &str {
        self.attr(name).unwrap_or_default()
    }

    fn children(&self) -> impl Iterator<Item = Self> {
        self.document
            .children(self.node)
            .iter()
            .filter(|&&child| {
                self.document.node_type(child) == NodeType::Element
                    && self.document.prefix(child).is_none()
            })
            .map(|&node| Self {
                document: Arc::clone(&self.document),
                node,
            })
    }

    /// `foreach ($element->$name as $child)`.
    fn children_named(&self, name: &str) -> impl Iterator<Item = Self> {
        self.children()
            .filter(move |child| child.get_name() == name)
    }

    /// `$element->$name`: the first of them.
    fn child(&self, name: &str) -> Option<Self> {
        self.children_named(name).next()
    }

    /// `['fieldName' => (string) $element->attributes()->name]`.
    fn field_name(&self) -> Mapping {
        Mapping::new().with("fieldName", self.string("name"))
    }

    /// The bits of the `<cascade>` child: `cascade-persist` and `persist`
    /// are the same.
    fn cascade(&self) -> Result<i64, Thrown> {
        let Some(cascade) = self.child("cascade") else {
            return Ok(0);
        };
        let modes: Vec<String> = cascade
            .children()
            .map(|action| action.get_name().replace("cascade-", ""))
            .collect();
        cascade_mode(modes.iter().map(String::as_str))
    }
}

/// `Doctrine\ODM\PHPCR\Mapping\Driver\XmlDriver`.
#[derive(Debug, Clone, Copy, Default)]
pub struct XmlDriver;

impl XmlDriver {
    /// `XmlDriver::DEFAULT_FILE_EXTENSION`.
    pub const DEFAULT_FILE_EXTENSION: &str = ".dcm.xml";

    /// `new XmlDriver($locator)`.
    pub fn create(locator: impl Into<FileDriverLocator>) -> FileDriver<Self> {
        Self::with_extension(locator, Self::DEFAULT_FILE_EXTENSION)
    }

    /// `new XmlDriver($locator, $fileExtension)`.
    pub fn with_extension(
        locator: impl Into<FileDriverLocator>,
        file_extension: &str,
    ) -> FileDriver<Self> {
        FileDriver::new(Self, locator, Some(file_extension))
    }
}

impl FileDriverImpl for XmlDriver {
    type Element = XmlElement;

    fn load_mapping_file(&self, file: &str) -> Result<Vec<(String, XmlElement)>, Thrown> {
        let source = fs::read(file).map_err(|error| {
            Thrown::new(
                "ErrorException",
                format!("file_get_contents({file}): Failed to open stream: {error}"),
                0,
            )
        })?;
        // simplexml_load_string() gives false for what does not load, and
        // the loops then find nothing.
        let Some(document) = dom::load_xml(&source, LoadOptions::default())
            .ok()
            .and_then(|loaded| loaded.document)
            .map(Arc::new)
        else {
            return Ok(Vec::new());
        };
        let Some(node) = document.document_element() else {
            return Ok(Vec::new());
        };
        let root = XmlElement { document, node };

        let mut result: Vec<(String, XmlElement)> = Vec::new();
        for element in ["document", "mapped-superclass"]
            .into_iter()
            .flat_map(|name| root.children_named(name))
        {
            let class_name = element.string("name").to_owned();
            match result.iter_mut().find(|(known, _)| *known == class_name) {
                Some(entry) => entry.1 = element,
                None => result.push((class_name, element)),
            }
        }
        Ok(result)
    }

    fn load_metadata_for_class(
        &self,
        driver: &FileDriver<Self>,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> Result<(), Thrown> {
        let metadata = odm_metadata(CLASS, metadata)?;
        let root = driver.get_element(class_name).map_err(convert_exception)?;
        metadata.update(|metadata| {
            load_document(&root, class_name, metadata)?;
            load_fields(&root, class_name, metadata)?;
            load_hierarchy(&root, metadata)?;
            load_references(&root, class_name, metadata)?;
            load_rest(&root, class_name, metadata)?;
            metadata.validate_class_mapping()
        })
    }
}

fn load_document(
    root: &XmlElement,
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    if let Some(repository_class) = root.attr("repository-class") {
        metadata.set_custom_repository_class_name(Some(repository_class))?;
    }
    if let Some(translator) = root.attr("translator") {
        metadata.set_translator(Some(translator));
    }
    if let Some(versionable) = root.attr("versionable") {
        metadata.set_versioned(Some(&versionable.to_ascii_lowercase()))?;
    }
    if root.attr("referenceable").is_some() {
        metadata.set_referenceable(true)?;
    }
    if root.attr("uniqueNodeType").is_some() {
        metadata.set_unique_node_type(true);
    }
    match root.attr("is-leaf") {
        None => {}
        Some(value @ ("true" | "false")) => metadata.set_is_leaf(value == "true"),
        Some(value) => {
            return Err(MappingException::thrown(format!(
                "Value of is-leaf must be \"true\" or \"false\", got \"{value}\" for class \"{class_name}\""
            )));
        }
    }
    if let Some(element) = root.child("mixins") {
        let mixins = element
            .children_named("mixin")
            .map(|mixin| {
                mixin.attr("type").map(str::to_owned).ok_or_else(|| {
                    MappingException::thrown("<mixin> missing mandatory type attribute")
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        metadata.set_mixins(mixins);
        if element.attr("inherit").is_some() {
            metadata.set_inherit_mixins(true);
        }
    }
    if let Some(node_type) = root.attr("node-type") {
        metadata.set_node_type(node_type);
    }
    if root.get_name() == "mapped-superclass" {
        metadata.is_mapped_superclass = true;
    }
    Ok(())
}

fn missing_name(class_name: &str) -> Thrown {
    MappingException::thrown(format!("Missing name attribute for field of {class_name}"))
}

fn load_fields(
    root: &XmlElement,
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    for field in root.children_named("field") {
        let mut mapping = Mapping::new();
        for (key, value) in field.attributes() {
            if matches!(
                key,
                "id" | "multivalue" | "assoc" | "translated" | "nullable"
            ) {
                mapping.set(key, value == "true");
            } else {
                mapping.set(key, value);
            }
        }
        if !mapping.has("name") {
            return Err(missing_name(class_name));
        }
        mapping.set("fieldName", mapping.get("name"));
        mapping.unset("name");
        metadata.map_field(mapping, None)?;
    }

    if let Some(id) = root.child("id") {
        let mut mapping = id.field_name().with("id", true);
        if let Some(strategy) = id
            .child("generator")
            .as_ref()
            .and_then(|generator| generator.attr("strategy"))
        {
            mapping.set("strategy", strategy);
        }
        metadata.map_id(mapping, None)?;
    }
    if let Some(node) = root.child("node") {
        metadata.map_node(node.field_name(), None)?;
    }
    if let Some(nodename) = root.child("nodename") {
        metadata.map_nodename(nodename.field_name(), None)?;
    }
    Ok(())
}

fn load_hierarchy(root: &XmlElement, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    if let Some(parent) = root.child("parent-document") {
        let mapping = parent.field_name().with("cascade", parent.cascade()?);
        metadata.map_parent_document(mapping, None)?;
    }
    for child in root.children_named("child") {
        let mut mapping = child.field_name().with("cascade", child.cascade()?);
        if let Some(node_name) = child.attr("node-name") {
            mapping.set("nodeName", node_name);
        }
        metadata.map_child(mapping, None)?;
    }
    for children in root.children_named("children") {
        let filter = children.attr("filter").map_or(Value::Null, |filter| {
            Value::Array(PhpArray::list([Value::from(filter)]))
        });
        let fetch_depth = children
            .attr("fetch-depth")
            .map_or(-1, |depth| ops::to_int(&Value::from(depth)));
        let ignore_untranslated = !matches!(children.string("ignore-untranslated"), "" | "0");
        let mapping = children
            .field_name()
            .with("cascade", children.cascade()?)
            .with("filter", filter)
            .with("fetchDepth", fetch_depth)
            .with("ignoreUntranslated", ignore_untranslated);
        metadata.map_children(mapping, None)?;
    }
    Ok(())
}

/// The mapping of a reference: all attributes, and those that upstream
/// writes into the element.
fn reference_mapping(reference: &XmlElement) -> Result<Mapping, Thrown> {
    let mut mapping = Mapping::new();
    for (key, value) in reference.attributes() {
        mapping.set(key, value);
    }
    mapping.set("cascade", reference.cascade()?.to_string());
    let name = reference.string("name");
    mapping.set("fieldName", if name == "0" { "" } else { name });

    let strategy = mapping
        .text("strategy")
        .map_or(Value::Null, |strategy| strategy.to_ascii_lowercase().into());
    mapping.set("strategy", strategy);
    mapping.set("targetDocument", mapping.get("target-document"));
    mapping.unset("target-document");
    Ok(mapping)
}

fn load_references(
    root: &XmlElement,
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    for reference in root.children_named("reference-many") {
        metadata.map_many_to_many(reference_mapping(&reference)?, None)?;
    }
    for reference in root.children_named("reference-one") {
        metadata.map_many_to_one(reference_mapping(&reference)?, None)?;
    }
    if let Some(locale) = root.child("locale") {
        metadata.map_locale(locale.field_name(), None)?;
    }
    if let Some(depth) = root.child("depth") {
        metadata.map_depth(depth.field_name(), None)?;
    }
    for mixed_referrers in root.children_named("mixed-referrers") {
        let reference_type = mixed_referrers
            .attr("reference-type")
            .map_or(Value::Null, |kind| kind.to_ascii_lowercase().into());
        let mapping = mixed_referrers
            .field_name()
            .with("referenceType", reference_type);
        metadata.map_mixed_referrers(mapping, None)?;
    }
    for referrers in root.children_named("referrers") {
        let required = |name: &str| {
            referrers.attr(name).ok_or_else(|| {
                MappingException::thrown(format!(
                    "{class_name} is missing the {name} attribute for the referrer field {}",
                    referrers.string("name")
                ))
            })
        };
        let referenced_by = required("referenced-by")?;
        let referring_document = required("referring-document")?;
        // The type of the reference comes from the field of the referring
        // document.
        let mapping = referrers
            .field_name()
            .with("cascade", referrers.cascade()?)
            .with("referencedBy", referenced_by)
            .with("referringDocument", referring_document);
        metadata.map_referrers(mapping, None)?;
    }
    Ok(())
}

fn load_rest(
    root: &XmlElement,
    class_name: &str,
    metadata: &mut ClassMetadataInfo,
) -> Result<(), Thrown> {
    if let Some(version_name) = root.child("version-name") {
        metadata.map_version_name(version_name.field_name(), None)?;
    }
    if let Some(version_created) = root.child("version-created") {
        metadata.map_version_created(version_created.field_name(), None)?;
    }
    if let Some(callbacks) = root.child("lifecycle-callbacks") {
        for callback in callbacks.children_named("lifecycle-callback") {
            metadata.add_lifecycle_callback(
                callback.string("method"),
                event::constant(callback.string("type"))?,
            )?;
        }
    }
    if let Some(uuid) = root.child("uuid") {
        let mut mapping = Mapping::new();
        for (key, value) in uuid.attributes() {
            mapping.set(key, value);
        }
        if !mapping.has("name") {
            return Err(missing_name(class_name));
        }
        mapping.set("uuid", true);
        mapping.set("fieldName", mapping.get("name"));
        metadata.map_field(mapping, None)?;
    }
    let child_classes: Vec<String> = root
        .children_named("child-class")
        .map(|class| class.string("name").to_owned())
        .collect();
    if !child_classes.is_empty() {
        metadata.set_child_classes(child_classes);
    }
    Ok(())
}
