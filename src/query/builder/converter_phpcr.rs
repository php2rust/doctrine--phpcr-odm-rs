//! The converter that knows the metadata of the documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConverterPhpcr.php

use std::sync::{Arc, Mutex, Weak};

use indexmap::{IndexMap, IndexSet};
use php2rs_compatibility_tools::value::{Thrown, Value, ops};
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::JCR_OPERATOR_EQUAL_TO;
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, DynamicOperandInterface, QueryObjectModelFactoryInterface,
    SourceInterface, StaticOperandInterface,
};

use super::abstract_node::{
    AbstractNode, NT_FROM, NT_OPERAND_DYNAMIC, NT_ORDER_BY, NT_SELECT, NT_WHERE,
};
use super::converter_base::{ConverterBase, QueryParts, Walked};
use super::converter_interface::ConverterInterface;
use super::node_kind::NodeKind;
use super::{OperandDynamicField, OperandStaticLiteral, QueryBuilder, SourceDocument};
use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::exception::{InvalidArgumentException, RuntimeException};
use crate::mapping::ClassMetadataInfo;
use crate::query::Query;
use crate::translation::translation_strategy::TranslationStrategyInterface;

/// `Doctrine\ODM\PHPCR\Query\Builder\ConverterPhpcr`.
pub struct ConverterPhpcr {
    walker: Mutex<Walker>,
}

/// The state of the converter, which its walks change.
#[derive(Clone)]
struct Walker {
    dm: Weak<dyn DocumentManagerInterface>,
    qomf: Arc<dyn QueryObjectModelFactoryInterface>,
    parts: QueryParts,
    alias_metadata: IndexMap<String, Arc<ClassMetadataInfo>>,
    translator: IndexMap<String, Arc<dyn TranslationStrategyInterface>>,
    /// The aliases of the sources that need a constraint for their class.
    source_documents: IndexSet<String>,
    alias_with_translated_fields: IndexSet<String>,
    locale: Option<String>,
}

impl ConverterPhpcr {
    /// `new ConverterPhpcr($dm, $qomf)`.
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        qomf: Arc<dyn QueryObjectModelFactoryInterface>,
    ) -> Self {
        Self {
            walker: Mutex::new(Walker {
                dm: Arc::downgrade(dm),
                qomf,
                parts: QueryParts::default(),
                alias_metadata: IndexMap::new(),
                translator: IndexMap::new(),
                source_documents: IndexSet::new(),
                alias_with_translated_fields: IndexSet::new(),
                locale: None,
            }),
        }
    }

    /// `dispatch()`: walks one node.
    pub fn dispatch(&self, node: &AbstractNode) -> Result<Walked, Thrown> {
        self.walker.lock().ignore_poison().dispatch(node)
    }
}

impl ConverterInterface for ConverterPhpcr {
    fn get_query(&self, builder: &QueryBuilder) -> Result<Query, Thrown> {
        self.walker.lock().ignore_poison().get_query(builder)
    }

    fn clone_converter(&self) -> Arc<dyn ConverterInterface> {
        Arc::new(Self {
            walker: Mutex::new(self.walker.lock().ignore_poison().clone()),
        })
    }
}

impl Walker {
    /// The metadata of an alias that a field of the query names.
    fn metadata(&self, alias: &str, method: &str) -> Result<Arc<ClassMetadataInfo>, Thrown> {
        self.alias_metadata.get(alias).cloned().ok_or_else(|| {
            Thrown::new(
                "Error",
                format!("Call to a member function {method}() on null"),
                0,
            )
        })
    }

