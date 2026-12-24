//! A query that gives documents or PHPCR nodes.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Query.php

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_collections::ArrayCollection;
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::query::{QueryInterface, QueryResultInterface};

use super::{NoResultException, QueryException};
use crate::document_manager_interface::DocumentManagerInterface;
use crate::object::key_text;

/// `Query::HYDRATE_DOCUMENT`: the results are documents.
pub const HYDRATE_DOCUMENT: i64 = 1;
/// `Query::HYDRATE_PHPCR`: the result is the one of PHPCR.
pub const HYDRATE_PHPCR: i64 = 2;

/// What [`Query::execute`] gives.
#[derive(Debug, Clone)]
pub enum QueryResult {
    /// The documents, by path (`HYDRATE_DOCUMENT`).
    Documents(ArrayCollection),
    /// The result of the PHPCR query (`HYDRATE_PHPCR`).
    Phpcr(Arc<dyn QueryResultInterface>),
}

impl QueryResult {
    /// The documents; `None` for a PHPCR result.
    pub fn into_documents(self) -> Option<ArrayCollection> {
        match self {
            Self::Documents(documents) => Some(documents),
            Self::Phpcr(_) => None,
        }
    }

    /// The PHPCR result; `None` for documents.
    pub fn into_phpcr(self) -> Option<Arc<dyn QueryResultInterface>> {
        match self {
            Self::Documents(_) => None,
            Self::Phpcr(result) => Some(result),
        }
    }
}

struct State {
    hydration_mode: i64,
    parameters: PhpArray,
    first_result: Option<i64>,
    max_results: Option<i64>,
    document_class: Option<String>,
}

/// `Doctrine\ODM\PHPCR\Query\Query`.
#[expect(clippy::struct_field_names, reason = "the name in PHP")]
pub struct Query {
    state: Mutex<State>,
    primary_alias: Option<String>,
    query: Arc<dyn QueryInterface>,
    dm: Arc<dyn DocumentManagerInterface>,
}

impl fmt::Debug for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Query")
            .field("primary_alias", &self.primary_alias)
            .finish_non_exhaustive()
    }
}

