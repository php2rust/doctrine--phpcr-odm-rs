//! The root of the tree: a query for documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/QueryBuilder.php

use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard};

use php2rs_compatibility_tools::value::{PhpString, Thrown};
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_JOIN_TYPE_INNER, JCR_JOIN_TYPE_LEFT_OUTER, JCR_JOIN_TYPE_RIGHT_OUTER,
};

use super::abstract_node::NT_FROM;
use super::converter_interface::ConverterInterface;
use super::node_kind::NodeKind;
use super::query_node::QueryNode;
use super::source_factory::SourceFactory;
use super::{
    AbstractNode, From, OrderBy, OrderByAdd, Select, SelectAdd, SourceJoin, Where, WhereAnd,
    WhereOr,
};
use crate::exception::RuntimeException;
use crate::query::Query;

#[derive(Clone, Default)]
struct State {
    converter: Option<Arc<dyn ConverterInterface>>,
    first_result: i64,
    max_results: Option<i64>,
    locale: Option<String>,
    primary_alias: Option<String>,
}

/// The properties of a query builder.
#[derive(Default)]
pub struct BuilderState(Mutex<State>);

impl fmt::Debug for BuilderState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuilderState").finish_non_exhaustive()
    }
}

/// `Doctrine\ODM\PHPCR\Query\Builder\QueryBuilder`.
#[derive(Debug, Clone)]
pub struct QueryBuilder {
    node: AbstractNode,
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for QueryBuilder {
    type Target = AbstractNode;

    fn deref(&self) -> &AbstractNode {
        &self.node
    }
}

impl QueryNode for QueryBuilder {
    fn from_node(node: AbstractNode) -> Self {
        Self { node }
    }

    fn node(&self) -> &AbstractNode {
        &self.node
    }
}

impl QueryBuilder {
    /// `new QueryBuilder()`.
    pub fn new() -> Self {
        Self {
            node: AbstractNode::new(None, NodeKind::QueryBuilder(BuilderState::default())),
        }
    }

    /// `clone $queryBuilder`: the clone has the same child nodes, its own
    /// options and a clone of the converter. (`clone()` of this type is a
    /// second handle of the same builder.)
    #[must_use]
    pub fn duplicate(&self) -> Self {
        let mut state = self.with_state(|state| state.clone());
        state.converter = state.converter.map(|converter| converter.clone_converter());
        let state = BuilderState(Mutex::new(state));
        Self {
            node: self.node.cloned(NodeKind::QueryBuilder(state)),
        }
    }

    fn with_state<R>(&self, action: impl FnOnce(&mut State) -> R) -> R {
        if let NodeKind::QueryBuilder(BuilderState(state)) = self.kind() {
            let mut state: MutexGuard<'_, State> = state.lock().ignore_poison();
            action(&mut state)
        } else {
            action(&mut State::default())
        }
    }

    /// `getLocale()`: the locale of the translated fields.
    pub fn get_locale(&self) -> Option<String> {
        self.with_state(|state| state.locale.clone())
    }

    /// `setLocale()`: `None` for the current locale.
    pub fn set_locale(&self, locale: Option<&str>) -> &Self {
        self.with_state(|state| state.locale = locale.map(str::to_owned));
        self
    }

    /// `getQuery()`.
    ///
    /// # Errors
    ///
    /// `RuntimeException` without a converter or a source, and what the
    /// converter throws.
    pub fn get_query(&self) -> Result<Query, Thrown> {
        self.get_converter()?.get_query(self)
    }

    /// `setConverter()`.
    pub fn set_converter(&self, converter: Arc<dyn ConverterInterface>) {
        self.with_state(|state| state.converter = Some(converter));
    }

    fn get_converter(&self) -> Result<Arc<dyn ConverterInterface>, Thrown> {
        self.with_state(|state| state.converter.clone())
            .ok_or_else(|| {
                RuntimeException::thrown("No query converter has been set on Builder node.")
            })
    }

    fn put_as<N: QueryNode>(&self, kind: NodeKind) -> Result<N, Thrown> {
        self.node.put(kind).map(N::from_node)
    }

    fn append_as<N: QueryNode>(&self, kind: NodeKind) -> Result<N, Thrown> {
        self.node.append(kind).map(N::from_node)
    }

