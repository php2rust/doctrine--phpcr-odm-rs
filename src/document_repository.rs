//! Finds the documents of one class.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/DocumentRepository.php

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_persistence::ObjectRepository;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::query::QueryInterface;
use php2rs_phpcr_phpcr::query::qom::ConstraintInterface;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::JCR_OPERATOR_EQUAL_TO;

use crate::document_manager_interface::{DocumentManagerInterface, Documents, upgrade};
use crate::exception::InvalidArgumentException;
use crate::mapping::ClassMetadata;
use crate::object::key_text;
use crate::query::Query;
use crate::query::builder::{
    ConstraintMethods, OperandDynamicMethods, OperandMethods, OrderByMethods, QueryBuilder,
    SourceFactory,
};
use crate::repository::DocumentRepositoryInterface;

/// `Doctrine\ODM\PHPCR\DocumentRepository`.
pub const CLASS: &str = "Doctrine\\ODM\\PHPCR\\DocumentRepository";

/// `DocumentRepository::QUERY_REPLACE_WITH_FIELDNAMES`: `SELECT *` becomes
/// the list of the mapped fields.
pub const QUERY_REPLACE_WITH_FIELDNAMES: i64 = 1;

/// `Doctrine\ODM\PHPCR\DocumentRepository`.
#[derive(Clone)]
pub struct DocumentRepository {
    dm: Weak<dyn DocumentManagerInterface>,
    metadata: Arc<ClassMetadata>,
    class_name: String,
}

impl fmt::Debug for DocumentRepository {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentRepository")
            .field("class_name", &self.class_name)
            .finish_non_exhaustive()
    }
}

impl DocumentRepository {
    /// `new DocumentRepository($dm, $metadata)`.
    pub fn new(dm: &Arc<dyn DocumentManagerInterface>, metadata: &Arc<ClassMetadata>) -> Self {
        Self {
            dm: Arc::downgrade(dm),
            metadata: Arc::clone(metadata),
            class_name: metadata.info().name.clone(),
        }
    }

    /// The documents of the class with the paths or the UUIDs, by path.
    pub fn find_many(&self, ids: &[String]) -> Result<Documents, Thrown> {
        self.get_document_manager()?
            .find_many(Some(&self.class_name), ids)
    }

