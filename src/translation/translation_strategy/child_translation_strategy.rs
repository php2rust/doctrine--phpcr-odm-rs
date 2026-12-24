//! Stores each translation in a child node, with the locale in its name.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/ChildTranslationStrategy.php

use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_JOIN_TYPE_RIGHT_OUTER, JCR_OPERATOR_EQUAL_TO,
};
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, QueryObjectModelFactoryInterface, SourceInterface,
};
use php2rs_phpcr_phpcr::{ExceptionClass, Filter, NamedIter, NodeInterface, SessionInterface};

use crate::document_manager_interface::DocumentManagerInterface;
use crate::mapping::ClassMetadataInfo;
use crate::phpcr_exception::PHPCRException;
use crate::translation::LOCALE_NAMESPACE;
use crate::translation::translation_strategy::{
    AttributeTranslationStrategy, TranslationNodesWarmer, TranslationStrategyInterface,
};

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\ChildTranslationStrategy`.
#[derive(Debug)]
pub struct ChildTranslationStrategy {
    parent: AttributeTranslationStrategy,
}

fn translation_name(locale: &str) -> String {
    format!("{LOCALE_NAMESPACE}:{locale}")
}

/// `getTranslationNode()` with `$create`.
fn translation_node(
    parent_node: &Arc<dyn NodeInterface>,
    locale: &str,
) -> Result<Arc<dyn NodeInterface>, Thrown> {
    let name = translation_name(locale);
    if parent_node.has_node(&name)? {
        parent_node.get_node(&name)
    } else {
        parent_node.add_node(&name, None)
    }
}

impl ChildTranslationStrategy {
    /// `ChildTranslationStrategy::NAME`.
    pub const NAME: &str = "child";

    /// `new ChildTranslationStrategy($dm)`.
    pub fn new(dm: Weak<dyn DocumentManagerInterface>) -> Self {
        Self {
            parent: AttributeTranslationStrategy::for_child(dm),
        }
    }

    /// `setPrefix()`.
    pub fn set_prefix(&self, prefix: &str) {
        self.parent.set_prefix(prefix);
    }

    /// `getTranslatedPropertyName()`: the name as it is.
    pub fn get_translated_property_name(&self, locale: &str, property_name: &str) -> String {
        self.parent
            .get_translated_property_name(locale, property_name)
    }
}

impl TranslationStrategyInterface for ChildTranslationStrategy {
    fn save_translation(
        &self,
        data: &PhpArray,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: Option<&str>,
    ) -> Result<(), Thrown> {
        let Some(name) = locale else {
            return Err(PHPCRException::thrown("locale may not be null"));
        };
        let translation_node = translation_node(node, name)?;
        self.parent
            .save_translation(data, &translation_node, metadata, locale)
    }

    fn load_translation(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<bool, Thrown> {
        let name = translation_name(locale);
        if !node.has_node(&name)? {
            return Ok(false);
        }
        self.parent
            .load_translation(document, &node.get_node(&name)?, metadata, locale)
    }

    fn remove_all_translations(
        &self,
        document: &Object,
        node: &Arc<dyn NodeInterface>,
        metadata: &ClassMetadataInfo,
    ) -> Result<(), Thrown> {
        for locale in self.get_locales_for(document, node, metadata)? {
            self.remove_translation(document, node, metadata, &locale)?;
        }
        Ok(())
    }

    fn remove_translation(
        &self,
        _document: &Object,
        node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
        locale: &str,
    ) -> Result<(), Thrown> {
        translation_node(node, locale)?.remove()
    }

    fn get_locales_for(
        &self,
        _document: &Object,
        node: &Arc<dyn NodeInterface>,
        _metadata: &ClassMetadataInfo,
    ) -> Result<Vec<String>, Thrown> {
        let filter = Filter::from(translation_name("*"));
        let mut locales = Vec::new();
        for translation in node.get_nodes(Some(&filter), None)? {
            let (name, _) = translation?;
            if let Some((prefix, locale)) = name.split_once(':')
                && !prefix.is_empty()
            {
                locales.push(locale.to_owned());
            }
        }
        Ok(locales)
    }

    fn get_translated_property_path(
        &self,
        alias: &str,
        property_name: &str,
        locale: &str,
    ) -> (String, String) {
        (
            format!("_{locale}_{alias}"),
            self.get_translated_property_name(locale, property_name),
        )
    }

    fn alter_query_for_translation(
        &self,
        qomf: &dyn QueryObjectModelFactoryInterface,
        selector: &mut Arc<dyn SourceInterface>,
        constraint: &mut Option<Arc<dyn ConstraintInterface>>,
        alias: &str,
        locale: &str,
    ) -> Result<(), Thrown> {
        let child_alias = format!("_{locale}_{alias}");

        *selector = qomf.join(
            selector,
            &(qomf.selector(&child_alias, "nt:base")? as _),
            JCR_JOIN_TYPE_RIGHT_OUTER,
            &(qomf.child_node_join_condition(&child_alias, alias)? as _),
        )?;

        let language_constraint: Arc<dyn ConstraintInterface> = qomf.comparison(
            &(qomf.node_name(&child_alias)? as _),
            JCR_OPERATOR_EQUAL_TO,
            &(qomf.literal(&Value::from(translation_name(locale)))? as _),
        )?;

        *constraint = Some(match constraint.take() {
            Some(constraint) => qomf.and_constraint(&constraint, &language_constraint)?,
            None => language_constraint,
        });
        Ok(())
    }

    fn as_nodes_warmer(&self) -> Option<&dyn TranslationNodesWarmer> {
        Some(self)
    }
}

impl TranslationNodesWarmer for ChildTranslationStrategy {
    fn get_translations_for_nodes(
        &self,
        nodes: &[Arc<dyn NodeInterface>],
        locales: &[String],
        session: &dyn SessionInterface,
    ) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown> {
        let mut absolute_paths = Vec::with_capacity(nodes.len() * locales.len());
        for locale in locales {
            for node in nodes {
                absolute_paths.push(format!("{}/{}", node.get_path()?, translation_name(locale)));
            }
        }
        session.get_nodes(&absolute_paths)
    }
}
