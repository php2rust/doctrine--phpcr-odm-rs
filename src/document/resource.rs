//! The data of a file.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Document/Resource.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown, Value, ops};
use php2rs_doctrine_persistence::php_reflection::{
    ClassInfo, MethodInfo, PropertyInfo, register_class,
};
use php2rs_phpcr_phpcr::{ExceptionClass, node_of};

use super::{
    Accessor, DATE, NODE, RESOURCE, accessor_methods, constructable, document_handle,
    optional_text, property, register_accessors, text, this_of,
};
use crate::exception::BadMethodCallException;
use crate::mapping::attributes::{
    ClassAttributes, Document, Field, Id, Node, Nodename, ParentDocument, register_attributes,
};
use crate::object::{Call, invoke, method, register_method};

const ACCESSORS: [Accessor; 7] = [
    ("getNodename", Some("setNodename"), "nodename"),
    ("getParentDocument", Some("setParentDocument"), "parent"),
    ("getData", Some("setData"), "data"),
    ("getMimeType", Some("setMimeType"), "mimeType"),
    ("getEncoding", Some("setEncoding"), "encoding"),
    ("getLastModified", Some("setLastModified"), "lastModified"),
    (
        "getLastModifiedBy",
        Some("setLastModifiedBy"),
        "lastModifiedBy",
    ),
];

pub(super) fn register() {
    let class = ClassInfo::class(RESOURCE)
        .implements("Stringable")
        .property(property("id", "string"))
        .property(property("node", NODE))
        .property(property("nodename", "string"))
        .property(property("parent", "object"))
        .property(PropertyInfo::new("data").protected())
        .property(
            property("mimeType", "string").default_value(Value::from("application/octet-stream")),
        )
        .property(property("encoding", "string"))
        .property(property("lastModified", DATE))
        .property(property("lastModifiedBy", "string"))
        .method(MethodInfo::new("getSize"))
        .method(MethodInfo::new("getMime"));
    register_class(accessor_methods(&ACCESSORS).fold(class, ClassInfo::method));
    register_accessors(RESOURCE, &ACCESSORS);
    register_method(
        RESOURCE,
        "getSize",
        method(|this, _| {
            let node = this_of(this)?.get("node").ok_or_else(|| {
                BadMethodCallException::thrown(
                    "Do not call Resource::getSize on unsaved objects, as it only reads the stored size.",
                )
            })?;
            let size = node_of(&node)
                .map(|node| node.get_property("jcr:data")?.get_length())
                .transpose()?
                .and_then(php2rs_phpcr_phpcr::OneOrMany::one);
            Ok(size.map_or(Value::Null, Value::Int))
        }),
    );
    register_method(
        RESOURCE,
        "getMime",
        method(|this, _| {
            let mime = text(&invoke(this, "getMimeType", Call::default())?)?;
            let encoding = invoke(this, "getEncoding", Call::default())?;
            Ok(Value::from(if encoding.is_truthy() {
                format!("{mime}; charset={}", text(&encoding)?)
            } else {
                mime
            }))
        }),
    );
    register_method(
        RESOURCE,
        "__toString",
        method(|this, _| this_of(this)?.read("nodename")),
    );
    let field = |property: &str, r#type: &str| Field {
        property: Some(property.to_owned()),
        ..Field::of_type(r#type)
    };
    register_attributes(
        ClassAttributes::new(RESOURCE)
            .class(Document {
                node_type: Some("nt:resource".to_owned()),
                ..Document::default()
            })
            .property("id", [Id::default().into()])
            .property("node", [Node.into()])
            .property("nodename", [Nodename.into()])
            .property("parent", [ParentDocument::default().into()])
            .property("data", [field("jcr:data", "binary").into()])
            .property("mimeType", [field("jcr:mimeType", "string").into()])
            .property(
                "encoding",
                [Field {
                    nullable: true,
                    ..field("jcr:encoding", "string")
                }
                .into()],
            )
            .property("lastModified", [field("jcr:lastModified", "date").into()])
            .property(
                "lastModifiedBy",
                [field("jcr:lastModifiedBy", "string").into()],
            ),
    );
}

document_handle! {
    /// `Doctrine\ODM\PHPCR\Document\Resource`: the content of a
    /// [`File`](super::File), with its type.
    Resource, RESOURCE
}
constructable!(Resource, RESOURCE);

impl Resource {
    /// `getNodename()`.
    pub fn get_nodename(&self) -> Result<String, Thrown> {
        text(&self.call("getNodename", &[])?)
    }

    /// `setNodename()`.
    pub fn set_nodename(&self, name: &str) -> Result<&Self, Thrown> {
        self.set("setNodename", name)
    }

    /// `getParentDocument()`.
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

    /// `setData()`: a stream.
    pub fn set_data(&self, data: impl Into<Value>) -> Result<&Self, Thrown> {
        self.set("setData", data)
    }

    /// `getData()`: a stream.
    pub fn get_data(&self) -> Result<Value, Thrown> {
        self.call("getData", &[])
    }

    /// `getSize()`: the number of bytes that are stored.
    ///
    /// # Errors
    ///
    /// `BadMethodCallException` for a document that is not stored.
    pub fn get_size(&self) -> Result<i64, Thrown> {
        Ok(ops::to_int(&self.call("getSize", &[])?))
    }

    /// `setMimeType()`.
    pub fn set_mime_type(&self, mime_type: &str) -> Result<&Self, Thrown> {
        self.set("setMimeType", mime_type)
    }

    /// `getMimeType()`.
    pub fn get_mime_type(&self) -> Result<String, Thrown> {
        text(&self.call("getMimeType", &[])?)
    }

    /// `setEncoding()`.
    pub fn set_encoding(&self, encoding: &str) -> Result<&Self, Thrown> {
        self.set("setEncoding", encoding)
    }

    /// `getEncoding()`.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a new document without one.
    pub fn get_encoding(&self) -> Result<Option<String>, Thrown> {
        optional_text(&self.call("getEncoding", &[])?)
    }

    /// `setLastModified()`: a `DateTimeInterface`.
    pub fn set_last_modified(&self, last_modified: impl Into<Value>) -> Result<&Self, Thrown> {
        self.set("setLastModified", last_modified)
    }

    /// `getLastModified()`: a `DateTimeInterface`.
    pub fn get_last_modified(&self) -> Result<Value, Thrown> {
        self.call("getLastModified", &[])
    }

    /// `setLastModifiedBy()`.
    pub fn set_last_modified_by(&self, last_modified_by: &str) -> Result<&Self, Thrown> {
        self.set("setLastModifiedBy", last_modified_by)
    }

    /// `getLastModifiedBy()`.
    pub fn get_last_modified_by(&self) -> Result<Option<String>, Thrown> {
        optional_text(&self.call("getLastModifiedBy", &[])?)
    }

    /// `getMime()`: the MIME type with the character set, as in HTTP.
    pub fn get_mime(&self) -> Result<String, Thrown> {
        text(&self.call("getMime", &[])?)
    }
}