    /// Loads the document again.
    pub fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        self.get_document_manager()?.refresh(document)
    }

    /// `refreshDocumentForProxy()`: loads the document of a proxy.
    pub fn load_document_for_proxy(&self, document: &Object) -> Result<(), Thrown> {
        self.get_document_manager()?
            .get_unit_of_work()
            .refresh_document_for_proxy(&self.class_name, document)
    }

    /// The document manager.
    pub fn get_document_manager(&self) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
        upgrade(&self.dm)
    }

    /// The metadata of the class.
    pub const fn get_class_metadata(&self) -> &Arc<ClassMetadata> {
        &self.metadata
    }

    /// Quotes a value for an SQL2 statement.
    pub fn quote(&self, val: &Value, r#type: i64) -> Result<String, Thrown> {
        self.get_document_manager()?.quote(val, r#type)
    }

    /// Escapes the characters with a meaning in a full text search.
    pub fn escape_full_text(&self, string: &str) -> Result<String, Thrown> {
        Ok(self.get_document_manager()?.escape_full_text(string))
    }

    /// `createQuery()`: a query for the documents of the class. The
    /// selector of the statement must have the name `a`. `options` can be
    /// [`QUERY_REPLACE_WITH_FIELDNAMES`].
    pub fn create_query(
        &self,
        statement: &str,
        language: &str,
        options: i64,
    ) -> Result<Query, Thrown> {
        let dm = self.get_document_manager()?;
        let mut builder = dm.create_phpcr_query_builder()?;
        builder.set_from_query(statement, language)?;
        if options & QUERY_REPLACE_WITH_FIELDNAMES != 0 {
            let selects_all = match builder.get_columns() {
                [column] => {
                    column.get_column_name() == Some("*") && column.get_property_name().is_none()
                }
                _ => false,
            };
            if selects_all {
                builder.set_columns(Vec::new());
                for name in self.metadata.info().get_field_names() {
                    builder.add_select("a", &name, None)?;
                }
            }
        }
        let factory = Arc::clone(builder.get_qom_factory());
        let comparison: Arc<dyn ConstraintInterface> = factory.comparison(
            &(factory.property_value("a", "phpcr:class")? as _),
            JCR_OPERATOR_EQUAL_TO,
            &(factory.literal(&Value::from(self.class_name.as_str()))? as _),
        )?;
        builder.and_where(comparison)?;
        let query: Arc<dyn QueryInterface> = builder.get_query()?;
        Ok(Query::new(query, &dm, None))
    }

    /// `createQueryBuilder()`: a query builder whose source is the class,
    /// with the alias.
    pub fn create_query_builder(&self, alias: &str) -> Result<QueryBuilder, Thrown> {
        let builder = self.get_document_manager()?.create_query_builder()?;
        builder
            .from(Some(alias))?
            .document(&self.class_name, alias)?;
        Ok(builder)
    }

    /// `constraintField()`: `$alias.$field = $value`.
    pub fn constraint_field<W: ConstraintMethods>(
        &self,
        r#where: &W,
        field: &str,
        value: &Value,
        alias: &str,
    ) -> Result<(), Thrown> {
        let comparison = r#where.eq()?;
        if self.metadata.info().nodename.as_deref() == Some(field) {
            comparison.name(alias)?.literal(value.clone())?;
        } else {
            comparison
                .field(&format!("{alias}.{field}"))?
                .literal(value.clone())?;
        }
        Ok(())
    }

    fn constraint_criterion<W: ConstraintMethods>(
        &self,
        r#where: &W,
        field: &str,
        value: &Value,
    ) -> Result<(), Thrown> {
        let Value::Array(values) = value else {
            return self.constraint_field(r#where, field, value, "a");
        };
        let any = r#where.or_x()?;
        for value in values.values() {
            self.constraint_field(&any, field, value, "a")?;
        }
        Ok(())
    }

    /// `findBy()`: the documents by path.
    pub fn find_documents_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<PhpArray, Thrown> {
        let builder = self.create_query_builder("a")?;
        if let Some(limit) = limit.filter(|limit| *limit != 0) {
            builder.set_max_results(Some(limit));
        }
        if let Some(offset) = offset.filter(|offset| *offset != 0) {
            builder.set_first_result(offset);
        }

        let order_by_node = builder.order_by()?;
        for (field, order) in order_by.into_iter().flat_map(PhpArray::iter) {
            let order = ops::to_string(order)?.to_string_lossy().to_lowercase();
            let ordering = match order.as_str() {
                "asc" => order_by_node.asc()?,
                "desc" => order_by_node.desc()?,
                _ => {
                    return Err(InvalidArgumentException::thrown(format!(
                        "Invalid order specified by order, expected either \"asc\" or \"desc\", got \"{order}\""
                    )));
                }
            };
            ordering.field(&format!("a.{}", key_text(field)))?;
        }

        for (index, (field, value)) in criteria.iter().enumerate() {
            let field = key_text(field);
            if index == 0 {
                self.constraint_criterion(&builder.r#where()?, &field, value)?;
            } else {
                self.constraint_criterion(&builder.and_where()?, &field, value)?;
            }
        }

        let documents = builder.get_query()?.execute(None, None)?.into_documents();
        Ok(documents.map_or_default(|documents| documents.to_array()))
    }
}

impl ObjectRepository for DocumentRepository {
    fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
        let id = ops::to_string(id)?;
        self.get_document_manager()?
            .find_document(Some(&self.class_name), &id.to_string_lossy())
    }

    fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        self.find_by(&PhpArray::new(), None, None, None)
    }

    /// The documents without their paths:
    /// [`find_documents_by`](DocumentRepository::find_documents_by) has
    /// them.
    fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        Ok(self
            .find_documents_by(criteria, order_by, limit, offset)?
            .values()
            .filter_map(Value::as_object)
            .cloned()
            .collect())
    }

    fn find_one_by(&self, criteria: &PhpArray) -> Result<Option<Object>, Thrown> {
        Ok(self
            .find_by(criteria, None, Some(1), None)?
            .into_iter()
            .next())
    }

    fn get_class_name(&self) -> String {
        self.class_name.clone()
    }
}

impl DocumentRepositoryInterface for DocumentRepository {
    fn class(&self) -> String {
        CLASS.to_owned()
    }

    fn base(&self) -> Option<&DocumentRepository> {
        Some(self)
    }
}