    /// `where()`: replaces the constraints.
    pub fn r#where(&self) -> Result<Where<Self>, Thrown> {
        self.put_as(NodeKind::Where)
    }

    /// `andWhere()`: adds a constraint with AND.
    pub fn and_where(&self) -> Result<WhereAnd<Self>, Thrown> {
        self.append_as(NodeKind::WhereAnd)
    }

    /// `orWhere()`: adds a constraint with OR.
    pub fn or_where(&self) -> Result<WhereOr<Self>, Thrown> {
        self.append_as(NodeKind::WhereOr)
    }

    /// `from()`: replaces the source. `primary_alias` is the alias of the
    /// documents that the query gives.
    pub fn from(&self, primary_alias: Option<&str>) -> Result<From<Self>, Thrown> {
        self.with_state(|state| state.primary_alias = primary_alias.map(str::to_owned));
        self.put_as(NodeKind::From)
    }

    /// `fromDocument()`: the documents of one class.
    #[expect(clippy::wrong_self_convention, reason = "the name in PHP")]
    pub fn from_document(&self, document_fqn: &str, primary_alias: &str) -> Result<Self, Thrown> {
        self.with_state(|state| state.primary_alias = Some(primary_alias.to_owned()));
        let from = From::new(self);
        from.document(document_fqn, primary_alias)?;
        self.set_child(&from)?;
        from.end()
    }

    fn add_join(&self, join_type: &str) -> Result<SourceJoin<Self>, Thrown> {
        let from = self.get_child_of_type(NT_FROM)?;
        let current_source = from.get_child()?;
        let source = SourceJoin::new(self, join_type);
        source.left()?.add_child(&current_source)?;
        from.set_child(&source)?;
        Ok(source)
    }

    /// `addJoinLeftOuter()`: joins the source with a second one.
    pub fn add_join_left_outer(&self) -> Result<SourceJoin<Self>, Thrown> {
        self.add_join(JCR_JOIN_TYPE_LEFT_OUTER)
    }

    /// `addJoinRightOuter()`: joins the source with a second one.
    pub fn add_join_right_outer(&self) -> Result<SourceJoin<Self>, Thrown> {
        self.add_join(JCR_JOIN_TYPE_RIGHT_OUTER)
    }

    /// `addJoinInner()`: joins the source with a second one.
    pub fn add_join_inner(&self) -> Result<SourceJoin<Self>, Thrown> {
        self.add_join(JCR_JOIN_TYPE_INNER)
    }

    /// `select()`: replaces the selected fields.
    pub fn select(&self) -> Result<Select<Self>, Thrown> {
        self.put_as(NodeKind::Select)
    }

    /// `addSelect()`: upstream replaces the selected fields here too.
    pub fn add_select(&self) -> Result<SelectAdd<Self>, Thrown> {
        self.put_as(NodeKind::SelectAdd)
    }

    /// `orderBy()`: replaces the orders.
    pub fn order_by(&self) -> Result<OrderBy<Self>, Thrown> {
        self.put_as(NodeKind::OrderBy)
    }

    /// `addOrderBy()`: adds orders.
    pub fn add_order_by(&self) -> Result<OrderByAdd<Self>, Thrown> {
        self.append_as(NodeKind::OrderByAdd)
    }

    /// `getFirstResult()`: the number of results to leave out.
    pub fn get_first_result(&self) -> i64 {
        self.with_state(|state| state.first_result)
    }

    /// `setFirstResult()`.
    pub fn set_first_result(&self, first_result: i64) {
        self.with_state(|state| state.first_result = first_result);
    }

    /// `getMaxResults()`: the greatest number of results.
    pub fn get_max_results(&self) -> Option<i64> {
        self.with_state(|state| state.max_results)
    }

    /// `setMaxResults()`: `None` for no limit.
    pub fn set_max_results(&self, max_results: Option<i64>) {
        self.with_state(|state| state.max_results = max_results);
    }

    /// `__toString()`: the statement of the query.
    pub fn to_php_string(&self) -> Result<PhpString, Thrown> {
        self.get_query()?.get_statement().map(PhpString::from)
    }

    /// `getPrimaryAlias()`.
    pub fn get_primary_alias(&self) -> Option<String> {
        self.with_state(|state| state.primary_alias.clone())
    }
}
