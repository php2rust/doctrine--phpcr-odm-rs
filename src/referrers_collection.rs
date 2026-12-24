//! The documents that refer to a document.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/ReferrersCollection.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::{NodeInterface, PropertyInterface};

use crate::document_manager_interface::DocumentManagerInterface;
use crate::persistent_collection::{Kind, PersistentCollection};

/// `Doctrine\ODM\PHPCR\ReferrersCollection`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\ReferrersCollection";

/// `Doctrine\ODM\PHPCR\ReferrersCollection`: what a
/// [`PersistentCollection`] of referrers has more than the others.
#[derive(Debug, Clone)]
pub struct ReferrersCollection {
    r#type: Option<String>,
    name: Option<String>,
    ref_class: Option<String>,
    pub(crate) original_paths: Option<Vec<String>>,
    immutable: bool,
}

impl ReferrersCollection {
    /// `new ReferrersCollection()`. `type` is `"weak"`, `"hard"` or `None`
    /// for both, `name` the PHPCR property of the reference, and
    /// `ref_class` the class of the referrers.
    #[expect(
        clippy::new_ret_no_self,
        reason = "the class is a sort of PersistentCollection"
    )]
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        r#type: Option<&str>,
        name: Option<&str>,
        locale: Option<&str>,
        ref_class: Option<&str>,
    ) -> Arc<PersistentCollection> {
        let kind = Kind::Referrers(Self {
            r#type: r#type.map(str::to_owned),
            name: name.map(str::to_owned),
            ref_class: ref_class.map(str::to_owned),
            original_paths: None,
            immutable: false,
        });
        PersistentCollection::of_kind(CLASS, dm, document, locale, kind)
    }

    pub(crate) fn immutable(
        class: &'static str,
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        r#type: Option<&str>,
        locale: Option<&str>,
    ) -> Arc<PersistentCollection> {
        let kind = Kind::Referrers(Self {
            r#type: r#type.map(str::to_owned),
            name: None,
            ref_class: None,
            original_paths: None,
            immutable: true,
        });
        PersistentCollection::of_kind(class, dm, document, locale, kind)
    }

    /// `createFromCollection()`: from a collection or an array that the
    /// user put into the document.
    pub fn create_from_collection(
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        collection: &Value,
        r#type: Option<&str>,
        name: Option<&str>,
        ref_class: Option<&str>,
        force_overwrite: bool,
    ) -> Arc<PersistentCollection> {
        let referrers = Self::new(dm, document, r#type, name, None, ref_class);
        referrers.initialize_from_collection(collection, force_overwrite);
        referrers
    }

    pub(crate) const fn is_immutable(&self) -> bool {
        self.immutable
    }
}

impl PersistentCollection {
    /// `getReferrerProperties()`.
    fn referrer_properties(
        &self,
        kind: &ReferrersCollection,
    ) -> Result<Vec<Arc<dyn PropertyInterface>>, Thrown> {
        let dm = self.dm()?;
        let path = dm.get_unit_of_work().get_document_id(&self.document()?)?;
        let node = dm.get_phpcr_session().get_node(&path, -1)?;
        let name = kind.name.as_deref();
        let mut properties = Vec::new();
        if kind.r#type.as_deref() != Some("weak") {
            for property in node.get_references(name)? {
                properties.push(property?.1);
            }
        }
        if kind.r#type.as_deref() != Some("hard") {
            for property in node.get_weak_references(name)? {
                properties.push(property?.1);
            }
        }
        Ok(properties)
    }

    pub(crate) fn load_referrers(
        &self,
        kind: &ReferrersCollection,
    ) -> Result<(PhpArray, Option<Vec<String>>), Thrown> {
        let dm = self.dm()?;
        let uow = dm.get_unit_of_work();
        let nodes: Vec<Arc<dyn NodeInterface>> = self
            .referrer_properties(kind)?
            .iter()
            .map(|property| property.get_parent())
            .collect::<Result<_, _>>()?;
        let locale = self.effective_locale()?;
        uow.get_prefetch_helper()
            .prefetch(&dm, &nodes, locale.as_deref())?;
        let mut documents = Vec::new();
        let mut paths = Vec::new();
        for node in nodes {
            let document = uow.get_or_create_proxy_from_node(&node, locale.as_deref())?;
            let is_wanted = kind
                .ref_class
                .as_ref()
                .is_none_or(|class| class.is_empty() || document.instance_of(class));
            if is_wanted {
                documents.push(Value::Object(document));
                paths.push(node.get_path()?);
            }
        }
        Ok((PhpArray::list(documents), Some(paths)))
    }

    /// The paths of the properties: upstream does not use those of the
    /// documents here.
    pub(crate) fn referrer_paths(&self, kind: &ReferrersCollection) -> Result<Vec<String>, Thrown> {
        self.referrer_properties(kind)?
            .iter()
            .map(|property| property.get_path())
            .collect()
    }
}
