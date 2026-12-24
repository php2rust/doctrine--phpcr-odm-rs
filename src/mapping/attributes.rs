//! The mapping attributes, and the registry that stands in for PHP's
//! attribute syntax.
//!
//! PHP reads `#[PHPCR\Field(type: 'string')]` from the source. Here
//! [`register_attributes`] declares the attributes of a class once, next to
//! its `php_reflection::register_class` declaration:
//!
//! ```
//! use php2rs_doctrine_phpcr_odm::mapping::attributes::{
//!     ClassAttributes, Document, Field, Id, register_attributes,
//! };
//!
//! register_attributes(
//!     ClassAttributes::new("App\\Document\\Article")
//!         .class(Document::default())
//!         .property("id", [Id::default().into()])
//!         .property("title", [Field::of_type("string").into()]),
//! );
//! ```
//!
//! Each attribute is a struct with the public properties of its PHP class;
//! `Default` gives the defaults of the constructor.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Mapping/MappingAttribute.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Child.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Children.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Depth.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Document.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Field.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Id.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Locale.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/MappedSuperclass.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/MixedReferrers.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Node.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Nodename.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/ParentDocument.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PostLoad.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PostPersist.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PostRemove.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PostUpdate.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PrePersist.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PreRemove.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/PreUpdate.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Reference.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/ReferenceMany.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/ReferenceOne.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Referrers.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/Uuid.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/VersionCreated.php lib/Doctrine/ODM/PHPCR/Mapping/Attributes/VersionName.php

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_phpcr_phpcr::poison::IgnorePoison;

/// `Doctrine\ODM\PHPCR\Mapping\MappingAttribute`.
pub const MAPPING_ATTRIBUTE: &str = "Doctrine\\ODM\\PHPCR\\Mapping\\MappingAttribute";

/// A class of mapping attributes.
pub trait AttributeClass: Sized {
    /// The name of the PHP class.
    const CLASS: &'static str;

    /// The attribute as this class; `None` for one of another class.
    fn from_attribute(attribute: &MappingAttribute) -> Option<&Self>;
}

