//! The classes of the nodes.
//!
//! Upstream: none

use std::borrow::Cow;

use super::abstract_node::{
    NT_BUILDER, NT_CONSTRAINT, NT_CONSTRAINT_FACTORY, NT_FROM, NT_OPERAND_DYNAMIC,
    NT_OPERAND_DYNAMIC_FACTORY, NT_OPERAND_FACTORY, NT_OPERAND_STATIC, NT_ORDER_BY, NT_ORDERING,
    NT_PROPERTY, NT_SELECT, NT_SOURCE, NT_SOURCE_JOIN_CONDITION, NT_SOURCE_JOIN_CONDITION_FACTORY,
    NT_SOURCE_JOIN_LEFT, NT_SOURCE_JOIN_RIGHT, NT_WHERE,
};
use super::query_builder::BuilderState;
use super::{
    ConstraintChild, ConstraintDescendant, ConstraintFieldIsset, ConstraintFullTextSearch,
    ConstraintSame, Field, OperandDynamicField, OperandDynamicFullTextSearchScore,
    OperandDynamicLength, OperandDynamicLocalName, OperandDynamicName, OperandStaticLiteral,
    OperandStaticParameter, SourceDocument, SourceJoinConditionChildDocument,
    SourceJoinConditionDescendant, SourceJoinConditionEqui, SourceJoinConditionSameDocument,
};

/// The least and the greatest number of children (`None`: no limit).
pub type Cardinality = (Option<usize>, Option<usize>);

