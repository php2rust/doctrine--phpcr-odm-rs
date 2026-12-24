//! Walks the tree of a query builder and makes the parts of a PHPCR query.
//!
//! PHP finds the method for a node by the name of its class. Here
//! [`ConverterBase::dispatch`] matches on the [`NodeKind`].
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConverterBase.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::JCR_ORDER_ASCENDING;
use php2rs_phpcr_phpcr::query::qom::{
    ColumnInterface, ConstraintInterface, DynamicOperandInterface, JoinConditionInterface,
    OrderingInterface, QueryObjectModelFactoryInterface, SourceInterface, StaticOperandInterface,
};

use super::abstract_node::{
    AbstractNode, NT_CONSTRAINT, NT_OPERAND_DYNAMIC, NT_OPERAND_STATIC,
    NT_SOURCE_JOIN_CONDITION_FACTORY, NT_SOURCE_JOIN_LEFT, NT_SOURCE_JOIN_RIGHT,
};
use super::node_kind::NodeKind;
use super::{
    ConstraintFieldIsset, ConstraintFullTextSearch, OperandDynamicField, OperandDynamicLength,
    OperandStaticLiteral, SourceDocument, SourceJoinConditionEqui,
};
use crate::exception::InvalidArgumentException;

/// What a walk of a node gives.
#[derive(Debug, Clone)]
pub enum Walked {
    /// The source of the query, or a part of a join.
    Source(Arc<dyn SourceInterface>),
    /// A constraint.
    Constraint(Arc<dyn ConstraintInterface>),
    /// The condition of a join.
    JoinCondition(Arc<dyn JoinConditionInterface>),
    /// A dynamic operand.
    DynamicOperand(Arc<dyn DynamicOperandInterface>),
    /// A static operand.
    StaticOperand(Arc<dyn StaticOperandInterface>),
    /// The columns of the query.
    Columns(Vec<Arc<dyn ColumnInterface>>),
    /// The orders of the query.
    Orderings(Vec<Arc<dyn OrderingInterface>>),
}

/// The parts of the query that the walks have made.
#[derive(Debug, Clone, Default)]
pub struct QueryParts {
    /// `$from`.
    pub from: Option<Arc<dyn SourceInterface>>,
    /// `$columns`.
    pub columns: Vec<Arc<dyn ColumnInterface>>,
    /// `$orderings`.
    pub orderings: Vec<Arc<dyn OrderingInterface>>,
    /// `$constraint`.
    pub constraint: Option<Arc<dyn ConstraintInterface>>,
}

/// PHP's error for a node of the wrong sort (upstream: `\assert()`).
fn unexpected(node: &AbstractNode) -> Thrown {
    Thrown::new(
        "AssertionError",
        format!("Node \"{}\" is not permitted here", node.get_name()),
        1,
    )
}

/// `Doctrine\ODM\PHPCR\Query\Builder\ConverterBase`.
pub trait ConverterBase {
    /// The selector and the name of the PHPCR property of a field.
    fn get_phpcr_property(
        &mut self,
        original_alias: &str,
        odm_field: &str,
    ) -> Result<(String, String), Thrown>;

    /// The selector for a document class.
    fn walk_source_document(
        &mut self,
        node: &SourceDocument,
    ) -> Result<Arc<dyn SourceInterface>, Thrown>;

    /// The property value for a field.
    fn walk_operand_dynamic_field(
        &mut self,
        node: &OperandDynamicField,
    ) -> Result<Arc<dyn DynamicOperandInterface>, Thrown>;

    /// The factory of the PHPCR session.
    fn qomf(&self) -> Arc<dyn QueryObjectModelFactoryInterface>;

