//! The documents that a document refers to.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/ReferenceManyCollection.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::{ExceptionClass, NodeInterface};

use crate::class_utils::get_class;
use crate::document_manager_interface::DocumentManagerInterface;
use crate::exception::InvalidArgumentException;
use crate::persistent_collection::{Kind, PersistentCollection};
use crate::phpcr_exception::PHPCRException;

/// `Doctrine\ODM\PHPCR\ReferenceManyCollection`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\ReferenceManyCollection";

/// What the property of the references has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ReferenceType {
    /// `REFERENCE_TYPE_PATH`: the paths of the documents.
    Path,
    /// `REFERENCE_TYPE_UUID`: the UUIDs of the documents.
    #[default]
    Uuid,
}

/// `Doctrine\ODM\PHPCR\ReferenceManyCollection`: what a
/// [`PersistentCollection`] of references has more than the others.
#[derive(Debug, Clone)]
pub struct ReferenceManyCollection {
    property: String,
    pub(crate) referenced_nodes: Vec<String>,
    target_document: Option<String>,
    pub(crate) original_paths: Option<Vec<String>>,
    reference_type: ReferenceType,
}

impl ReferenceManyCollection {
    /// `new ReferenceManyCollection()`. `referenced_nodes` are the values of
    /// the PHPCR property `property`.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the class is a sort of PersistentCollection"
    )]
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        property: &str,
        referenced_nodes: Vec<String>,
        target_document: Option<&str>,
        locale: Option<&str>,
        reference_type: ReferenceType,
    ) -> Arc<PersistentCollection> {
        let kind = Kind::ReferenceMany(Self {
            property: property.to_owned(),
            referenced_nodes,
            target_document: target_document.map(str::to_owned),
            original_paths: None,
            reference_type,
        });
        PersistentCollection::of_kind(CLASS, dm, document, locale, kind)
    }

    /// `createFromCollection()`: from a collection or an array that the
    /// user put into the document.
    pub fn create_from_collection(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        property: &str,
        collection: &Value,
        target_document: Option<&str>,
        force_overwrite: bool,
    ) -> Arc<PersistentCollection> {
        let references = Self::new(
            dm,
            document,
            property,
            Vec::new(),
            target_document,
            None,
            ReferenceType::Uuid,
        );
        references.initialize_from_collection(collection, force_overwrite);
        references
    }
}

impl PersistentCollection {
    fn referenced(
        &self,
        kind: &ReferenceManyCollection,
    ) -> Result<Vec<Arc<dyn NodeInterface>>, Thrown> {
        let session = self.dm()?.get_phpcr_session();
        let nodes = match kind.reference_type {
            ReferenceType::Uuid => session.get_nodes_by_identifier(&kind.referenced_nodes)?,
            ReferenceType::Path => session.get_nodes(&kind.referenced_nodes)?,
        };
        nodes.map(|node| node.map(|(_, node)| node)).collect()
    }

    /// Reads the property of the references again.
    pub(crate) fn reload_references(&self) -> Result<(), Thrown> {
        let Kind::ReferenceMany(kind) = self.lock().kind.clone() else {
            return Ok(());
        };
        let read = || -> Result<Vec<String>, Thrown> {
            let node = self.dm()?.get_node_for_document(&self.document()?)?;
            let values = node.get_property(&kind.property)?.get_string()?.into_vec();
            Ok(values
                .iter()
                .map(|value| value.to_string_lossy().into_owned())
                .collect())
        };
        let referenced_nodes = match read() {
            Ok(referenced_nodes) => referenced_nodes,
            Err(error) if InvalidArgumentException::is_class_of(&error) => Vec::new(),
            Err(error) => return Err(error),
        };
        if let Kind::ReferenceMany(kind) = &mut self.lock().kind {
            kind.referenced_nodes = referenced_nodes;
        }
        Ok(())
    }

    pub(crate) fn load_references(
        &self,
        kind: &ReferenceManyCollection,
    ) -> Result<(PhpArray, Option<Vec<String>>), Thrown> {
        let nodes = self.referenced(kind)?;
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let locale = self.lock().locale.clone();
        uow.get_prefetch_helper()
            .prefetch(&dm, &nodes, locale.as_deref())?;
        let mut documents = Vec::new();
        let mut paths = Vec::new();
        for node in nodes {
            let proxy = uow.get_or_create_proxy_from_node(&node, locale.as_deref())?;
            if let Some(target) = &kind.target_document
                && !target.is_empty()
                && !proxy.instance_of(target.trim_start_matches('\\'))
            {
                return Err(PHPCRException::thrown(format!(
                    "Unexpected class for referenced document at '{}'. Expected '{target}' but got '{}'.",
                    node.get_path()?,
                    get_class(&proxy)
                )));
            }
            documents.push(Value::Object(proxy));
            paths.push(node.get_path()?);
        }
        Ok((PhpArray::list(documents), Some(paths)))
    }

    pub(crate) fn referenced_paths(
        &self,
        kind: &ReferenceManyCollection,
    ) -> Result<Vec<String>, Thrown> {
        match kind.reference_type {
            ReferenceType::Uuid => self
                .referenced(kind)?
                .iter()
                .map(|node| node.get_path())
                .collect(),
            ReferenceType::Path => Ok(kind.referenced_nodes.clone()),
        }
    }
}