    fn get_query(&mut self, builder: &QueryBuilder) -> Result<Query, Thrown> {
        let dm = upgrade(&self.dm)?;
        self.alias_with_translated_fields.clear();
        self.locale = builder.get_locale();
        if self.locale.is_none() && dm.has_locale_chooser_strategy() {
            self.locale = Some(dm.get_locale_chooser_strategy()?.get_locale());
        }

        if builder.get_children_of_type(NT_FROM).is_empty() {
            return Err(RuntimeException::thrown("No From (source) node in query"));
        }
        for dispatch_type in [NT_FROM, NT_SELECT, NT_WHERE, NT_ORDER_BY] {
            self.dispatch_many(&builder.get_children_of_type(dispatch_type))?;
        }

        let primary_alias = builder.get_primary_alias();
        if self.source_documents.len() > 1 && primary_alias.is_none() {
            return Err(InvalidArgumentException::thrown(
                "You must specify a primary alias when selecting from multiple document sourcese.g. $qb->from('a') ...",
            ));
        }

        self.restrict_classes()?;

        for alias in self.alias_with_translated_fields.clone() {
            if let Some(translator) = self.translator.get(&alias)
                && let Some(from) = &mut self.parts.from
            {
                translator.alter_query_for_translation(
                    &*self.qomf,
                    from,
                    &mut self.parts.constraint,
                    &alias,
                    self.locale.as_deref().unwrap_or_default(),
                )?;
            }
        }

        let from = self
            .parts
            .from
            .as_ref()
            .ok_or_else(|| RuntimeException::thrown("No From (source) node in query"))?;
        let phpcr_query = self.qomf.create_query(
            from,
            self.parts.constraint.as_ref(),
            &self.parts.orderings,
            &self.parts.columns,
        )?;

        let query = Query::new(phpcr_query, &dm, primary_alias.as_deref());
        let first_result = builder.get_first_result();
        if first_result != 0 {
            query.set_first_result(first_result);
        }
        if let Some(max_results) = builder.get_max_results().filter(|max| *max != 0) {
            query.set_max_results(max_results);
        }
        Ok(query)
    }

    /// Adds a restriction of `phpcr:class` and `phpcr:classparents` for
    /// each document source.
    fn restrict_classes(&mut self) -> Result<(), Thrown> {
        for alias in &self.source_documents {
            let document_fqn = self.metadata(alias, "getName")?.name.clone();
            let has_class = |property: &str| -> Result<Arc<dyn ConstraintInterface>, Thrown> {
                let operand = self.qomf.property_value(alias, property)?;
                let literal = self.qomf.literal(&Value::from(document_fqn.as_str()))?;
                Ok(self
                    .qomf
                    .comparison(&(operand as _), JCR_OPERATOR_EQUAL_TO, &(literal as _))?)
            };
            let class_constraint: Arc<dyn ConstraintInterface> = self.qomf.or_constraint(
                &has_class("phpcr:class")?,
                &has_class("phpcr:classparents")?,
            )?;
            let constraint: Arc<dyn ConstraintInterface> = match &self.parts.constraint {
                Some(constraint) => self.qomf.and_constraint(constraint, &class_constraint)?,
                None => class_constraint,
            };
            self.parts.constraint = Some(constraint);
        }
        Ok(())
    }
}

impl ConverterBase for Walker {
    fn qomf(&self) -> Arc<dyn QueryObjectModelFactoryInterface> {
        Arc::clone(&self.qomf)
    }

    fn parts(&mut self) -> &mut QueryParts {
        &mut self.parts
    }

