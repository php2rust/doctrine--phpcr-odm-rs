//! Makes and restores versions of documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/UnitOfWork.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::version::{
    VersionHistoryInterface, VersionInterface, VersionManagerInterface, VersionSelector,
};
use php2rs_phpcr_phpcr::{
    ExceptionClass, ItemNotFoundException, RepositoryException,
    UnsupportedRepositoryOperationException,
};

use super::{Hints, UnitOfWork, oid};
use crate::exception::InvalidArgumentException;

type HistoryAndVersion = (Arc<dyn VersionHistoryInterface>, Arc<dyn VersionInterface>);

impl UnitOfWork {
    fn version_manager(&self) -> Result<Arc<dyn VersionManagerInterface>, Thrown> {
        self.session.get_workspace()?.get_version_manager()
    }

    /// `findVersionByName()`: a version of the document with the path or
    /// the UUID. `None` when there is no document.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when the document has no versions, or not
    /// this one.
    pub fn find_version_by_name(
        &self,
        class_name: Option<&str>,
        id: &str,
        version_name: &str,
    ) -> Result<Option<Object>, Thrown> {
        let history = match self.version_manager()?.get_version_history(id) {
            Ok(history) => history,
            Err(error) if ItemNotFoundException::is_class_of(&error) => return Ok(None),
            Err(error) if UnsupportedRepositoryOperationException::is_class_of(&error) => {
                return Err(InvalidArgumentException::thrown_from(
                    format!("Document with id {id} is not versionable"),
                    error.code,
                    Some(error),
                ));
            }
            Err(error) => return Err(error),
        };
        let frozen = history
            .get_version(version_name)
            .and_then(|version| Ok((version.get_frozen_node()?, version)));
        let (node, version) = match frozen {
            Ok(frozen) => frozen,
            Err(error) if RepositoryException::is_class_of(&error) => {
                return Err(InvalidArgumentException::thrown_from(
                    format!("No version {version_name} on document {id}"),
                    error.code,
                    Some(error),
                ));
            }
            Err(error) => return Err(error),
        };
        let hints = Hints {
            version_name: Some(version_name.to_owned()),
            ignore_hard_reference_not_found: true,
            ..Hints::default()
        };
        let Some(document) = self.get_or_create_document(class_name, &node, &hints)? else {
            return Ok(None);
        };
        let _old = self.with(|state| {
            let id = oid(&document);
            (
                state.document_history.insert(id, history),
                state.document_version.insert(id, Arc::clone(&version)),
            )
        });
        let metadata = self.metadata_of(&document)?;
        if let Some(field_name) = &metadata.version_name_field {
            metadata.set_field_value(&document, field_name, version_name)?;
        }
        if let Some(field_name) = &metadata.version_created_field {
            metadata.set_field_value(&document, field_name, version.get_created()?)?;
        }
        Ok(Some(document))
    }

    /// `checkin()`: makes a version of the document, which is read-only
    /// then.
    pub fn checkin(&self, document: &Object) -> Result<(), Thrown> {
        let path = self.get_versioned_node_path(document)?;
        self.version_manager()?.checkin(&path).map(drop)
    }

    /// `checkout()`: makes the document writable.
    pub fn checkout(&self, document: &Object) -> Result<(), Thrown> {
        let path = self.get_versioned_node_path(document)?;
        self.version_manager()?.checkout(&path)
    }

    /// `checkpoint()`: makes a version of the document, which stays
    /// writable.
    pub fn checkpoint(&self, document: &Object) -> Result<(), Thrown> {
        let path = self.get_versioned_node_path(document)?;
        self.version_manager()?.checkpoint(&path).map(drop)
    }

    /// `getAllLinearVersions()`: `name`, `labels` and `created` of each
    /// version, by name. Upstream does not use the limit.
    pub fn get_all_linear_versions(
        &self,
        document: &Object,
        _limit: i64,
    ) -> Result<PhpArray, Thrown> {
        let path = self.get_document_id(document)?;
        let metadata = self.metadata_of(document)?;
        if metadata.versionable.as_deref().is_none_or(str::is_empty) {
            return Err(InvalidArgumentException::thrown(format!(
                "The document of type '{}' is not versionable",
                metadata.name
            )));
        }
        let versions = self
            .version_manager()?
            .get_version_history(&path)?
            .get_all_linear_versions()?;
        let mut result = PhpArray::new();
        for version in versions {
            let (_, version) = version?;
            let name = version.get_name()?;
            let data: PhpArray = [
                ("name", Value::from(name.as_str())),
                ("labels", Value::Array(PhpArray::new())),
                ("created", version.get_created()?),
            ]
            .into_iter()
            .collect();
            result.insert(name, Value::Array(data));
        }
        Ok(result)
    }

    /// The history and the version of a document that
    /// [`find_version_by_name`](Self::find_version_by_name) gave.
    fn version_of(&self, document: &Object) -> Result<HistoryAndVersion, Thrown> {
        let id = oid(document);
        self.with(|state| {
            Some((
                Arc::clone(state.document_history.get(&id)?),
                Arc::clone(state.document_version.get(&id)?),
            ))
        })
        .ok_or_else(|| {
            Thrown::new(
                "Error",
                "Call to a member function getVersionableIdentifier() on null",
                0,
            )
        })
    }

    /// `restoreVersion()`: makes a version the current state of its
    /// document.
    pub fn restore_version(
        &self,
        document_version: &Object,
        remove_existing: bool,
    ) -> Result<(), Thrown> {
        let (history, version) = self.version_of(document_version)?;
        let dm = self.dm()?;
        let document = dm.find_document(None, &history.get_versionable_identifier()?)?;
        self.version_manager()?.restore(
            remove_existing,
            &VersionSelector::Version(version),
            None,
        )?;
        let document = document.ok_or_else(|| {
            Thrown::new(
                "TypeError",
                "refresh(): Argument #1 ($document) must be of type object, null given",
                0,
            )
        })?;
        dm.refresh(&document)
    }

    /// `removeVersion()`: removes a version from the history.
    pub fn remove_version(&self, document_version: &Object) -> Result<(), Thrown> {
        let (history, version) = self.version_of(document_version)?;
        history.remove_version(&version.get_name()?)?;
        let _old = self.with(|state| {
            let id = oid(document_version);
            (
                state.document_version.remove(&id),
                state.document_history.remove(&id),
            )
        });
        Ok(())
    }

    /// `getVersionedNodePath()`: the path of a document that can have
    /// versions. Its node gets the mixin for them.
    fn get_versioned_node_path(&self, document: &Object) -> Result<String, Thrown> {
        let path = self.get_document_id(document)?;
        let metadata = self.metadata_of(document)?;
        let mixin = match metadata.versionable.as_deref() {
            None | Some("") => {
                return Err(InvalidArgumentException::thrown(format!(
                    "The document at path '{path}' is not versionable"
                )));
            }
            Some("simple") => "mix:simpleVersionable",
            Some(_) => "mix:versionable",
        };
        let node = self.session.get_node(&path, -1)?;
        if !node.is_node_type(mixin)? {
            node.add_mixin(mixin)?;
        }
        Ok(path)
    }
}