macro_rules! attributes {
    ($( $(#[$doc:meta])* $variant:ident => $class:literal; )*) => {
        /// An instance of a mapping attribute.
        #[derive(Debug, Clone, PartialEq)]
        pub enum MappingAttribute {
            $( $(#[$doc])* $variant($variant), )*
            /// An attribute class of the application that implements
            /// `MappingAttribute`.
            Custom(CustomAttribute),
        }

        impl MappingAttribute {
            /// The name of the attribute's class.
            pub fn class_name(&self) -> &str {
                match self {
                    $( Self::$variant(_) => $class, )*
                    Self::Custom(custom) => &custom.class,
                }
            }

            /// `(array) $attribute`.
            pub fn properties(&self) -> PhpArray {
                match self {
                    $( Self::$variant(attribute) => attribute.properties(), )*
                    Self::Custom(custom) => custom.properties.clone(),
                }
            }
        }

        $(
            impl AttributeClass for $variant {
                const CLASS: &'static str = $class;

                fn from_attribute(attribute: &MappingAttribute) -> Option<&Self> {
                    match attribute {
                        MappingAttribute::$variant(value) => Some(value),
                        _ => None,
                    }
                }
            }

            impl From<$variant> for MappingAttribute {
                fn from(value: $variant) -> Self {
                    Self::$variant(value)
                }
            }
        )*
    };
}

attributes! {
    /// A document class.
    Document => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Document";
    /// A class that only gives its mapping to its child classes.
    MappedSuperclass => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\MappedSuperclass";
    /// A property of the node.
    Field => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Field";
    /// The path of the document.
    Id => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Id";
    /// The `jcr:uuid` of the node.
    Uuid => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Uuid";
    /// The PHPCR node of the document.
    Node => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Node";
    /// The name of the node.
    Nodename => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Nodename";
    /// The parent document.
    ParentDocument => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\ParentDocument";
    /// One child document.
    Child => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Child";
    /// The child documents.
    Children => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Children";
    /// A reference to one document.
    ReferenceOne => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\ReferenceOne";
    /// References to many documents.
    ReferenceMany => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\ReferenceMany";
    /// The documents of one class that refer to this one.
    Referrers => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Referrers";
    /// All documents that refer to this one.
    MixedReferrers => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\MixedReferrers";
    /// The locale of the document.
    Locale => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Locale";
    /// The depth of the node.
    Depth => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\Depth";
    /// The name of the version.
    VersionName => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\VersionName";
    /// The creation date of the version.
    VersionCreated => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\VersionCreated";
    /// A callback for the `prePersist` event.
    PrePersist => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PrePersist";
    /// A callback for the `postPersist` event.
    PostPersist => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PostPersist";
    /// A callback for the `preUpdate` event.
    PreUpdate => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PreUpdate";
    /// A callback for the `postUpdate` event.
    PostUpdate => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PostUpdate";
    /// A callback for the `preRemove` event.
    PreRemove => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PreRemove";
    /// A callback for the `postRemove` event.
    PostRemove => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PostRemove";
    /// A callback for the `postLoad` event.
    PostLoad => "Doctrine\\ODM\\PHPCR\\Mapping\\Attributes\\PostLoad";
}

macro_rules! empty_attributes {
    ($($name:ident),* $(,)?) => {
        $(
            #[doc = concat!("`#[", stringify!($name), "]`.")]
            #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
            pub struct $name;

            impl $name {
                fn properties(self) -> PhpArray {
                    PhpArray::new()
                }
            }
        )*
    };
}

empty_attributes!(
    Node,
    Nodename,
    Locale,
    Depth,
    VersionName,
    VersionCreated,
    PrePersist,
    PostPersist,
    PreUpdate,
    PostUpdate,
    PreRemove,
    PostRemove,
    PostLoad,
);

/// An application's attribute class that implements `MappingAttribute`:
/// the driver does not use it, but it is in the reader's result.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CustomAttribute {
    /// The name of the class.
    pub class: String,
    /// The public properties of the instance.
    pub properties: PhpArray,
}

impl From<CustomAttribute> for MappingAttribute {
    fn from(value: CustomAttribute) -> Self {
        Self::Custom(value)
    }
}

fn text(value: Option<&String>) -> Value {
    value.map_or(Value::Null, |value| Value::from(value.as_str()))
}

fn list(values: Option<&Vec<String>>) -> Value {
    values.map_or(Value::Null, |values| {
        Value::Array(PhpArray::list(
            values.iter().map(|value| Value::from(value.as_str())),
        ))
    })
}

fn array<const N: usize>(properties: [(&str, Value); N]) -> PhpArray {
    properties.into_iter().collect()
}

/// `#[Document]`: `None` for what the attribute does not give.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    /// The primary type of the node.
    pub node_type: Option<String>,
    /// The class of the repository.
    pub repository_class: Option<String>,
    /// The key of the translation strategy.
    pub translator: Option<String>,
    /// Additional mixin types.
    pub mixins: Option<Vec<String>>,
    /// Whether the mixins of the parent class apply.
    pub inherit_mixins: Option<bool>,
    /// `simple` or `full`.
    pub versionable: Option<String>,
    /// Whether the document can be the target of references.
    pub referenceable: Option<bool>,
    /// Whether no other document has this node type.
    pub unique_node_type: Option<bool>,
    /// The classes that children can have.
    pub child_classes: Option<Vec<String>>,
    /// Whether the document cannot have children.
    pub is_leaf: Option<bool>,
}

impl Document {
    fn properties(&self) -> PhpArray {
        let flag = |value: Option<bool>| value.map_or(Value::Null, Value::Bool);
        array([
            ("mixins", list(self.mixins.as_ref())),
            ("childClasses", list(self.child_classes.as_ref())),
            ("nodeType", text(self.node_type.as_ref())),
            ("repositoryClass", text(self.repository_class.as_ref())),
            ("translator", text(self.translator.as_ref())),
            ("inheritMixins", flag(self.inherit_mixins)),
            ("versionable", text(self.versionable.as_ref())),
            ("referenceable", flag(self.referenceable)),
            ("uniqueNodeType", flag(self.unique_node_type)),
            ("isLeaf", flag(self.is_leaf)),
        ])
    }
}

/// `#[MappedSuperclass]`: the arguments of [`Document`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MappedSuperclass(pub Document);

impl MappedSuperclass {
    fn properties(&self) -> PhpArray {
        self.0.properties()
    }
}

/// `#[Field]`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the properties of the PHP class"
)]
pub struct Field {
    /// The name of the property of the node; the name of the field when
    /// `None`.
    pub property: Option<String>,
    /// The type of the property.
    pub r#type: String,
    /// Whether the property has a list of values.
    pub multivalue: bool,
    /// The property for the keys of an associative array.
    pub assoc: Option<String>,
    /// Whether the field can be `null`.
    pub nullable: bool,
    /// Whether the field has translations.
    pub translated: bool,
}

