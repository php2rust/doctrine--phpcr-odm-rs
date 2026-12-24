//! A file.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Document/File.php

use std::fs;
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use php2rs_compatibility_tools::value::datetime::{
    DateTime, DateTimeImmutable, TimeZone, date_default_timezone_get,
};
use php2rs_compatibility_tools::value::{Object, PhpString, Thrown, Value, ops, stream};
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, MethodInfo, register_class};
use php2rs_phpcr_phpcr::ExceptionClass;
use symfony_mime::{FileinfoMimeTypeGuesser, MimeTypeGuesser};

use super::{
    ABSTRACT_FILE, AbstractFile, FILE, RESOURCE, Resource, constructable, document_handle, fluent,
    property, this_of,
};
use crate::exception::RuntimeException;
use crate::mapping::attributes::{Child, ClassAttributes, Document, register_attributes};
use crate::object::{Call, DocumentObject, invoke, method, register_method};

pub(super) fn register() {
    register_class(
        ClassInfo::class(FILE)
            .extends(ABSTRACT_FILE)
            .property(property("content", RESOURCE))
            .method(MethodInfo::new("setFileContentFromFilesystem").required_parameters(1))
            .method(MethodInfo::new("setContent").required_parameters(1))
            .method(MethodInfo::new("getContent"))
            .method(MethodInfo::new("setFileContent").required_parameters(1))
            .method(MethodInfo::new("getFileContentAsStream"))
            .method(MethodInfo::new("getFileContent")),
    );
    register_method(
        FILE,
        "setFileContentFromFilesystem",
        fluent(|this, call| {
            let filename = ops::to_string(&call.argument(0))?;
            set_content_from_filesystem(this, &filename.to_string_lossy())
        }),
    );
    register_method(
        FILE,
        "setContent",
        fluent(|this, call| this.assign("content", call.argument(0))),
    );
    register_method(
        FILE,
        "getContent",
        method(|this, _| content_of(this_of(this)?).map(|content| content.to_value())),
    );
    register_method(
        FILE,
        "setFileContent",
        fluent(|this, call| {
            let content = content_of(this)?;
            let data = call.argument(0);
            let data = match data {
                Value::Resource(ref resource) if resource.is_open() => data,
                data => {
                    let stream = open("php://memory", "rwb+")?
                        .ok_or_else(|| RuntimeException::thrown("Failed to open php://memory"))?;
                    stream::fwrite(&stream, ops::to_string(&data)?.as_bytes())?;
                    stream::rewind(&stream)?;
                    Value::Resource(stream)
                }
            };
            content.set_data(data).map(drop)
        }),
    );
    register_method(
        FILE,
        "getFileContentAsStream",
        method(|this, _| data_of(this)),
    );
    register_method(
        FILE,
        "getFileContent",
        method(|this, _| {
            let data = data_of(this)?;
            let Value::Resource(data) = &data else {
                return Err(Thrown::new(
                    "TypeError",
                    format!(
                        "stream_get_contents(): Argument #1 ($stream) must be of type resource, {} given",
                        data.debug_type()
                    ),
                    0,
                ));
            };
            Ok(Value::String(
                stream::stream_get_contents(data, None, -1)?.unwrap_or_default(),
            ))
        }),
    );
    register_attributes(
        ClassAttributes::new(FILE)
            .class(Document {
                node_type: Some("nt:file".to_owned()),
                mixins: Some(Vec::new()),
                referenceable: Some(true),
                ..Document::default()
            })
            .property(
                "content",
                [Child {
                    node_name: Some("jcr:content".to_owned()),
                    cascade: Some(vec!["all".to_owned()]),
                }
                .into()],
            ),
    );
}

/// `getContent()`: makes the content if there is none.
fn content_of(this: &DocumentObject) -> Result<Resource, Thrown> {
    let content = this
        .get("content")
        .and_then(|content| Resource::of(content.as_object()?));
    if let Some(content) = content {
        return Ok(content);
    }
    let content = Resource::new()?;
    this.assign("content", content.to_value())?;
    content.set_last_modified(DateTime::object(DateTimeImmutable::now(
        date_default_timezone_get(),
    )))?;
    Ok(content)
}

/// `$this->getContent()->getData()`.
fn data_of(this: &Object) -> Result<Value, Thrown> {
    let content = invoke(this, "getContent", Call::default())?;
    content.as_object().map_or(Ok(Value::Null), |content| {
        invoke(content, "getData", Call::default())
    })
}

