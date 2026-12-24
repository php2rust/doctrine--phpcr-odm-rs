//! The documents that the ODM itself has.
//!
//! PHP has these classes in its autoloader. Here [`register`] declares them
//! with their properties, methods and attributes in the class registry, and
//! each class has a typed handle.
//!
//! Upstream: none

mod abstract_file;
mod file;
mod folder;
mod generic;
mod resource;

use std::iter;
use std::sync::Arc;

pub use abstract_file::AbstractFile;
pub use file::File;
pub use folder::Folder;
pub use generic::Generic;
use php2rs_compatibility_tools::value::{Object, Thrown, Value, ops};
use php2rs_doctrine_persistence::php_reflection::{MethodInfo, PropertyInfo};
pub use resource::Resource;

use crate::object::{
    Call, DocumentObject, MethodBody, document, method, register_method, void_method,
};

/// `AbstractFile::class`.
pub const ABSTRACT_FILE: &str = "Doctrine\\ODM\\PHPCR\\Document\\AbstractFile";
/// `File::class`.
pub const FILE: &str = "Doctrine\\ODM\\PHPCR\\Document\\File";
/// `Folder::class`.
pub const FOLDER: &str = "Doctrine\\ODM\\PHPCR\\Document\\Folder";
/// `Generic::class`.
pub const GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
/// `Resource::class`.
pub const RESOURCE: &str = "Doctrine\\ODM\\PHPCR\\Document\\Resource";

/// The classes, for the driver of the built-in documents.
pub const CLASSES: [&str; 5] = [ABSTRACT_FILE, FILE, FOLDER, GENERIC, RESOURCE];

/// Declares the classes.
pub(crate) fn register() {
    abstract_file::register();
    file::register();
    folder::register();
    generic::register();
    resource::register();
}

const NODE: &str = "PHPCR\\NodeInterface";
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";
const DATE: &str = "DateTimeInterface";

/// `protected Type $name;`
fn property(name: &str, r#type: &str) -> PropertyInfo {
    PropertyInfo::typed(name, r#type, false).protected()
}

/// `protected ?Type $name;`
fn nullable(name: &str, r#type: &str) -> PropertyInfo {
    PropertyInfo::typed(name, r#type, true).protected()
}

/// A getter and the setter of a property, as `(getter, setter, property)`.
type Accessor = (&'static str, Option<&'static str>, &'static str);

/// Declares the bodies of getters and setters.
fn register_accessors(class: &str, accessors: &[Accessor]) {
    for (getter, setter, name) in accessors.iter().copied() {
        register_method(
            class,
            getter,
            method(move |this, _| this_of(this)?.read(name)),
        );
        if let Some(setter) = setter {
            register_method(
                class,
                setter,
                fluent(move |this, call| this.assign(name, call.argument(0))),
            );
        }
    }
}

/// The names of the accessors as methods of the class.
fn accessor_methods(accessors: &[Accessor]) -> impl Iterator<Item = MethodInfo> {
    accessors.iter().flat_map(|(getter, setter, _)| {
        iter::once(MethodInfo::new(*getter))
            .chain(setter.map(|setter| MethodInfo::new(setter).required_parameters(1)))
    })
}

/// The body of a method that returns `$this`.
fn fluent(
    body: impl Fn(&DocumentObject, Call<'_>) -> Result<(), Thrown> + Send + Sync + 'static,
) -> MethodBody {
    method(move |this, call| {
        body(this_of(this)?, call)?;
        Ok(Value::Object(Arc::clone(this)))
    })
}

/// The body of a constructor.
fn constructor(
    body: impl Fn(&DocumentObject) -> Result<(), Thrown> + Send + Sync + 'static,
) -> MethodBody {
    void_method(move |this, _| body(this_of(this)?))
}

fn this_of(this: &Object) -> Result<&DocumentObject, Thrown> {
    document(this).ok_or_else(|| {
        Thrown::new(
            "Error",
            format!("{} is not a document of the ODM", this.class()),
            0,
        )
    })
}

fn text(value: &Value) -> Result<String, Thrown> {
    Ok(ops::to_string(value)?.to_string_lossy().into_owned())
}

fn optional_text(value: &Value) -> Result<Option<String>, Thrown> {
    if value.is_null() {
        Ok(None)
    } else {
        text(value).map(Some)
    }
}

/// Declares the typed handle of a document class.
macro_rules! document_handle {
    ($(#[$meta:meta])* $name:ident, $class:expr) => {
        $(#[$meta])*
        #[derive(Debug, Clone)]
        pub struct $name(::php2rs_compatibility_tools::value::Object);

        impl $name {
            /// The handle of a document; `None` for an object of another
            /// class.
            pub fn of(document: &::php2rs_compatibility_tools::value::Object) -> ::std::option::Option<Self> {
                document
                    .instance_of($class)
                    .then(|| Self(::std::sync::Arc::clone(document)))
            }

            /// The document.
            pub const fn object(&self) -> &::php2rs_compatibility_tools::value::Object {
                &self.0
            }

            /// The document as a value.
            pub fn to_value(&self) -> ::php2rs_compatibility_tools::value::Value {
                ::php2rs_compatibility_tools::value::Value::Object(::std::sync::Arc::clone(&self.0))
            }

            fn call(
                &self,
                method: &str,
                arguments: &[::php2rs_compatibility_tools::value::Value],
            ) -> ::std::result::Result<::php2rs_compatibility_tools::value::Value, ::php2rs_compatibility_tools::value::Thrown> {
                $crate::object::invoke(
                    &self.0,
                    method,
                    $crate::object::Call::with(arguments),
                )
            }

            /// A call of a setter, which returns the document.
            fn set(
                &self,
                method: &str,
                argument: impl Into<::php2rs_compatibility_tools::value::Value>,
            ) -> ::std::result::Result<&Self, ::php2rs_compatibility_tools::value::Thrown> {
                self.call(method, &[argument.into()])?;
                Ok(self)
            }
        }
    };
}
use document_handle;

/// Declares the constructor of a handle.
macro_rules! constructable {
    ($name:ident, $class:expr) => {
        impl $name {
            /// A new document.
            ///
            /// # Errors
            ///
            /// None for this class: the constructor cannot fail.
            pub fn new() -> ::std::result::Result<Self, ::php2rs_compatibility_tools::value::Thrown>
            {
                $crate::object::construct($class, &[]).map(|document| Self(document as _))
            }
        }
    };
}
use constructable;