impl Default for Field {
    fn default() -> Self {
        Self::of_type("undefined")
    }
}

impl Field {
    /// `#[Field(type: $type)]`.
    pub fn of_type(r#type: &str) -> Self {
        Self {
            property: None,
            r#type: r#type.to_owned(),
            multivalue: false,
            assoc: None,
            nullable: false,
            translated: false,
        }
    }

    fn properties(&self) -> PhpArray {
        array([
            ("property", text(self.property.as_ref())),
            ("type", Value::from(self.r#type.as_str())),
            ("multivalue", Value::Bool(self.multivalue)),
            ("assoc", text(self.assoc.as_ref())),
            ("nullable", Value::Bool(self.nullable)),
            ("translated", Value::Bool(self.translated)),
        ])
    }
}

/// `#[Uuid]`: a [`Field`] with the property `jcr:uuid`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uuid(pub Field);

impl Default for Uuid {
    fn default() -> Self {
        Self(Field {
            property: Some("jcr:uuid".to_owned()),
            ..Field::of_type("string")
        })
    }
}

impl Uuid {
    fn properties(&self) -> PhpArray {
        self.0.properties()
    }
}

/// `#[Id]`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(clippy::struct_field_names, reason = "the name in PHP")]
pub struct Id {
    /// Whether the field is the identifier.
    pub id: bool,
    /// The type of the field.
    pub r#type: String,
    /// The name of the strategy: `assigned`, `repository`, `parent` or
    /// `auto`.
    pub strategy: Option<String>,
}

impl Default for Id {
    fn default() -> Self {
        Self {
            id: true,
            r#type: "string".to_owned(),
            strategy: None,
        }
    }
}

impl Id {
    /// `#[Id(strategy: $strategy)]`.
    pub fn strategy(strategy: &str) -> Self {
        Self {
            strategy: Some(strategy.to_owned()),
            ..Self::default()
        }
    }

    fn properties(&self) -> PhpArray {
        array([
            ("id", Value::Bool(self.id)),
            ("type", Value::from(self.r#type.as_str())),
            ("strategy", text(self.strategy.as_ref())),
        ])
    }
}

/// `#[ParentDocument]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParentDocument {
    /// The cascade modes.
    pub cascade: Option<Vec<String>>,
}

impl ParentDocument {
    fn properties(&self) -> PhpArray {
        array([("cascade", list(self.cascade.as_ref()))])
    }
}

/// `#[Child]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Child {
    /// The name of the child node; the name of the field when `None`.
    pub node_name: Option<String>,
    /// The cascade modes.
    pub cascade: Option<Vec<String>>,
}

impl Child {
    fn properties(&self) -> PhpArray {
        array([
            ("cascade", list(self.cascade.as_ref())),
            ("nodeName", text(self.node_name.as_ref())),
        ])
    }
}

/// `#[Children]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Children {
    /// The names of the child nodes, with `*`.
    pub filter: Option<Vec<String>>,
    /// The depth to which the children are loaded before their use.
    pub fetch_depth: i64,
    /// Whether children without a translation are left out.
    pub ignore_untranslated: bool,
    /// The cascade modes.
    pub cascade: Option<Vec<String>>,
}

impl Default for Children {
    fn default() -> Self {
        Self {
            filter: None,
            fetch_depth: -1,
            ignore_untranslated: true,
            cascade: None,
        }
    }
}

impl Children {
    fn properties(&self) -> PhpArray {
        array([
            ("filter", list(self.filter.as_ref())),
            ("cascade", list(self.cascade.as_ref())),
            ("fetchDepth", Value::Int(self.fetch_depth)),
            ("ignoreUntranslated", Value::Bool(self.ignore_untranslated)),
        ])
    }
}

/// `Reference`: the arguments of [`ReferenceOne`] and [`ReferenceMany`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reference {
    /// The name of the property of the node; the name of the field when
    /// `None`.
    pub property: Option<String>,
    /// The class of the referenced documents; any class when `None`.
    pub target_document: Option<String>,
    /// `weak`, `hard` or `path`.
    pub strategy: String,
    /// The cascade modes.
    pub cascade: Option<Vec<String>>,
}

impl Default for Reference {
    fn default() -> Self {
        Self {
            property: None,
            target_document: None,
            strategy: "weak".to_owned(),
            cascade: None,
        }
    }
}

