//! Loads the related nodes of many nodes in one call.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Helper/PrefetchHelper.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::NodeInterface;
use php2rs_phpcr_phpcr_utils::PathHelper;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;
use crate::mapping::class_metadata::MANY_TO_ONE;

fn is_set(text: &str) -> bool {
    !text.is_empty() && text != "0"
}

/// `Doctrine\ODM\PHPCR\Tools\Helper\PrefetchHelper`.
#[derive(Debug, Clone, Copy, Default)]
pub struct PrefetchHelper;

#[expect(
    clippy::unused_self,
    clippy::trivially_copy_pass_by_ref,
    reason = "the methods of an object in PHP"
)]
impl PrefetchHelper {
    /// `prefetch()`: loads the nodes that the documents of `nodes` need.
    /// `locale` is for the documents with the child translation strategy.
    pub fn prefetch(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        nodes: &[Arc<dyn NodeInterface>],
        locale: Option<&str>,
    ) -> Result<(), Thrown> {
        let Some(last) = nodes.last() else {
            return Ok(());
        };
        let mut locale = locale.map(str::to_owned);
        let mut uuids = Vec::new();
        let mut paths = Vec::new();
        let mapper = dm.get_configuration().get_document_class_mapper();
        for node in nodes {
            let class_name = mapper.get_class_name(dm, node, None)?;
            let class = dm.get_document_metadata(&class_name)?.info();
            if !locale.as_deref().is_some_and(is_set)
                && class.translator.as_deref().is_some_and(is_set)
            {
                locale = Some(dm.get_locale_chooser_strategy()?.get_locale());
            }
            uuids.extend(self.collect_prefetch_references(&class, node)?);
            paths.extend(self.collect_prefetch_hierarchy(&class, node, locale.as_deref())?);
        }
        if !uuids.is_empty() {
            drop(last.get_session()?.get_nodes_by_identifier(&uuids)?);
        }
        if !paths.is_empty() {
            drop(last.get_session()?.get_nodes(&paths)?);
        }
        Ok(())
    }

    /// `prefetchReferences()`: loads the nodes that the references to one
    /// document need.
    pub fn prefetch_references(
        &self,
        metadata: &ClassMetadataInfo,
        node: &Arc<dyn NodeInterface>,
    ) -> Result<(), Thrown> {
        let uuids = self.collect_prefetch_references(metadata, node)?;
        if !uuids.is_empty() {
            drop(node.get_session()?.get_nodes_by_identifier(&uuids)?);
        }
        Ok(())
    }

    /// `prefetchHierarchy()`: loads the parent and the mapped children.
    pub fn prefetch_hierarchy(
        &self,
        metadata: &ClassMetadataInfo,
        node: &Arc<dyn NodeInterface>,
        locale: Option<&str>,
    ) -> Result<(), Thrown> {
        let paths = self.collect_prefetch_hierarchy(metadata, node, locale)?;
        if !paths.is_empty() {
            drop(node.get_session()?.get_nodes(&paths)?);
        }
        Ok(())
    }

    /// `collectPrefetchReferences()`: the UUIDs of the references to one
    /// document.
    pub fn collect_prefetch_references(
        &self,
        metadata: &ClassMetadataInfo,
        node: &Arc<dyn NodeInterface>,
    ) -> Result<Vec<String>, Thrown> {
        let mut uuids = Vec::new();
        for field_name in &metadata.reference_mappings {
            let Some(mapping) = metadata.mappings.get(field_name) else {
                continue;
            };
            let property = mapping.property();
            if node.has_property(&property)?
                && mapping.is_association(MANY_TO_ONE)
                && mapping.text("strategy").as_deref() != Some("path")
            {
                let references = node.get_property(&property)?.get_string()?.into_vec();
                uuids.extend(
                    references
                        .iter()
                        .map(|uuid| uuid.to_string_lossy().into_owned()),
                );
            }
        }
        Ok(uuids)
    }

    /// `collectPrefetchHierarchy()`: the paths of the parent, the mapped
    /// children and the translation.
    pub fn collect_prefetch_hierarchy(
        &self,
        metadata: &ClassMetadataInfo,
        node: &Arc<dyn NodeInterface>,
        locale: Option<&str>,
    ) -> Result<Vec<String>, Thrown> {
        let mut paths = Vec::new();
        if metadata.parent_mapping.is_some() && node.get_depth()? > 0 {
            paths.push(PathHelper::get_parent_path(&node.get_path()?)?);
        }
        for field_name in &metadata.child_mappings {
            if let Some(mapping) = metadata.mappings.get(field_name) {
                paths.extend(PathHelper::absolutize_path(
                    &mapping.string("nodeName"),
                    &node.get_path()?,
                    false,
                    true,
                )?);
            }
        }
        if let Some(locale) = locale.filter(|locale| is_set(locale))
            && !paths.is_empty()
            && metadata.translator.as_deref() == Some("child")
        {
            paths.push(format!("{}/phpcr_locale:{locale}", node.get_path()?));
        }
        Ok(paths)
    }
}