    /// Checks that the alias belongs to a source, and gives it.
    fn validate_alias<'a>(&self, alias: &'a str) -> Result<&'a str, Thrown>;

    /// The properties `$from`, `$columns`, `$orderings` and `$constraint`.
    fn parts(&mut self) -> &mut QueryParts;

    /// `dispatchMany()`.
    fn dispatch_many(&mut self, nodes: &[AbstractNode]) -> Result<(), Thrown> {
        nodes
            .iter()
            .try_for_each(|node| self.dispatch(node).map(drop))
    }

    /// `dispatch()`: walks a node.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a node that has no walk.
    #[expect(clippy::too_many_lines, reason = "one line for each kind of node")]
    fn dispatch(&mut self, node: &AbstractNode) -> Result<Walked, Thrown> {
        let qomf = self.qomf();
        Ok(match node.kind() {
            NodeKind::Select => Walked::Columns(self.walk_select(node)?),
            NodeKind::SelectAdd => Walked::Columns(self.walk_select_add(node)?),
            NodeKind::From | NodeKind::SourceJoinLeft | NodeKind::SourceJoinRight => {
                Walked::Source(self.walk_from(node)?)
            }
            NodeKind::Where => Walked::Constraint(self.walk_where(node)?),
            NodeKind::WhereAnd => Walked::Constraint(self.walk_where_and(node)?),
            NodeKind::WhereOr => Walked::Constraint(self.walk_where_or(node)?),
            NodeKind::SourceDocument(source) => Walked::Source(self.walk_source_document(source)?),
            NodeKind::SourceJoin(join_type) => {
                Walked::Source(self.walk_source_join(node, join_type)?)
            }
            NodeKind::SourceJoinConditionFactory => self.dispatch(&node.get_child()?)?,
            NodeKind::SourceJoinConditionEqui(condition) => {
                Walked::JoinCondition(self.walk_source_join_condition_equi(condition)?)
            }
            NodeKind::SourceJoinConditionDescendant(condition) => {
                Walked::JoinCondition(qomf.descendant_node_join_condition(
                    condition.get_descendant_alias(),
                    condition.get_ancestor_alias(),
                )?)
            }
            NodeKind::SourceJoinConditionChildDocument(condition) => {
                Walked::JoinCondition(qomf.child_node_join_condition(
                    condition.get_child_alias(),
                    condition.get_parent_alias(),
                )?)
            }
            // Upstream does not use the path here.
            NodeKind::SourceJoinConditionSameDocument(condition) => {
                Walked::JoinCondition(qomf.child_node_join_condition(
                    self.validate_alias(condition.get_alias1_name())?,
                    self.validate_alias(condition.get_alias2_name())?,
                )?)
            }
            NodeKind::ConstraintAndx => {
                Walked::Constraint(self.do_walk_constraint_composite(node, Composite::And)?)
            }
            NodeKind::ConstraintOrx => {
                Walked::Constraint(self.do_walk_constraint_composite(node, Composite::Or)?)
            }
            NodeKind::ConstraintFieldIsset(constraint) => {
                Walked::Constraint(self.walk_constraint_field_isset(constraint)?)
            }
            NodeKind::ConstraintFullTextSearch(constraint) => {
                Walked::Constraint(self.walk_constraint_full_text_search(constraint)?)
            }
            NodeKind::ConstraintSame(constraint) => Walked::Constraint(qomf.same_node(
                self.validate_alias(constraint.get_alias())?,
                constraint.get_path(),
            )?),
            NodeKind::ConstraintDescendant(constraint) => {
                Walked::Constraint(qomf.descendant_node(
                    self.validate_alias(constraint.get_alias())?,
                    constraint.get_ancestor_path(),
                )?)
            }
            NodeKind::ConstraintChild(constraint) => Walked::Constraint(qomf.child_node(
                self.validate_alias(constraint.get_alias())?,
                constraint.get_parent_path(),
            )?),
            NodeKind::ConstraintComparison(operator) => {
                Walked::Constraint(self.walk_constraint_comparison(node, operator)?)
            }
            NodeKind::ConstraintNot => {
                let constraint = self.constraint(&node.get_child_of_type(NT_CONSTRAINT)?)?;
                Walked::Constraint(qomf.not_constraint(&constraint)?)
            }
            NodeKind::OperandDynamicField(operand) => {
                Walked::DynamicOperand(self.walk_operand_dynamic_field(operand)?)
            }
            NodeKind::OperandDynamicLocalName(operand) => {
                let alias = self.validate_alias(operand.get_alias())?;
                Walked::DynamicOperand(qomf.node_local_name(alias)?)
            }
            NodeKind::OperandDynamicFullTextSearchScore(operand) => {
                let alias = self.validate_alias(operand.get_alias())?;
                Walked::DynamicOperand(qomf.full_text_search_score(alias)?)
            }
            NodeKind::OperandDynamicLength(operand) => {
                Walked::DynamicOperand(self.walk_operand_dynamic_length(operand)?)
            }
            NodeKind::OperandDynamicName(operand) => {
                let alias = self.validate_alias(operand.get_alias())?;
                Walked::DynamicOperand(qomf.node_name(alias)?)
            }
            NodeKind::OperandDynamicLowerCase => {
                let operand = self.dynamic_operand(node)?;
                Walked::DynamicOperand(qomf.lower_case(&operand)?)
            }
            NodeKind::OperandDynamicUpperCase => {
                let operand = self.dynamic_operand(node)?;
                Walked::DynamicOperand(qomf.upper_case(&operand)?)
            }
            NodeKind::OperandStaticLiteral(operand) => {
                Walked::StaticOperand(self.walk_operand_static_literal(node, operand)?)
            }
            NodeKind::OperandStaticParameter(operand) => {
                Walked::StaticOperand(qomf.bind_variable(operand.get_variable_name())?)
            }
            NodeKind::OrderBy => Walked::Orderings(self.walk_order_by(node)?),
            NodeKind::OrderByAdd => Walked::Orderings(self.walk_order_by_add(node)?),
            NodeKind::QueryBuilder(_)
            | NodeKind::Ordering(_)
            | NodeKind::ConstraintFactory
            | NodeKind::Field(_)
            | NodeKind::OperandFactory
            | NodeKind::OperandDynamicFactory
            | NodeKind::OperandStaticFactory
            | NodeKind::Custom(_) => {
                return Err(InvalidArgumentException::thrown(format!(
                    "Do not know how to walk node of type \"{}\"",
                    node.get_name()
                )));
            }
        })
    }

    /// Walks a node that must give a source.
    fn source(&mut self, node: &AbstractNode) -> Result<Arc<dyn SourceInterface>, Thrown> {
        match self.dispatch(node)? {
            Walked::Source(source) => Ok(source),
            _ => Err(unexpected(node)),
        }
    }

    /// Walks a node that must give a constraint.
    fn constraint(&mut self, node: &AbstractNode) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        match self.dispatch(node)? {
            Walked::Constraint(constraint) => Ok(constraint),
            _ => Err(unexpected(node)),
        }
    }

    /// Walks the dynamic operand of `parent`.
    fn dynamic_operand(
        &mut self,
        parent: &AbstractNode,
    ) -> Result<Arc<dyn DynamicOperandInterface>, Thrown> {
        let node = parent.get_child_of_type(NT_OPERAND_DYNAMIC)?;
        match self.dispatch(&node)? {
            Walked::DynamicOperand(operand) => Ok(operand),
            _ => Err(unexpected(&node)),
        }
    }

    /// `walkSelect()`.
    fn walk_select(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Vec<Arc<dyn ColumnInterface>>, Thrown> {
        let mut columns = Vec::new();
        for property in node.get_children()? {
            let NodeKind::Field(field) = property.kind() else {
                return Err(unexpected(&property));
            };
            let (alias, phpcr_name) =
                self.get_phpcr_property(field.get_alias(), field.get_field())?;
            columns.push(
                self.qomf()
                    .column(&alias, Some(&phpcr_name), Some(&phpcr_name))?,
            );
        }
        self.parts().columns.clone_from(&columns);
        Ok(columns)
    }

    /// `walkSelectAdd()`.
    fn walk_select_add(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Vec<Arc<dyn ColumnInterface>>, Thrown> {
        let mut columns = self.parts().columns.clone();
        columns.extend(self.walk_select(node)?);
        self.parts().columns.clone_from(&columns);
        Ok(columns)
    }

    /// `walkFrom()`.
    fn walk_from(&mut self, node: &AbstractNode) -> Result<Arc<dyn SourceInterface>, Thrown> {
        let from = self.source(&node.get_child()?)?;
        self.parts().from = Some(Arc::clone(&from));
        Ok(from)
    }

    /// `walkWhere()`.
    fn walk_where(&mut self, node: &AbstractNode) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let constraint = self.constraint(&node.get_child()?)?;
        self.parts().constraint = Some(Arc::clone(&constraint));
        Ok(constraint)
    }

    /// `walkWhereAnd()`.
    fn walk_where_and(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        self.add_constraint(node, Composite::And)
    }

    /// `walkWhereOr()`.
    fn walk_where_or(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        self.add_constraint(node, Composite::Or)
    }

    /// Joins the constraint of a node with the one of the query.
    fn add_constraint(
        &mut self,
        node: &AbstractNode,
        composite: Composite,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let Some(constraint) = self.parts().constraint.clone() else {
            return self.walk_where(node);
        };
        let added = self.constraint(&node.get_child()?)?;
        let joined = composite.join(&*self.qomf(), &constraint, &added)?;
        self.parts().constraint = Some(Arc::clone(&joined));
        Ok(joined)
    }

    /// `walkSourceJoin()`.
    fn walk_source_join(
        &mut self,
        node: &AbstractNode,
        join_type: &str,
    ) -> Result<Arc<dyn SourceInterface>, Thrown> {
        let left = self.source(&node.get_child_of_type(NT_SOURCE_JOIN_LEFT)?)?;
        let right = self.source(&node.get_child_of_type(NT_SOURCE_JOIN_RIGHT)?)?;
        let condition = node.get_child_of_type(NT_SOURCE_JOIN_CONDITION_FACTORY)?;
        let Walked::JoinCondition(condition) = self.dispatch(&condition)? else {
            return Err(unexpected(&condition));
        };
        Ok(self.qomf().join(&left, &right, join_type, &condition)?)
    }

    /// `walkSourceJoinConditionEqui()`.
    fn walk_source_join_condition_equi(
        &mut self,
        node: &SourceJoinConditionEqui,
    ) -> Result<Arc<dyn JoinConditionInterface>, Thrown> {
        let (alias1, property1) =
            self.get_phpcr_property(node.get_alias1(), node.get_property1())?;
        let (alias2, property2) =
            self.get_phpcr_property(node.get_alias2(), node.get_property2())?;
        Ok(self
            .qomf()
            .equi_join_condition(&alias1, &property1, &alias2, &property2)?)
    }

    /// `doWalkConstraintComposite()`.
    fn do_walk_constraint_composite(
        &mut self,
        node: &AbstractNode,
        composite: Composite,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let children = node.get_children()?;
        let Some((first, others)) = children.split_first() else {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "Composite must have at least one constraint",
                0,
            ));
        };
        let mut constraint = self.constraint(first)?;
        for other in others {
            let other = self.constraint(other)?;
            constraint = composite.join(&*self.qomf(), &constraint, &other)?;
        }
        Ok(constraint)
    }

    /// `walkConstraintFieldIsset()`.
    fn walk_constraint_field_isset(
        &mut self,
        node: &ConstraintFieldIsset,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let (alias, property) = self.get_phpcr_property(node.get_alias(), node.get_field())?;
        Ok(self.qomf().property_existence(&alias, &property)?)
    }

    /// `walkConstraintFullTextSearch()`.
    fn walk_constraint_full_text_search(
        &mut self,
        node: &ConstraintFullTextSearch,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        let (alias, property) = self.get_phpcr_property(node.get_alias(), node.get_field())?;
        Ok(self.qomf().full_text_search(
            &alias,
            Some(&property),
            node.get_full_text_search_expression(),
        )?)
    }

    /// `walkConstraintComparison()`.
    fn walk_constraint_comparison(
        &mut self,
        node: &AbstractNode,
        operator: &str,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        // PHP looks for both nodes before it walks one of them.
        node.get_child_of_type(NT_OPERAND_DYNAMIC)?;
        let static_node = node.get_child_of_type(NT_OPERAND_STATIC)?;
        let dynamic_operand = self.dynamic_operand(node)?;
        let Walked::StaticOperand(static_operand) = self.dispatch(&static_node)? else {
            return Err(unexpected(&static_node));
        };
        Ok(self
            .qomf()
            .comparison(&dynamic_operand, operator, &static_operand)?)
    }

    /// `walkOperandDynamicLength()`.
    fn walk_operand_dynamic_length(
        &mut self,
        node: &OperandDynamicLength,
    ) -> Result<Arc<dyn DynamicOperandInterface>, Thrown> {
        let (alias, property) = self.get_phpcr_property(node.get_alias(), node.get_field())?;
        let qomf = self.qomf();
        Ok(qomf.length(&qomf.property_value(&alias, &property)?)?)
    }

    /// `walkOperandStaticLiteral()`. `node` is the node of `operand`.
    fn walk_operand_static_literal(
        &mut self,
        _node: &AbstractNode,
        operand: &OperandStaticLiteral,
    ) -> Result<Arc<dyn StaticOperandInterface>, Thrown> {
        Ok(self.qomf().literal(operand.get_value())?)
    }

    /// `walkOrderBy()`.
    fn walk_order_by(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Vec<Arc<dyn OrderingInterface>>, Thrown> {
        self.parts().orderings.clear();
        for ordering in node.get_children()? {
            let NodeKind::Ordering(order) = ordering.kind() else {
                return Err(unexpected(&ordering));
            };
            let operand = self.dynamic_operand(&ordering)?;
            let qomf = self.qomf();
            let phpcr_ordering = if order == JCR_ORDER_ASCENDING {
                qomf.ascending(&operand)?
            } else {
                qomf.descending(&operand)?
            };
            self.parts().orderings.push(phpcr_ordering);
        }
        Ok(self.parts().orderings.clone())
    }

    /// `walkOrderByAdd()`: the known orders and those of the node.
    fn walk_order_by_add(
        &mut self,
        node: &AbstractNode,
    ) -> Result<Vec<Arc<dyn OrderingInterface>>, Thrown> {
        let mut orderings = self.parts().orderings.clone();
        orderings.extend(self.walk_order_by(node)?);
        self.parts().orderings.clone_from(&orderings);
        Ok(orderings)
    }
}

/// How to join two constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Composite {
    /// `andConstraint()`.
    And,
    /// `orConstraint()`.
    Or,
}

impl Composite {
    fn join(
        self,
        qomf: &dyn QueryObjectModelFactoryInterface,
        left: &Arc<dyn ConstraintInterface>,
        right: &Arc<dyn ConstraintInterface>,
    ) -> Result<Arc<dyn ConstraintInterface>, Thrown> {
        Ok(match self {
            Self::And => qomf.and_constraint(left, right)?,
            Self::Or => qomf.or_constraint(left, right)?,
        })
    }
}
