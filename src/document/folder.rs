//! A folder.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Document/Folder.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, MethodInfo, register_class};

use super::{
    ABSTRACT_FILE, AbstractFile, Accessor, COLLECTION, FOLDER, accessor_methods, constructable,
    constructor, document_handle, fluent, property, register_accessors,
};
use crate::collection_object::{ArrayCollectionObject, CollectionRef, collection};
use crate::mapping::attributes::{Child, Children, ClassAttributes, Document, register_attributes};
use crate::object::register_method;

const ACCESSORS: [Accessor; 1] = [("getChildren", Some("setChildren"), "children")];

pub(super) fn register() {
    let class = ClassInfo::class(FOLDER)
        .extends(ABSTRACT_FILE)
        .property(property("children", COLLECTION))
        .property(property("child", ABSTRACT_FILE))
        .method(MethodInfo::new("__construct"))
        .method(MethodInfo::new("addChild").required_parameters(1));
    register_class(accessor_methods(&ACCESSORS).fold(class, ClassInfo::method));
    register_accessors(FOLDER, &ACCESSORS);
    register_method(
        FOLDER,
        "__construct",
        constructor(|this| this.assign("children", ArrayCollectionObject::value(PhpArray::new()))),
    );
    register_method(
        FOLDER,
        "addChild",
        fluent(|this, call| collection(&this.read("children")?)?.add(call.argument(0))),
    );
    let all = || Some(vec!["all".to_owned()]);
    register_attributes(
        ClassAttributes::new(FOLDER)
            .class(Document {
                node_type: Some("nt:folder".to_owned()),
                mixins: Some(Vec::new()),
                ..Document::default()
            })
            .property(
                "children",
                [Children {
                    cascade: all(),
                    ..Children::default()
                }
                .into()],
            )
            .property(
                "child",
                [Child {
                    cascade: all(),
                    ..Child::default()
                }
                .into()],
            ),
    );
}

document_handle! {
    /// `Doctrine\ODM\PHPCR\Document\Folder`: a folder for files and other
    /// folders.
    Folder, FOLDER
}
constructable!(Folder, FOLDER);

impl Folder {
    /// The document as its parent class, with the methods of it.
    pub fn as_file(&self) -> AbstractFile {
        AbstractFile::from_object(Arc::clone(&self.0))
    }

    /// `getChildren()`.
    pub fn get_children(&self) -> Result<CollectionRef, Thrown> {
        collection(&self.call("getChildren", &[])?)
    }

    /// `setChildren()`.
    pub fn set_children(&self, children: &CollectionRef) -> Result<&Self, Thrown> {
        self.set("setChildren", children.to_value())
    }

    /// `addChild()`: adds a file, a folder or another document with a
    /// parent.
    pub fn add_child(&self, child: &Object) -> Result<&Self, Thrown> {
        self.set("addChild", Value::Object(Arc::clone(child)))
    }
}
