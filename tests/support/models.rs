//! The test models of upstream, declared from `tests/data/models.json`.
//!
//! `oracle/recorders/models.php` describes the classes through PHP's
//! reflection. Each class goes to the class registry of persistence, and its
//! mapping attributes go to the attribute registry of the ODM. The bodies of
//! the methods are in [`super::model_methods`].
//!
//! Upstream: none

use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_doctrine_persistence::mapping::driver::{ClassLocator, ClassNames};
use php2rs_doctrine_persistence::php_reflection::{
    ClassInfo, MethodInfo, PropertyInfo, Visibility, declared, register_class,
};
use php2rs_doctrine_phpcr_odm::mapping::attributes::{
    self as attr, ClassAttributes, MappingAttribute, register_attributes,
};
use php2rs_doctrine_phpcr_odm::mapping::driver::AttributeDriver;
use serde_json::Value as Json;

const MODELS: &str = include_str!("../data/models.json");

/// An `AttributeDriver` for the classes that upstream declares in a folder.
pub fn driver(folder: &str) -> AttributeDriver {
    register();
    let folder = format!("{folder}/");
    let classes: Vec<String> = declared()
        .iter()
        .filter(|class| {
            class
                .file_name()
                .is_some_and(|file| file.starts_with(&folder))
        })
        .map(|class| class.name().to_owned())
        .collect();
    let locator: Arc<dyn ClassLocator> = Arc::new(ClassNames::new(classes));
    AttributeDriver::new(locator)
}

/// Declares the models, once per process.
pub fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let classes: Json = serde_json::from_str(MODELS).unwrap();
        for class in classes.as_array().unwrap() {
            declare(class);
        }
        super::model_methods::register();
        super::repositories::register();
    });
}

fn text(json: &Json, key: &str) -> String {
    json[key].as_str().unwrap().to_owned()
}

fn list(json: &Json) -> &[Json] {
    json.as_array().map_or(&[], Vec::as_slice)
}

fn is_true(json: &Json) -> bool {
    json.as_bool().unwrap_or(false)
}

fn visibility(json: &Json) -> Visibility {
    match json["visibility"].as_str() {
        Some("private") => Visibility::Private,
        Some("protected") => Visibility::Protected,
        _ => Visibility::Public,
    }
}

