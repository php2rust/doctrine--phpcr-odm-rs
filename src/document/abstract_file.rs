//! What a file and a folder have in common.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Document/AbstractFile.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, register_class};

use super::{
    ABSTRACT_FILE, Accessor, DATE, NODE, accessor_methods, document_handle, nullable,
    optional_text, property, register_accessors, text, this_of,
};
use crate::hierarchy_interface::{self, HierarchyInterface};
use crate::mapping::attributes::{
    ClassAttributes, Document, Field, Id, MappedSuperclass, Node, Nodename, ParentDocument,
    register_attributes,
};
use crate::object::{method, register_method};

const ACCESSORS: [Accessor; 5] = [
    ("getId", Some("setId"), "id"),
    ("getNodename", Some("setNodename"), "nodename"),
    ("getParentDocument", Some("setParentDocument"), "parent"),
    ("getCreated", None, "created"),
    ("getCreatedBy", None, "createdBy"),
];

pub(super) fn register() {
    let class = ClassInfo::class(ABSTRACT_FILE)
        .abstract_class()
        .implements("Stringable")
        .implements(hierarchy_interface::CLASS)
        .property(property("id", "string"))
        .property(property("node", NODE))
        .property(property("nodename", "string").default_value(Value::from("")))
        .property(nullable("parent", "object"))
        .property(nullable("created", DATE).default_value(Value::Null))
        .property(nullable("createdBy", "string").default_value(Value::Null));
    register_class(accessor_methods(&ACCESSORS).fold(class, ClassInfo::method));
    register_accessors(ABSTRACT_FILE, &ACCESSORS);
    register_method(
        ABSTRACT_FILE,
        "__toString",
        method(|this, _| this_of(this)?.read("nodename")),
    );
    let field = |property: &str, r#type: &str| Field {
        property: Some(property.to_owned()),
        ..Field::of_type(r#type)
    };
    register_attributes(
        ClassAttributes::new(ABSTRACT_FILE)
            .class(MappedSuperclass(Document {
                mixins: Some(vec!["mix:created".to_owned()]),
                ..Document::default()
            }))
            .property("id", [Id::strategy("parent").into()])
            .property("node", [Node.into()])
            .property("nodename", [Nodename.into()])
            .property("parent", [ParentDocument::default().into()])
            .property("created", [field("jcr:created", "date").into()])
            .property("createdBy", [field("jcr:createdBy", "string").into()]),
    );
}

document_handle! {
    /// `Doctrine\ODM\PHPCR\Document\AbstractFile`: a file or a folder.
    AbstractFile, ABSTRACT_FILE
}

impl AbstractFile {
    /// The handle of a file or a folder.
    pub(super) const fn from_object(document: Object) -> Self {
        Self(document)
    }

    /// `setId()`.
    pub fn set_id(&self, id: &str) -> Result<&Self, Thrown> {
        self.set("setId", id)
    }

    /// `getId()`.
    pub fn get_id(&self) -> Result<String, Thrown> {
        text(&self.call("getId", &[])?)
    }

    /// `getNodename()`.
    pub fn get_nodename(&self) -> Result<String, Thrown> {
        text(&self.call("getNodename", &[])?)
    }

    /// `setNodename()`.
    pub fn set_nodename(&self, name: &str) -> Result<&Self, Thrown> {
        self.set("setNodename", name)
    }

    /// `getCreated()`: a `DateTimeInterface`, or `null` for a document that
    /// is not stored.
    pub fn get_created(&self) -> Result<Value, Thrown> {
        self.call("getCreated", &[])
    }

    /// `getCreatedBy()`.
    pub fn get_created_by(&self) -> Result<Option<String>, Thrown> {
        optional_text(&self.call("getCreatedBy", &[])?)
    }
}

impl HierarchyInterface for AbstractFile {
    fn get_parent_document(&self) -> Result<Option<Object>, Thrown> {
        Ok(self.call("getParentDocument", &[])?.as_object().cloned())
    }

    fn set_parent_document(&self, parent: &Object) -> Result<&Self, Thrown> {
        self.set("setParentDocument", Value::Object(Arc::clone(parent)))
    }
}