/// The types of the children of a node, in the order of upstream.
pub type CardinalityMap = Vec<(Cow<'static, str>, Cardinality)>;

/// A node class that is not upstream's.
#[derive(Debug, Clone)]
pub struct CustomNode {
    /// `getName()`.
    pub name: String,
    /// `getNodeType()`.
    pub node_type: String,
    /// `getCardinalityMap()`.
    pub cardinality_map: CardinalityMap,
    /// Whether the class extends `AbstractLeafNode`.
    pub is_leaf: bool,
}

/// The class of a node, with the values of its constructor.
#[derive(Debug)]
#[expect(missing_docs, reason = "each variant has the name of its class")]
pub enum NodeKind {
    QueryBuilder(BuilderState),
    Select,
    SelectAdd,
    From,
    Where,
    WhereAnd,
    WhereOr,
    OrderBy,
    OrderByAdd,
    Ordering(String),
    ConstraintFactory,
    ConstraintAndx,
    ConstraintOrx,
    ConstraintNot,
    ConstraintComparison(String),
    ConstraintChild(ConstraintChild),
    ConstraintDescendant(ConstraintDescendant),
    ConstraintSame(ConstraintSame),
    ConstraintFieldIsset(ConstraintFieldIsset),
    ConstraintFullTextSearch(ConstraintFullTextSearch),
    Field(Field),
    OperandFactory,
    OperandDynamicFactory,
    OperandStaticFactory,
    OperandDynamicLowerCase,
    OperandDynamicUpperCase,
    OperandDynamicField(OperandDynamicField),
    OperandDynamicLength(OperandDynamicLength),
    OperandDynamicFullTextSearchScore(OperandDynamicFullTextSearchScore),
    OperandDynamicLocalName(OperandDynamicLocalName),
    OperandDynamicName(OperandDynamicName),
    OperandStaticLiteral(OperandStaticLiteral),
    OperandStaticParameter(OperandStaticParameter),
    SourceDocument(SourceDocument),
    SourceJoin(String),
    SourceJoinLeft,
    SourceJoinRight,
    SourceJoinConditionFactory,
    SourceJoinConditionChildDocument(SourceJoinConditionChildDocument),
    SourceJoinConditionDescendant(SourceJoinConditionDescendant),
    SourceJoinConditionEqui(SourceJoinConditionEqui),
    SourceJoinConditionSameDocument(SourceJoinConditionSameDocument),
    Custom(CustomNode),
}

const ONE: Cardinality = (Some(1), Some(1));
const MANY: Cardinality = (Some(1), None);
const ANY: Cardinality = (Some(0), None);

impl NodeKind {
    /// The short name of the class.
    pub fn name(&self) -> &str {
        match self {
            Self::QueryBuilder(_) => "QueryBuilder",
            Self::Select => "Select",
            Self::SelectAdd => "SelectAdd",
            Self::From => "From",
            Self::Where => "Where",
            Self::WhereAnd => "WhereAnd",
            Self::WhereOr => "WhereOr",
            Self::OrderBy => "OrderBy",
            Self::OrderByAdd => "OrderByAdd",
            Self::Ordering(_) => "Ordering",
            Self::ConstraintFactory => "ConstraintFactory",
            Self::ConstraintAndx => "ConstraintAndx",
            Self::ConstraintOrx => "ConstraintOrx",
            Self::ConstraintNot => "ConstraintNot",
            Self::ConstraintComparison(_) => "ConstraintComparison",
            Self::ConstraintChild(_) => "ConstraintChild",
            Self::ConstraintDescendant(_) => "ConstraintDescendant",
            Self::ConstraintSame(_) => "ConstraintSame",
            Self::ConstraintFieldIsset(_) => "ConstraintFieldIsset",
            Self::ConstraintFullTextSearch(_) => "ConstraintFullTextSearch",
            Self::Field(_) => "Field",
            Self::OperandFactory => "OperandFactory",
            Self::OperandDynamicFactory => "OperandDynamicFactory",
            Self::OperandStaticFactory => "OperandStaticFactory",
            Self::OperandDynamicLowerCase => "OperandDynamicLowerCase",
            Self::OperandDynamicUpperCase => "OperandDynamicUpperCase",
            Self::OperandDynamicField(_) => "OperandDynamicField",
            Self::OperandDynamicLength(_) => "OperandDynamicLength",
            Self::OperandDynamicFullTextSearchScore(_) => "OperandDynamicFullTextSearchScore",
            Self::OperandDynamicLocalName(_) => "OperandDynamicLocalName",
            Self::OperandDynamicName(_) => "OperandDynamicName",
            Self::OperandStaticLiteral(_) => "OperandStaticLiteral",
            Self::OperandStaticParameter(_) => "OperandStaticParameter",
            Self::SourceDocument(_) => "SourceDocument",
            Self::SourceJoin(_) => "SourceJoin",
            Self::SourceJoinLeft => "SourceJoinLeft",
            Self::SourceJoinRight => "SourceJoinRight",
            Self::SourceJoinConditionFactory => "SourceJoinConditionFactory",
            Self::SourceJoinConditionChildDocument(_) => "SourceJoinConditionChildDocument",
            Self::SourceJoinConditionDescendant(_) => "SourceJoinConditionDescendant",
            Self::SourceJoinConditionEqui(_) => "SourceJoinConditionEqui",
            Self::SourceJoinConditionSameDocument(_) => "SourceJoinConditionSameDocument",
            Self::Custom(node) => &node.name,
        }
    }

    /// `getNodeType()`.
    pub fn node_type(&self) -> &str {
        match self {
            Self::QueryBuilder(_) => NT_BUILDER,
            Self::Select | Self::SelectAdd => NT_SELECT,
            Self::From => NT_FROM,
            Self::Where | Self::WhereAnd | Self::WhereOr => NT_WHERE,
            Self::OrderBy | Self::OrderByAdd => NT_ORDER_BY,
            Self::Ordering(_) => NT_ORDERING,
            Self::ConstraintFactory => NT_CONSTRAINT_FACTORY,
            Self::ConstraintAndx
            | Self::ConstraintOrx
            | Self::ConstraintNot
            | Self::ConstraintComparison(_)
            | Self::ConstraintChild(_)
            | Self::ConstraintDescendant(_)
            | Self::ConstraintSame(_)
            | Self::ConstraintFieldIsset(_)
            | Self::ConstraintFullTextSearch(_) => NT_CONSTRAINT,
            Self::Field(_) => NT_PROPERTY,
            Self::OperandFactory | Self::OperandDynamicFactory => NT_OPERAND_DYNAMIC_FACTORY,
            Self::OperandStaticFactory => NT_OPERAND_FACTORY,
            Self::OperandDynamicLowerCase
            | Self::OperandDynamicUpperCase
            | Self::OperandDynamicField(_)
            | Self::OperandDynamicLength(_)
            | Self::OperandDynamicFullTextSearchScore(_)
            | Self::OperandDynamicLocalName(_)
            | Self::OperandDynamicName(_) => NT_OPERAND_DYNAMIC,
            Self::OperandStaticLiteral(_) | Self::OperandStaticParameter(_) => NT_OPERAND_STATIC,
            Self::SourceDocument(_) | Self::SourceJoin(_) => NT_SOURCE,
            Self::SourceJoinLeft => NT_SOURCE_JOIN_LEFT,
            Self::SourceJoinRight => NT_SOURCE_JOIN_RIGHT,
            Self::SourceJoinConditionFactory => NT_SOURCE_JOIN_CONDITION_FACTORY,
            Self::SourceJoinConditionChildDocument(_)
            | Self::SourceJoinConditionDescendant(_)
            | Self::SourceJoinConditionEqui(_)
            | Self::SourceJoinConditionSameDocument(_) => NT_SOURCE_JOIN_CONDITION,
            Self::Custom(node) => &node.node_type,
        }
    }

    /// `getCardinalityMap()`: empty for a leaf node.
    pub fn cardinality_map(&self) -> CardinalityMap {
        let map: &[(&'static str, Cardinality)] = match self {
            Self::QueryBuilder(_) => &[
                (NT_SELECT, ANY),
                (NT_FROM, ONE),
                (NT_WHERE, (Some(0), Some(1))),
                (NT_ORDER_BY, ANY),
            ],
            Self::Select | Self::SelectAdd => &[(NT_PROPERTY, ANY)],
            Self::From | Self::SourceJoinLeft | Self::SourceJoinRight => &[(NT_SOURCE, ONE)],
            Self::OrderBy | Self::OrderByAdd => &[(NT_ORDERING, ANY)],
            Self::ConstraintFactory
            | Self::Where
            | Self::WhereAnd
            | Self::WhereOr
            | Self::ConstraintNot => &[(NT_CONSTRAINT, ONE)],
            Self::ConstraintAndx | Self::ConstraintOrx => &[(NT_CONSTRAINT, MANY)],
            Self::ConstraintComparison(_) => &[(NT_OPERAND_DYNAMIC, ONE), (NT_OPERAND_STATIC, ONE)],
            Self::OperandFactory
            | Self::OperandDynamicFactory
            | Self::OperandDynamicLowerCase
            | Self::OperandDynamicUpperCase
            | Self::Ordering(_) => &[(NT_OPERAND_DYNAMIC, ONE)],
            Self::OperandStaticFactory => &[(NT_OPERAND_STATIC, ONE)],
            Self::SourceJoin(_) => &[
                (NT_SOURCE_JOIN_CONDITION_FACTORY, ONE),
                (NT_SOURCE_JOIN_LEFT, ONE),
                (NT_SOURCE_JOIN_RIGHT, ONE),
            ],
            Self::SourceJoinConditionFactory => &[(NT_SOURCE_JOIN_CONDITION, ONE)],
            Self::Custom(node) => return node.cardinality_map.clone(),
            _ => &[],
        };
        map.iter()
            .map(|(name, cardinality)| (Cow::Borrowed(*name), *cardinality))
            .collect()
    }

    /// Whether the class extends `AbstractLeafNode`.
    pub fn is_leaf(&self) -> bool {
        match self {
            Self::Custom(node) => node.is_leaf,
            _ => self.cardinality_map().is_empty(),
        }
    }

    /// The operator, the order or the type of the join.
    pub(super) fn text(&self) -> &str {
        match self {
            Self::ConstraintComparison(text) | Self::Ordering(text) | Self::SourceJoin(text) => {
                text
            }
            _ => "",
        }
    }
}