fn declare(class: &Json) {
    let name = text(class, "name");
    let mut info = if is_true(&class["interface"]) {
        ClassInfo::interface(name.as_str())
    } else {
        ClassInfo::class(name.as_str())
    }
    .file(text(class, "file"));
    if is_true(&class["abstract"]) {
        info = info.abstract_class();
    }
    if let Some(parent) = class["parent"].as_str() {
        info = info.extends(parent);
    }
    for interface in list(&class["interfaces"]) {
        info = info.implements(interface.as_str().unwrap());
    }
    let mut attributes = ClassAttributes::new(name);
    for attribute in list(&class["attributes"]) {
        attributes = attributes.class(mapping_attribute(attribute));
    }
    for property in list(&class["properties"]) {
        let property_name = text(property, "name");
        attributes = attributes.property(&property_name, of(property));
        let mut declared = match property["type"].as_array() {
            Some(r#type) => PropertyInfo::typed(
                property_name,
                r#type[0].as_str().unwrap(),
                is_true(&r#type[1]),
            ),
            None => PropertyInfo::new(property_name),
        }
        .visibility(visibility(property));
        if is_true(&property["static"]) {
            declared = declared.static_property();
        }
        declared = match list(&property["default"]) {
            [default] => declared.default_value(value(default)),
            _ => declared.no_default(),
        };
        info = info.property(declared);
    }
    for method in list(&class["methods"]) {
        let method_name = text(method, "name");
        attributes = attributes.method(&method_name, of(method));
        let required = method["required"].as_u64().unwrap_or(0);
        let mut declared = MethodInfo::new(method_name)
            .visibility(visibility(method))
            .required_parameters(usize::try_from(required).unwrap());
        if is_true(&method["static"]) {
            declared = declared.static_method();
        }
        info = info.method(declared);
    }
    register_class(info);
    register_attributes(attributes);
}

fn of(member: &Json) -> Vec<MappingAttribute> {
    list(&member["attributes"])
        .iter()
        .map(mapping_attribute)
        .collect()
}

/// The PHP value of a JSON value.
pub fn value(json: &Json) -> Value {
    match json {
        Json::Null => Value::Null,
        Json::Bool(value) => Value::Bool(*value),
        Json::Number(number) => number
            .as_i64()
            .map_or_else(|| Value::Float(number.as_f64().unwrap()), Value::Int),
        Json::String(text) => Value::from(text.as_str()),
        Json::Array(values) => Value::Array(PhpArray::list(values.iter().map(value))),
        Json::Object(entries) => Value::Array(
            entries
                .iter()
                .map(|(key, entry)| (Key::from(key.as_str()), value(entry)))
                .collect(),
        ),
    }
}

/// An attribute: `[class, properties]`.
fn mapping_attribute(json: &Json) -> MappingAttribute {
    let properties = &json[1];
    let string = |key: &str| properties[key].as_str().map(ToOwned::to_owned);
    let strings = |key: &str| {
        properties[key].as_array().map(|values| {
            values
                .iter()
                .map(|value| value.as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        })
    };
    let flag = |key: &str| properties[key].as_bool();
    let document = || attr::Document {
        node_type: string("nodeType"),
        repository_class: string("repositoryClass"),
        translator: string("translator"),
        mixins: strings("mixins"),
        inherit_mixins: flag("inheritMixins"),
        versionable: string("versionable"),
        referenceable: flag("referenceable"),
        unique_node_type: flag("uniqueNodeType"),
        child_classes: strings("childClasses"),
        is_leaf: flag("isLeaf"),
    };
    let field = || attr::Field {
        property: string("property"),
        r#type: string("type").unwrap(),
        multivalue: flag("multivalue").unwrap(),
        assoc: string("assoc"),
        nullable: flag("nullable").unwrap(),
        translated: flag("translated").unwrap(),
    };
    let reference = || attr::Reference {
        property: string("property"),
        target_document: string("targetDocument"),
        strategy: string("strategy").unwrap(),
        cascade: strings("cascade"),
    };
    match json[0].as_str().unwrap() {
        "Document" => document().into(),
        "MappedSuperclass" => attr::MappedSuperclass(document()).into(),
        "Field" => field().into(),
        "Uuid" => attr::Uuid(field()).into(),
        "Id" => attr::Id {
            id: flag("id").unwrap(),
            r#type: string("type").unwrap(),
            strategy: string("strategy"),
        }
        .into(),
        "ParentDocument" => attr::ParentDocument {
            cascade: strings("cascade"),
        }
        .into(),
        "Child" => attr::Child {
            node_name: string("nodeName"),
            cascade: strings("cascade"),
        }
        .into(),
        "Children" => attr::Children {
            filter: strings("filter"),
            fetch_depth: properties["fetchDepth"].as_i64().unwrap(),
            ignore_untranslated: flag("ignoreUntranslated").unwrap(),
            cascade: strings("cascade"),
        }
        .into(),
        "ReferenceOne" => attr::ReferenceOne(reference()).into(),
        "ReferenceMany" => attr::ReferenceMany(reference()).into(),
        "Referrers" => attr::Referrers {
            referenced_by: string("referencedBy").unwrap(),
            referring_document: string("referringDocument").unwrap(),
            cascade: strings("cascade"),
        }
        .into(),
        "MixedReferrers" => attr::MixedReferrers {
            reference_type: string("referenceType"),
        }
        .into(),
        "Node" => attr::Node.into(),
        "Nodename" => attr::Nodename.into(),
        "Locale" => attr::Locale.into(),
        "Depth" => attr::Depth.into(),
        "VersionName" => attr::VersionName.into(),
        "VersionCreated" => attr::VersionCreated.into(),
        "PrePersist" => attr::PrePersist.into(),
        "PostPersist" => attr::PostPersist.into(),
        "PreUpdate" => attr::PreUpdate.into(),
        "PostUpdate" => attr::PostUpdate.into(),
        "PreRemove" => attr::PreRemove.into(),
        "PostRemove" => attr::PostRemove.into(),
        "PostLoad" => attr::PostLoad.into(),
        other => panic!("an attribute of the class {other}"),
    }
}
