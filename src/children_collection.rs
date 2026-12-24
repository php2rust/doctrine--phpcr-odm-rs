//! The children of a document.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/ChildrenCollection.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::{Filter, NodeInterface};
use php2rs_phpcr_phpcr_utils::PathHelper;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::persistent_collection::{Initialized, Kind, PersistentCollection};
use crate::unit_of_work::DocumentState;

/// `Doctrine\ODM\PHPCR\ChildrenCollection`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\ChildrenCollection";

/// `Doctrine\ODM\PHPCR\ChildrenCollection`: what a [`PersistentCollection`]
/// of children has more than the others.
#[derive(Debug, Clone)]
pub struct ChildrenCollection {
    filter: Option<Filter>,
    fetch_depth: i64,
    /// `$originalNodeNames`: strings, or keys of the first collection.
    original_node_names: Option<PhpArray>,
    node: Option<Arc<dyn NodeInterface>>,
    /// Children have no `$original…Paths`.
    pub(crate) no_paths: Option<Vec<String>>,
}

impl ChildrenCollection {
    /// `new ChildrenCollection()`. `fetch_depth` is -1 for the default of
    /// the session.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the class is a sort of PersistentCollection"
    )]
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        filter: Option<Filter>,
        fetch_depth: i64,
        locale: Option<&str>,
    ) -> Arc<PersistentCollection> {
        let kind = Kind::Children(Self {
            filter,
            fetch_depth,
            original_node_names: None,
            node: None,
            no_paths: None,
        });
        PersistentCollection::of_kind(CLASS, dm, document, locale, kind)
    }

    /// `createFromCollection()`: from a collection or an array that the
    /// user put into the document.
    pub fn create_from_collection(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        collection: &Value,
        filter: Option<Filter>,
        fetch_depth: i64,
        force_overwrite: bool,
    ) -> Arc<PersistentCollection> {
        let children = Self::new(dm, document, filter, fetch_depth, None);
        children.initialize_from_collection(collection, force_overwrite);
        children
    }
}

impl PersistentCollection {
    fn children(&self, method: &str) -> Result<ChildrenCollection, Thrown> {
        match &self.lock().kind {
            Kind::Children(kind) => Ok(kind.clone()),
            _ => Err(self.no_method(method)),
        }
    }

    fn change_children(&self, change: impl FnOnce(&mut ChildrenCollection)) {
        if let Kind::Children(kind) = &mut self.lock().kind {
            change(kind);
        }
    }

    /// `getNode()`: the node of the document.
    fn parent_node(&self, fetch_depth: i64) -> Result<Arc<dyn NodeInterface>, Thrown> {
        if let Some(node) = self.children("getNode")?.node {
            return Ok(node);
        }
        let dm = self.dm()?;
        let path = dm.get_unit_of_work().get_document_id(&self.document()?)?;
        let node = dm.get_phpcr_session().get_node(&path, fetch_depth)?;
        self.change_children(|kind| kind.node = Some(Arc::clone(&node)));
        Ok(node)
    }

    /// `getChildren()`: the documents of the nodes, by name.
    fn child_documents(&self, child_nodes: &[Arc<dyn NodeInterface>]) -> Result<PhpArray, Thrown> {
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let locale = self.effective_locale()?;
        uow.get_prefetch_helper()
            .prefetch(&dm, child_nodes, locale.as_deref())?;
        let mut documents = PhpArray::new();
        for node in child_nodes {
            let document = uow.get_or_create_proxy_from_node(node, locale.as_deref())?;
            documents.insert(node.get_name()?, Value::Object(document));
        }
        Ok(documents)
    }

    pub(crate) fn load_children(&self, kind: &ChildrenCollection) -> Result<PhpArray, Thrown> {
        self.get_original_node_names()?;
        let fetch_depth = if kind.fetch_depth > 0 {
            kind.fetch_depth + 1
        } else {
            -1
        };
        let nodes = self
            .parent_node(fetch_depth)?
            .get_nodes(kind.filter.as_ref(), None)?
            .map(|node| node.map(|(_, node)| node))
            .collect::<Result<Vec<_>, _>>()?;
        self.child_documents(&nodes)
    }

