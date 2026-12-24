//! The class mapper that uses the property `phpcr:class` of a node.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/DocumentClassMapper.php

use std::borrow::Cow;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_phpcr_phpcr::{NodeInterface, PropertyType};

use crate::document;
use crate::document_class_mapper_interface::DocumentClassMapperInterface;
use crate::document_manager_interface::DocumentManagerInterface;
use crate::exception::ClassMismatchException;

/// `Doctrine\ODM\PHPCR\DocumentClassMapper`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentClassMapper;

/// Resolves a class name with an alias (`alias:Class`).
fn expand_class_name<'a>(
    dm: &Arc<dyn DocumentManagerInterface>,
    class_name: &'a str,
) -> Result<Cow<'a, str>, Thrown> {
    if class_name.contains(':') {
        let class = dm.get_document_metadata(class_name)?;
        return Ok(Cow::Owned(class.info().name.clone()));
    }
    Ok(Cow::Borrowed(class_name))
}

impl DocumentClassMapperInterface for DocumentClassMapper {
    fn get_class_name(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        node: &Arc<dyn NodeInterface>,
        class_name: Option<&str>,
    ) -> Result<String, Thrown> {
        let class_name = class_name
            .map(|class_name| expand_class_name(dm, class_name))
            .transpose()?
            .filter(|class_name| !class_name.is_empty());

        if node.has_property("phpcr:class")? {
            let node_class_name = node
                .get_property("phpcr:class")?
                .get_string()?
                .one()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if let Some(class_name) = class_name
                && node_class_name != *class_name
                && !is_subclass_of(&node_class_name, &class_name)
            {
                return Err(ClassMismatchException::incompatible_classes(
                    &node.get_path()?,
                    &node_class_name,
                    &class_name,
                ));
            }
            if !node_class_name.is_empty() {
                return Ok(node_class_name);
            }
            return Ok(document::GENERIC.to_owned());
        }

        // The default is the built-in generic document class.
        Ok(class_name.map_or_else(|| document::GENERIC.to_owned(), Cow::into_owned))
    }

    fn write_metadata(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        node: &Arc<dyn NodeInterface>,
        class_name: &str,
    ) -> Result<(), Thrown> {
        let class_name = expand_class_name(dm, class_name)?;
        if class_name == document::GENERIC {
            return Ok(());
        }
        node.set_property(
            "phpcr:class",
            &Value::from(&*class_name),
            Some(PropertyType::STRING),
        )?;
        let class = dm.get_document_metadata(&class_name)?.info();
        let parents: Vec<Value> = class
            .get_parent_classes()
            .iter()
            .map(|parent| Value::from(parent.as_str()))
            .collect();
        node.set_property(
            "phpcr:classparents",
            &Value::Array(PhpArray::list(parents)),
            Some(PropertyType::STRING),
        )?;
        Ok(())
    }

    fn validate_class_name(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        document: &Object,
        class_name: &str,
    ) -> Result<(), Thrown> {
        let class_name = expand_class_name(dm, class_name)?;
        if document.instance_of(&class_name) {
            return Ok(());
        }
        let id = dm
            .get_unit_of_work()
            .determine_document_id(document, None)?
            .unwrap_or_default();
        Err(ClassMismatchException::incompatible_classes(
            &id,
            document.class(),
            &class_name,
        ))
    }
}

/// `is_subclass_of($class, $parent)`.
fn is_subclass_of(class: &str, parent: &str) -> bool {
    !class.eq_ignore_ascii_case(parent) && php_reflection::is_a(class, parent)
}