fn open(filename: &str, mode: &str) -> Result<Option<stream::Resource>, Thrown> {
    stream::fopen(filename.as_bytes(), mode.as_bytes())
        .map_err(|unsupported| Thrown::new("Unsupported", unsupported.0, 0))
}

/// The body of `setFileContentFromFilesystem()`.
fn set_content_from_filesystem(this: &DocumentObject, filename: &str) -> Result<(), Thrown> {
    if filename.is_empty() || filename == "0" {
        return Err(RuntimeException::thrown("The filename may not be empty"));
    }
    let Ok(bytes) = fs::read(filename) else {
        return Err(RuntimeException::thrown(format!(
            "File \"{filename}\" not found or not readable"
        )));
    };
    let content = content_of(this)?;
    let stream = open(filename, "rb")?
        .ok_or_else(|| RuntimeException::thrown(format!("Failed to open file \"{filename}\"")))?;
    content.set_data(Value::Resource(stream))?;

    let modified = fs::metadata(filename)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .and_then(|modified| i64::try_from(modified.as_secs()).ok())
        .unwrap_or_default();
    content.set_last_modified(DateTime::object(DateTimeImmutable::from_timestamp(
        modified,
        0,
        TimeZone::Offset(0),
    )))?;

    let mime_type = FileinfoMimeTypeGuesser::new()
        .guess_mime_type(filename.as_bytes())
        .map_err(|error| Thrown::new("RuntimeException", error.to_string(), 0))?;
    content.set_mime_type(&mime_type.unwrap_or_default())?;
    content.set_encoding(encoding_of(&bytes))?;
    Ok(())
}

/// `$finfo->file($filename, FILEINFO_MIME_ENCODING)`: the character set
/// that PHP's fileinfo gives for these bytes.
fn encoding_of(bytes: &[u8]) -> &'static str {
    // The control characters that fileinfo permits in a text.
    let is_text = |byte: u8| matches!(byte, 7..=13 | 27 | 32..=126);
    if bytes.is_empty() {
        "binary"
    } else if bytes.starts_with(&[0xff, 0xfe]) {
        "utf-16le"
    } else if bytes.starts_with(&[0xfe, 0xff]) {
        "utf-16be"
    } else if bytes.iter().copied().all(is_text) {
        "us-ascii"
    } else if bytes.iter().any(|byte| byte.is_ascii() && !is_text(*byte)) {
        "binary"
    } else if str::from_utf8(bytes).is_ok() {
        "utf-8"
    } else if bytes
        .iter()
        .all(|byte| !matches!(byte, 0x80..=0x84 | 0x86..=0x9f))
    {
        "iso-8859-1"
    } else {
        "unknown-8bit"
    }
}

document_handle! {
    /// `Doctrine\ODM\PHPCR\Document\File`: a file with its content.
    File, FILE
}
constructable!(File, FILE);

impl File {
    /// The document as its parent class, with the methods of it.
    pub fn as_file(&self) -> AbstractFile {
        AbstractFile::from_object(Arc::clone(&self.0))
    }

    /// `setFileContentFromFilesystem()`: takes the content, the date, the
    /// type and the character set of a file.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for a file that cannot be read.
    pub fn set_file_content_from_filesystem(&self, filename: &str) -> Result<&Self, Thrown> {
        self.set("setFileContentFromFilesystem", filename)
    }

    /// `setContent()`.
    pub fn set_content(&self, content: &Resource) -> Result<&Self, Thrown> {
        self.set("setContent", content.to_value())
    }

    /// `getContent()`: makes the content if there is none.
    pub fn get_content(&self) -> Result<Resource, Thrown> {
        let content = self.call("getContent", &[])?;
        content
            .as_object()
            .and_then(Resource::of)
            .ok_or_else(|| Thrown::new("TypeError", "The content must be a Resource", 0))
    }

    /// `setFileContent()`: a stream or a string.
    pub fn set_file_content(&self, content: impl Into<Value>) -> Result<&Self, Thrown> {
        self.set("setFileContent", content)
    }

    /// `getFileContentAsStream()`.
    pub fn get_file_content_as_stream(&self) -> Result<Value, Thrown> {
        self.call("getFileContentAsStream", &[])
    }

    /// `getFileContent()`: the rest of the stream.
    pub fn get_file_content(&self) -> Result<PhpString, Thrown> {
        ops::to_string(&self.call("getFileContent", &[])?)
    }
}