    /// `contains()` without a load of the children.
    pub(crate) fn contains_child(&self, document: &Object) -> Result<bool, Thrown> {
        let uow = self.dm()?.get_unit_of_work();
        match uow.get_document_state(document)? {
            DocumentState::New => return Ok(false),
            DocumentState::Managed if uow.is_scheduled_for_insert(document) => return Ok(false),
            _ => {}
        }
        let document_id = uow.get_document_id(document)?;
        let parent_id = uow.get_document_id(&self.document()?)?;
        if PathHelper::get_parent_path(&document_id)? != PathHelper::get_parent_path(&parent_id)? {
            return Ok(false);
        }
        let name = Value::from(PathHelper::get_node_name(&document_id)?);
        Ok(self
            .get_original_node_names()?
            .values()
            .any(|known| known.identical(&name)))
    }

    /// `slice()` with a load of only that part.
    pub(crate) fn slice_children(
        &self,
        offset: i64,
        length: Option<i64>,
    ) -> Result<PhpArray, Thrown> {
        let names = self.get_original_node_names()?.slice(offset, length, false);
        let fetch_depth = self.children("slice")?.fetch_depth;
        let parent_path = self.parent_node(fetch_depth)?.get_path()?;
        let paths: Vec<String> = names
            .values()
            .filter_map(Value::to_php_string)
            .map(|name| format!("{parent_path}/{}", name.to_string_lossy()))
            .collect();
        let nodes = self
            .dm()?
            .get_phpcr_session()
            .get_nodes(&paths)?
            .map(|node| node.map(|(_, node)| node))
            .collect::<Result<Vec<_>, _>>()?;
        self.child_documents(&nodes)
    }

    /// `sliceByChildName()`: `length` children from the one with the name.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a collection that is not of children.
    pub fn slice_by_child_name(
        &self,
        first_child: &str,
        length: Option<i64>,
    ) -> Result<PhpArray, Thrown> {
        self.children("sliceByChildName")?;
        let names = if self.is_initialized() {
            self.unwrap().read(|collection| collection.get_keys())?
        } else {
            self.get_original_node_names()?
        };
        let first_child = Value::from(first_child);
        names
            .iter()
            .find(|(_, name)| name.identical(&first_child))
            .and_then(|(offset, _)| offset.as_int())
            .map_or_else(|| Ok(PhpArray::new()), |offset| self.slice(offset, length))
    }

    /// `getOriginalNodeNames()`: the names of the children in the database.
    ///
    /// # Errors
    ///
    /// PHP's `Error` for a collection that is not of children.
    pub fn get_original_node_names(&self) -> Result<PhpArray, Thrown> {
        let kind = self.children("getOriginalNodeNames")?;
        if let Some(names) = kind.original_node_names {
            return Ok(names);
        }
        let names = if self.initialized() == Initialized::FromCollection {
            self.unwrap().read(|collection| collection.get_keys())?
        } else {
            let names = self
                .parent_node(kind.fetch_depth)?
                .get_node_names(kind.filter.as_ref(), None)?
                .map(|name| name.map(Value::from))
                .collect::<Result<Vec<_>, _>>()?;
            PhpArray::list(names)
        };
        self.change_children(|kind| kind.original_node_names = Some(names.clone()));
        Ok(names)
    }

    pub(crate) fn take_children_snapshot(&self) -> Result<(), Thrown> {
        if self.children("takeSnapshot")?.original_node_names.is_none() {
            return Ok(());
        }
        let names = self
            .is_initialized()
            .then(|| self.unwrap().read(|collection| collection.get_keys()))
            .transpose()?;
        self.change_children(|kind| kind.original_node_names = names);
        Ok(())
    }
}
