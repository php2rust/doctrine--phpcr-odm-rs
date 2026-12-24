//! The methods that add constraints.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/ConstraintFactory.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_OPERATOR_EQUAL_TO, JCR_OPERATOR_GREATER_THAN, JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO,
    JCR_OPERATOR_LESS_THAN, JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO, JCR_OPERATOR_LIKE,
    JCR_OPERATOR_NOT_EQUAL_TO,
};

use super::node_kind::NodeKind;
use super::query_node::{QueryNode, node_type};
use super::{
    ConstraintAndx, ConstraintChild, ConstraintComparison, ConstraintDescendant,
    ConstraintFieldIsset, ConstraintFullTextSearch, ConstraintNot, ConstraintOrx, ConstraintSame,
};

node_type! {
    /// `Doctrine\ODM\PHPCR\Query\Builder\ConstraintFactory`: a place for
    /// one constraint.
    ConstraintFactory
}

impl<P: QueryNode> ConstraintMethods for ConstraintFactory<P> {}

/// The methods of `ConstraintFactory`, for the classes that extend it.
///
/// A method for a constraint without operands of its own gives this node
/// again.
pub trait ConstraintMethods: QueryNode {
    /// `andX()`: constraints that must all be true.
    fn and_x(&self) -> Result<ConstraintAndx<Self>, Thrown> {
        child(self, NodeKind::ConstraintAndx)
    }

    /// `orX()`: constraints of which one must be true.
    fn or_x(&self) -> Result<ConstraintOrx<Self>, Thrown> {
        child(self, NodeKind::ConstraintOrx)
    }

    /// `fieldIsset()`: the field `alias.field` has a value.
    fn field_isset(&self, field: &str) -> Result<Self, Thrown> {
        let constraint = ConstraintFieldIsset::new(field)?;
        child(self, NodeKind::ConstraintFieldIsset(constraint))
    }

    /// `fullTextSearch()`: the field `alias.field` has the text.
    fn full_text_search(
        &self,
        field: &str,
        full_text_search_expression: &str,
    ) -> Result<Self, Thrown> {
        let constraint = ConstraintFullTextSearch::new(field, full_text_search_expression)?;
        child(self, NodeKind::ConstraintFullTextSearch(constraint))
    }

    /// `same()`: the document at the path.
    fn same(&self, path: &str, alias: &str) -> Result<Self, Thrown> {
        let constraint = ConstraintSame::new(alias, path);
        child(self, NodeKind::ConstraintSame(constraint))
    }

    /// `descendant()`: a document below the path.
    fn descendant(&self, ancestor_path: &str, alias: &str) -> Result<Self, Thrown> {
        let constraint = ConstraintDescendant::new(alias, ancestor_path);
        child(self, NodeKind::ConstraintDescendant(constraint))
    }

    /// `child()`: a child of the document at the path.
    fn child(&self, parent_path: &str, alias: &str) -> Result<Self, Thrown> {
        let constraint = ConstraintChild::new(alias, parent_path);
        child(self, NodeKind::ConstraintChild(constraint))
    }

    /// `not()`: a constraint that must be false.
    fn not(&self) -> Result<ConstraintNot<Self>, Thrown> {
        child(self, NodeKind::ConstraintNot)
    }

    /// `eq()`: the operands are equal.
    fn eq(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_EQUAL_TO)
    }

    /// `neq()`: the operands are not equal.
    fn neq(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_NOT_EQUAL_TO)
    }

    /// `lt()`: the field is less than the value.
    fn lt(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_LESS_THAN)
    }

    /// `lte()`: the field is less than the value or equal to it.
    fn lte(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO)
    }

    /// `gt()`: the field is greater than the value.
    fn gt(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_GREATER_THAN)
    }

    /// `gte()`: the field is greater than the value or equal to it.
    fn gte(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO)
    }

    /// `like()`: the field matches the pattern, in which `%` is any text.
    fn like(&self) -> Result<ConstraintComparison<Self>, Thrown> {
        comparison(self, JCR_OPERATOR_LIKE)
    }
}

/// `$this->addChild(new X($this, …))`, as the handle of what it returns.
pub(super) fn child<N: QueryNode>(node: &impl QueryNode, kind: NodeKind) -> Result<N, Thrown> {
    node.node().append(kind).map(N::from_node)
}

fn comparison<S: QueryNode>(node: &S, operator: &str) -> Result<ConstraintComparison<S>, Thrown> {
    child(node, NodeKind::ConstraintComparison(operator.to_owned()))
}