    fn validate_alias<'a>(&self, alias: &'a str) -> Result<&'a str, Thrown> {
        if self.alias_metadata.contains_key(alias) {
            return Ok(alias);
        }
        let known: Vec<&str> = self.alias_metadata.keys().map(String::as_str).collect();
        Err(InvalidArgumentException::thrown(format!(
            "Alias name \"{alias}\" is not known. The following aliases are valid: \"{}\"",
            known.join(", ")
        )))
    }

    fn get_phpcr_property(
        &mut self,
        original_alias: &str,
        odm_field: &str,
    ) -> Result<(String, String), Thrown> {
        self.validate_alias(original_alias)?;
        let metadata = self.metadata(original_alias, "hasField")?;
        let mapping = if metadata.has_field(odm_field) {
            metadata.get_field_mapping(odm_field)?
        } else if metadata.has_association(odm_field) {
            metadata.get_association(odm_field)?
        } else {
            return Err(Thrown::new(
                "Exception",
                format!(
                    "Could not find a mapped field or association named \"{odm_field}\" for alias \"{original_alias}\""
                ),
                0,
            ));
        };
        let property_name = mapping.property();
        let translator = self
            .translator
            .get(original_alias)
            .filter(|_| mapping.is_truthy("translated"));
        let Some(translator) = translator else {
            return Ok((original_alias.to_owned(), property_name));
        };
        let path = translator.get_translated_property_path(
            original_alias,
            &property_name,
            self.locale.as_deref().unwrap_or_default(),
        );
        self.alias_with_translated_fields
            .insert(original_alias.to_owned());
        Ok(path)
    }

    fn walk_source_document(
        &mut self,
        node: &SourceDocument,
    ) -> Result<Arc<dyn SourceInterface>, Thrown> {
        let alias = node.get_alias();
        let document_fqn = node.get_document_fqn();
        let dm = upgrade(&self.dm)?;
        let metadata = dm.get_document_metadata(document_fqn)?.info();
        if metadata.name.is_empty() {
            return Err(Thrown::new(
                "RuntimeException",
                format!("{document_fqn} is not a mapped document"),
                0,
            ));
        }
        self.alias_metadata
            .insert(alias.to_owned(), Arc::clone(&metadata));
        if self.locale.as_deref().is_some_and(is_filled)
            && let Some(translator) = metadata.translator.as_deref().filter(|key| is_filled(key))
        {
            let strategy = dm.get_translation_strategy(translator)?;
            self.translator.insert(alias.to_owned(), strategy);
        }

        // A document with a unique node type needs no constraint for its
        // class.
        if !metadata.has_unique_node_type() {
            self.source_documents.insert(alias.to_owned());
        }
        Ok(self.qomf.selector(alias, metadata.get_node_type())?)
    }

    fn walk_operand_dynamic_field(
        &mut self,
        node: &OperandDynamicField,
    ) -> Result<Arc<dyn DynamicOperandInterface>, Thrown> {
        let field = node.get_field();
        let metadata = self.metadata(node.get_alias(), "hasAssociation")?;
        if metadata.nodename.as_deref() == Some(field) {
            return Err(InvalidArgumentException::thrown(format!(
                "Cannot use nodename property \"{field}\" of class \"{}\" as a dynamic operand use \"localname()\" instead.",
                metadata.name
            )));
        }
        if metadata.has_association(field) {
            return Err(InvalidArgumentException::thrown(format!(
                "Cannot use association property \"{field}\" of class \"{}\" as a dynamic operand.",
                metadata.name
            )));
        }
        let (alias, property) = self.get_phpcr_property(node.get_alias(), field)?;
        Ok(self.qomf.property_value(&alias, &property)?)
    }

    /// Converts the value to the type of the field that the query compares
    /// it with.
    fn walk_operand_static_literal(
        &mut self,
        node: &AbstractNode,
        operand: &OperandStaticLiteral,
    ) -> Result<Arc<dyn StaticOperandInterface>, Thrown> {
        let mut value = operand.get_value().clone();
        if let Some(parent) = node.get_parent() {
            let field = parent.get_child_of_type(NT_OPERAND_DYNAMIC)?;
            if let NodeKind::OperandDynamicField(field) = field.kind() {
                let metadata = self.metadata(field.get_alias(), "getFieldMapping")?;
                let mapping = metadata.get_field_mapping(field.get_field())?;
                value = match mapping.string("type").as_str() {
                    "string" | "decimal" | "name" | "path" | "uri" | "uuid" => {
                        Value::String(ops::to_string(&value)?)
                    }
                    "long" => Value::Int(ops::to_int(&value)),
                    "boolean" => Value::Bool(value.is_truthy()),
                    _ => value,
                };
            }
        }
        Ok(self.qomf.literal(&value)?)
    }
}

/// Whether PHP takes the text for `true`.
fn is_filled(text: &str) -> bool {
    !text.is_empty() && text != "0"
}
