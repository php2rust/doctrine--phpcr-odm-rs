//! The document of a node without a class.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Document/Generic.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, MethodInfo, register_class};
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface, node_of};

use super::{
    Accessor, COLLECTION, GENERIC, NODE, accessor_methods, constructable, constructor,
    document_handle, fluent, nullable, property, register_accessors, text, this_of,
};
use crate::collection_object::{ArrayCollectionObject, CollectionRef, collection};
use crate::exception::BadMethodCallException;
use crate::mapping::attributes::{
    Children, ClassAttributes, Document, Id, MixedReferrers, Node, Nodename, ParentDocument,
    register_attributes,
};
use crate::object::{method, register_method};

const ACCESSORS: [Accessor; 6] = [
    ("getId", None, "id"),
    ("getNode", None, "node"),
    ("getNodename", Some("setNodename"), "nodename"),
    ("getParentDocument", Some("setParentDocument"), "parent"),
    ("getChildren", Some("setChildren"), "children"),
    ("getReferrers", Some("setReferrers"), "referrers"),
];

pub(super) fn register() {
    let class = ClassInfo::class(GENERIC)
        .implements("Stringable")
        .property(property("id", "string"))
        .property(property("node", NODE))
        .property(property("nodename", "string").default_value(Value::from("")))
        .property(nullable("parent", "object"))
        .property(property("children", COLLECTION))
        .property(property("referrers", COLLECTION))
        .method(MethodInfo::new("__construct"))
        .method(MethodInfo::new("addChild").required_parameters(1))
        .method(MethodInfo::new("addReferrer").required_parameters(1));
    register_class(accessor_methods(&ACCESSORS).fold(class, ClassInfo::method));
    register_accessors(GENERIC, &ACCESSORS);
    for (getter, name, message) in [
        ("getId", "id", "Do not call getId on unsaved objects."),
        (
            "getParentDocument",
            "parent",
            "Do not call getParentDocument on unsaved objects before setting the parent.",
        ),
    ] {
        register_method(
            GENERIC,
            getter,
            method(move |this, _| {
                this_of(this)?
                    .get(name)
                    .filter(|value| !value.is_null())
                    .ok_or_else(|| BadMethodCallException::thrown(message))
            }),
        );
    }
    register_method(
        GENERIC,
        "__construct",
        constructor(|this| {
            this.assign("children", ArrayCollectionObject::value(PhpArray::new()))?;
            this.assign("referrers", ArrayCollectionObject::value(PhpArray::new()))
        }),
    );
    for (adder, name) in [("addChild", "children"), ("addReferrer", "referrers")] {
        register_method(
            GENERIC,
            adder,
            fluent(move |this, call| collection(&this.read(name)?)?.add(call.argument(0))),
        );
    }
    register_method(
        GENERIC,
        "__toString",
        method(|this, _| this_of(this)?.read("nodename")),
    );
    register_attributes(
        ClassAttributes::new(GENERIC)
            .class(Document::default())
            .property("id", [Id::strategy("parent").into()])
            .property("node", [Node.into()])
            .property("nodename", [Nodename.into()])
            .property("parent", [ParentDocument::default().into()])
            .property("children", [Children::default().into()])
            .property("referrers", [MixedReferrers::default().into()]),
    );
}

document_handle! {
    /// `Doctrine\ODM\PHPCR\Document\Generic`: any node, without its
    /// properties.
    Generic, GENERIC
}
constructable!(Generic, GENERIC);

impl Generic {
    /// `getId()`.
    ///
    /// # Errors
    ///
    /// `BadMethodCallException` for a document without an id.
    pub fn get_id(&self) -> Result<String, Thrown> {
        text(&self.call("getId", &[])?)
    }

    /// `getNode()`.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a document that is not stored.
    pub fn get_node(&self) -> Result<Arc<dyn NodeInterface>, Thrown> {
        node_of(&self.call("getNode", &[])?)
            .cloned()
            .ok_or_else(|| Thrown::new("TypeError", "getNode(): Return value must be a node", 0))
    }

    /// `getNodename()`.
    pub fn get_nodename(&self) -> Result<String, Thrown> {
        text(&self.call("getNodename", &[])?)
    }

    /// `setNodename()`.
    pub fn set_nodename(&self, name: &str) -> Result<&Self, Thrown> {
        self.set("setNodename", name)
    }

    /// `getParentDocument()`.
    ///
    /// # Errors
    ///
    /// `BadMethodCallException` for a document without a parent.
    pub fn get_parent_document(&self) -> Result<Object, Thrown> {
        self.call("getParentDocument", &[])?
            .as_object()
            .cloned()
            .ok_or_else(|| Thrown::new("TypeError", "The parent must be of type object", 0))
    }

    /// `setParentDocument()`.
    pub fn set_parent_document(&self, parent: &Object) -> Result<&Self, Thrown> {
        self.set("setParentDocument", Value::Object(Arc::clone(parent)))
    }

    /// `getChildren()`.
    pub fn get_children(&self) -> Result<CollectionRef, Thrown> {
        collection(&self.call("getChildren", &[])?)
    }

    /// `setChildren()`.
    pub fn set_children(&self, children: &CollectionRef) -> Result<&Self, Thrown> {
        self.set("setChildren", children.to_value())
    }

    /// `addChild()`.
    pub fn add_child(&self, child: &Object) -> Result<&Self, Thrown> {
        self.set("addChild", Value::Object(Arc::clone(child)))
    }

    /// `getReferrers()`.
    pub fn get_referrers(&self) -> Result<CollectionRef, Thrown> {
        collection(&self.call("getReferrers", &[])?)
    }

    /// `setReferrers()`.
    pub fn set_referrers(&self, referrers: &CollectionRef) -> Result<&Self, Thrown> {
        self.set("setReferrers", referrers.to_value())
    }

    /// `addReferrer()`.
    pub fn add_referrer(&self, referrer: &Object) -> Result<&Self, Thrown> {
        self.set("addReferrer", Value::Object(Arc::clone(referrer)))
    }
}