impl Query {
    /// `new Query($query, $dm, $primaryAlias)`.
    pub fn new(
        query: Arc<dyn QueryInterface>,
        dm: &Arc<dyn DocumentManagerInterface>,
        primary_alias: Option<&str>,
    ) -> Self {
        Self {
            state: Mutex::new(State {
                hydration_mode: HYDRATE_DOCUMENT,
                parameters: PhpArray::new(),
                first_result: None,
                max_results: None,
                document_class: None,
            }),
            primary_alias: primary_alias.map(str::to_owned),
            query,
            dm: Arc::clone(dm),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().ignore_poison()
    }

    /// Sets what the results are: one of the `HYDRATE_` constants.
    ///
    /// # Errors
    ///
    /// `QueryException` for another number.
    pub fn set_hydration_mode(&self, hydration_mode: i64) -> Result<&Self, Thrown> {
        if hydration_mode != HYDRATE_DOCUMENT && hydration_mode != HYDRATE_PHPCR {
            return Err(QueryException::hydration_mode_not_known(hydration_mode));
        }
        self.lock().hydration_mode = hydration_mode;
        Ok(self)
    }

    /// What the results are.
    pub fn get_hydration_mode(&self) -> i64 {
        self.lock().hydration_mode
    }

    /// The parameters by name.
    pub fn get_parameters(&self) -> PhpArray {
        self.lock().parameters.clone()
    }

    /// Replaces the parameters.
    pub fn set_parameters(&self, parameters: PhpArray) -> &Self {
        self.lock().parameters = parameters;
        self
    }

    /// Sets one parameter.
    pub fn set_parameter(&self, key: &str, value: impl Into<Value>) -> &Self {
        self.lock().parameters.insert(key, value.into());
        self
    }

    /// One parameter, `null` when it is not set.
    pub fn get_parameter(&self, key: &str) -> Value {
        self.lock()
            .parameters
            .get(&Key::from(key))
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// Sets the class of the documents. The ODM finds it out by default.
    pub fn set_document_class(&self, document_class: &str) -> &Self {
        self.lock().document_class = Some(document_class.to_owned());
        self
    }

    /// Runs the query. `parameters` replaces the parameters unless it is
    /// empty, and `hydration_mode` the hydration mode.
    pub fn execute(
        &self,
        parameters: Option<PhpArray>,
        hydration_mode: Option<i64>,
    ) -> Result<QueryResult, Thrown> {
        if let Some(parameters) = parameters.filter(|parameters| !parameters.is_empty()) {
            self.set_parameters(parameters);
        }
        if let Some(hydration_mode) = hydration_mode {
            self.set_hydration_mode(hydration_mode)?;
        }
        if let Some(max_results) = self.get_max_results() {
            self.query.set_limit(max_results)?;
        }
        if let Some(first_result) = self.get_first_result() {
            self.query.set_offset(first_result)?;
        }
        for (key, value) in self.get_parameters().iter() {
            self.query.bind_value(&key_text(key), value)?;
        }

        if self.get_hydration_mode() == HYDRATE_PHPCR {
            return Ok(QueryResult::Phpcr(self.query.execute()?));
        }
        let document_class = self.lock().document_class.clone();
        let documents = self.dm.get_documents_by_phpcr_query(
            &self.query,
            document_class.as_deref(),
            self.primary_alias.as_deref(),
        )?;
        let documents = documents
            .into_iter()
            .map(|(path, document)| (path, Value::Object(document)))
            .collect();
        Ok(QueryResult::Documents(ArrayCollection::new(documents)))
    }

    /// Runs the query with a hydration mode.
    pub fn get_result(&self, hydration_mode: i64) -> Result<QueryResult, Thrown> {
        self.execute(None, Some(hydration_mode))
    }

    /// Runs the query for the PHPCR result.
    pub fn get_phpcr_node_result(&self) -> Result<Arc<dyn QueryResultInterface>, Thrown> {
        self.set_hydration_mode(HYDRATE_PHPCR)?;
        match self.execute(None, None)? {
            QueryResult::Phpcr(result) => Ok(result),
            QueryResult::Documents(_) => Err(QueryException::hydration_mode_not_known(
                self.get_hydration_mode(),
            )),
        }
    }

    /// The only document that the query gives, if it gives one.
    ///
    /// # Errors
    ///
    /// `QueryException` for more than one, and PHP's `TypeError` for a
    /// PHPCR result, which PHP cannot count.
    pub fn get_one_or_null_result(
        &self,
        hydration_mode: Option<i64>,
    ) -> Result<Option<Object>, Thrown> {
        let QueryResult::Documents(mut documents) = self.execute(None, hydration_mode)? else {
            return Err(Thrown::new(
                "TypeError",
                "count(): Argument #1 ($value) must be of type Countable|array, a PHPCR query result given",
                0,
            ));
        };
        match documents.count() {
            0 => Ok(None),
            1 => Ok(documents.first().as_object().cloned()),
            _ => Err(QueryException::non_unique_result()),
        }
    }

    /// The only document that the query gives.
    ///
    /// # Errors
    ///
    /// `NoResultException` for none, `QueryException` for more than one.
    pub fn get_single_result(&self, hydration_mode: Option<i64>) -> Result<Object, Thrown> {
        self.get_one_or_null_result(hydration_mode)?
            .ok_or_else(NoResultException::new_thrown)
    }

    /// Sets the greatest number of results.
    pub fn set_max_results(&self, max_results: i64) -> &Self {
        self.lock().max_results = Some(max_results);
        self
    }

    /// The greatest number of results.
    pub fn get_max_results(&self) -> Option<i64> {
        self.lock().max_results
    }

    /// Sets how many results the query leaves out.
    pub fn set_first_result(&self, first_result: i64) -> &Self {
        self.lock().first_result = Some(first_result);
        self
    }

    /// How many results the query leaves out.
    pub fn get_first_result(&self) -> Option<i64> {
        self.lock().first_result
    }

    /// The text of the query.
    pub fn get_statement(&self) -> Result<String, Thrown> {
        self.query.get_statement()
    }

    /// The language of the query.
    pub fn get_language(&self) -> Result<String, Thrown> {
        self.query.get_language()
    }

    /// The PHPCR query.
    pub fn get_phpcr_query(&self) -> &Arc<dyn QueryInterface> {
        &self.query
    }
}