impl Reference {
    fn properties(&self) -> PhpArray {
        array([
            ("cascade", list(self.cascade.as_ref())),
            ("property", text(self.property.as_ref())),
            ("targetDocument", text(self.target_document.as_ref())),
            ("strategy", Value::from(self.strategy.as_str())),
        ])
    }
}

/// `#[ReferenceOne]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReferenceOne(pub Reference);

impl ReferenceOne {
    fn properties(&self) -> PhpArray {
        self.0.properties()
    }
}

/// `#[ReferenceMany]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReferenceMany(pub Reference);

impl ReferenceMany {
    fn properties(&self) -> PhpArray {
        self.0.properties()
    }
}

/// `#[Referrers]`: the first two arguments are required.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Referrers {
    /// The field of the referring document that has the reference.
    pub referenced_by: String,
    /// The class of the referring documents.
    pub referring_document: String,
    /// The cascade modes.
    pub cascade: Option<Vec<String>>,
}

impl Referrers {
    fn properties(&self) -> PhpArray {
        array([
            ("cascade", list(self.cascade.as_ref())),
            ("referencedBy", Value::from(self.referenced_by.as_str())),
            (
                "referringDocument",
                Value::from(self.referring_document.as_str()),
            ),
        ])
    }
}

/// `#[MixedReferrers]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MixedReferrers {
    /// `weak`, `hard`, or `None` for both.
    pub reference_type: Option<String>,
}

impl MixedReferrers {
    fn properties(&self) -> PhpArray {
        array([("referenceType", text(self.reference_type.as_ref()))])
    }
}

/// The attributes of one class, its properties and its methods, in the
/// order of their declaration.
#[derive(Debug, Clone, Default)]
pub struct ClassAttributes {
    name: String,
    class: Vec<MappingAttribute>,
    properties: Vec<(String, Vec<MappingAttribute>)>,
    methods: Vec<(String, Vec<MappingAttribute>)>,
}

impl ClassAttributes {
    /// The attributes of `class`: none yet.
    pub fn new(class: impl Into<String>) -> Self {
        Self {
            name: class.into(),
            ..Self::default()
        }
    }

    /// Adds an attribute of the class.
    #[must_use]
    pub fn class(mut self, attribute: impl Into<MappingAttribute>) -> Self {
        self.class.push(attribute.into());
        self
    }

    /// Adds attributes to a property.
    #[must_use]
    pub fn property(
        mut self,
        name: &str,
        attributes: impl IntoIterator<Item = MappingAttribute>,
    ) -> Self {
        self.properties
            .push((name.to_owned(), attributes.into_iter().collect()));
        self
    }

    /// Adds attributes to a method.
    #[must_use]
    pub fn method(
        mut self,
        name: &str,
        attributes: impl IntoIterator<Item = MappingAttribute>,
    ) -> Self {
        self.methods
            .push((name.to_owned(), attributes.into_iter().collect()));
        self
    }
}

type Registry = RwLock<HashMap<String, Arc<ClassAttributes>>>;

fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(Registry::default)
}

/// Declares the attributes of a class, in place of an earlier declaration.
pub fn register_attributes(attributes: ClassAttributes) {
    registry()
        .write()
        .ignore_poison()
        .insert(attributes.name.to_ascii_lowercase(), Arc::new(attributes));
}

fn attributes_of(class: &str) -> Option<Arc<ClassAttributes>> {
    registry()
        .read()
        .ignore_poison()
        .get(&class.to_ascii_lowercase())
        .cloned()
}

/// `ReflectionClass::getAttributes()`.
pub fn class_attributes(class: &str) -> Vec<MappingAttribute> {
    attributes_of(class).map_or_default(|attributes| attributes.class.clone())
}

/// `ReflectionProperty::getAttributes()`, for the class that declares the
/// property.
pub fn property_attributes(class: &str, property: &str) -> Vec<MappingAttribute> {
    attributes_of(class).map_or_default(|attributes| {
        attributes
            .properties
            .iter()
            .filter(|(name, _)| name == property)
            .flat_map(|(_, attributes)| attributes.iter().cloned())
            .collect()
    })
}

/// `ReflectionMethod::getAttributes()`, for the class that declares the
/// method.
pub fn method_attributes(class: &str, method: &str) -> Vec<MappingAttribute> {
    attributes_of(class).map_or_default(|attributes| {
        attributes
            .methods
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case(method))
            .flat_map(|(_, attributes)| attributes.iter().cloned())
            .collect()
    })
}
