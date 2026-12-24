//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/Builder/ConverterPhpcrTest.php

use std::any::Any;
use std::fmt;

use php2rs_doctrine_phpcr_odm::mapping::Mapping;
use php2rs_doctrine_phpcr_odm::query::builder::abstract_node::NT_FROM;
use php2rs_doctrine_phpcr_odm::query::builder::{
    AbstractNode, ConstraintChild, ConstraintDescendant, ConstraintFieldIsset,
    ConstraintFullTextSearch, ConstraintSame, ConverterPhpcr, NodeKind, OperandDynamicField,
    OperandDynamicFullTextSearchScore, OperandDynamicLength, OperandDynamicLocalName,
    OperandDynamicName, OperandStaticLiteral, OperandStaticParameter, SourceDocument, Walked,
};
use php2rs_jackalope_jackalope::Factory;
use php2rs_jackalope_jackalope::query::qom::{QueryObjectModel, QueryObjectModelFactory};
use php2rs_phpcr_phpcr::mocks::MockSession;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface::{
    JCR_JOIN_TYPE_INNER, JCR_JOIN_TYPE_LEFT_OUTER, JCR_JOIN_TYPE_RIGHT_OUTER,
    JCR_OPERATOR_EQUAL_TO, JCR_OPERATOR_GREATER_THAN, JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO,
    JCR_OPERATOR_LESS_THAN, JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO, JCR_OPERATOR_LIKE,
    JCR_OPERATOR_NOT_EQUAL_TO, JCR_ORDER_ASCENDING, JCR_ORDER_DESCENDING,
};
use php2rs_phpcr_phpcr::query::qom::{
    ConstraintInterface, ConstraintKind, OperandInterface, OperandKind, QueryObjectModelInterface,
    SourceKind,
};

use super::{custom_node, parent_node};
use crate::support::prelude::*;

const RUNTIME_EXCEPTION: &str = "RuntimeException";
const INVALID_ARGUMENT_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Exception\\InvalidArgumentException";

struct Fixture {
    _dm: Dm,
    parent_node: AbstractNode,
    converter: Arc<ConverterPhpcr>,
    qb: QueryBuilder,
}

/// The metadata of the mocked factory: each field that a test uses has the
/// property `<field>_phpcr`.
fn metadata(name: &str) -> ClassMetadata {
    let metadata = ClassMetadata::new(name);
    metadata.update(|metadata| {
        for field in [
            "foobar", "barfoo", "field", "ok_field", "prop_1", "prop_2", "prop_3", "rop_1",
        ] {
            let mapping = Mapping::from([
                ("fieldName", Value::from(field)),
                ("property", Value::from(format!("{field}_phpcr"))),
                ("type", Value::from("String")),
            ]);
            metadata.field_mappings.push(field.to_owned());
            metadata.mappings.insert(field.to_owned(), mapping);
        }
        let association = Mapping::from([
            ("fieldName", Value::from("associationfield")),
            ("type", Value::from("children")),
        ]);
        metadata
            .mappings
            .insert("associationfield".to_owned(), association);
        metadata
            .reference_mappings
            .push("associationfield".to_owned());
        metadata.nodename = Some("nodenameProperty".to_owned());
        metadata.set_node_type("nt:unstructured");
    });
    metadata
}

fn set_up() -> TestResult<Fixture> {
    let dm = mock_manager(MockSession::new())?;
    let factory = dm.get_metadata_factory();
    for (class, name) in [
        ("foobar", "MyClassName"),
        ("barfoo", "MyClassName"),
        ("Fooar", "Fooar"),
    ] {
        factory
            .set_metadata_for(class, Arc::new(metadata(name)))
            .unwrap();
    }
    factory
        .set_metadata_for("_document_not_mapped_", Arc::new(ClassMetadata::new("")))
        .unwrap();
    let qomf = Arc::new(QueryObjectModelFactory::new(Factory::new(), None));
    let converter = Arc::new(ConverterPhpcr::new(&dm.0, qomf));
    let qb = QueryBuilder::new();
    qb.set_converter(Arc::clone(&converter) as _);
    Ok(Fixture {
        _dm: dm,
        parent_node: parent_node(),
        converter,
        qb,
    })
}

/// `$object instanceof XInterface`: the name of the interface.
fn interface(kind: &dyn fmt::Debug) -> String {
    let text = format!("{kind:?}");
    text.split('(').next().unwrap_or_default().to_owned()
}

impl Fixture {
    /// `createNode()`.
    fn create_node(&self, kind: NodeKind) -> AbstractNode {
        AbstractNode::new(Some(&self.parent_node), kind)
    }

    /// `primeBuilder()`.
    fn prime_builder(&self) -> TestResult {
        let from = self
            .qb
            .from(Some("alias_1"))?
            .document("foobar", "alias_1")?;
        self.converter.dispatch(&from).map(drop)
    }

    fn constraint(&self, node: &AbstractNode) -> TestResult<Arc<dyn ConstraintInterface>> {
        match self.converter.dispatch(node)? {
            Walked::Constraint(constraint) => Ok(constraint),
            other => panic!("{other:?}"),
        }
    }

    /// The number of columns or orderings.
    fn count(&self, node: &AbstractNode) -> TestResult<usize> {
        match self.converter.dispatch(node)? {
            Walked::Columns(columns) => Ok(columns.len()),
            Walked::Orderings(orderings) => Ok(orderings.len()),
            other => panic!("{other:?}"),
        }
    }

    fn field_isset(&self, field: &str) -> TestResult<AbstractNode> {
        let constraint = ConstraintFieldIsset::new(field)?;
        Ok(self.create_node(NodeKind::ConstraintFieldIsset(constraint)))
    }
}

/// The property of a `PropertyExistenceInterface`.
fn property_of(constraint: &dyn ConstraintInterface) -> (String, String) {
    let ConstraintKind::PropertyExistence(existence) = constraint.kind() else {
        panic!("{constraint:?}");
    };
    (
        existence.get_selector_name().to_owned(),
        existence.get_property_name().to_owned(),
    )
}

#[test]
fn testDispatchFrom() -> TestResult {
    let t = set_up()?;
    let from = t.create_node(NodeKind::From);
    let source = SourceDocument::new("foobar", "alias")?;
    from.add_child(&t.create_node(NodeKind::SourceDocument(source)))?;
    let Walked::Source(res) = t.converter.dispatch(&from)? else {
        panic!("not a source");
    };
    let SourceKind::Selector(selector) = res.kind() else {
        panic!("{res:?}");
    };
    assert_eq!(selector.get_node_type_name(), "nt:unstructured");
    assert_eq!(selector.get_selector_name(), "alias");
    Ok(())
}

#[test]
fn testDispatchFromNonMapped() -> TestResult {
    let t = set_up()?;
    let from = t.create_node(NodeKind::From);
    let source = SourceDocument::new("_document_not_mapped_", "alias")?;
    from.add_child(&t.create_node(NodeKind::SourceDocument(source)))?;
    let message = "_document_not_mapped_ is not a mapped document";
    expect_exception(RUNTIME_EXCEPTION, Some(message), || {
        t.converter.dispatch(&from).map(drop)
    })
}

#[rstest]
fn testDispatchWheres(
    #[values("And", "Or")] logical_op: &str,
    #[values(false, true)] skip_original_where: bool,
) -> TestResult {
    let where_con = || match logical_op {
        "And" => NodeKind::WhereAnd,
        _ => NodeKind::WhereOr,
    };
    let t = set_up()?;
    t.prime_builder()?;
    let r#where = t.create_node(if skip_original_where {
        where_con()
    } else {
        NodeKind::Where
    });
    r#where.add_child(&t.field_isset("alias_1.foobar")?)?;
    let res = t.constraint(&r#where)?;
    assert_eq!(
        property_of(&*res),
        ("alias_1".to_owned(), "foobar_phpcr".to_owned())
    );

    // test add / or where (see dataProvider)
    let where_con = t.create_node(where_con());
    where_con.add_child(&t.field_isset("alias_1.barfoo")?)?;
    let res = t.constraint(&where_con)?;
    assert_eq!(interface(&res.kind()), logical_op);
    let (constraint1, constraint2) = parts(&*res);
    assert_eq!(property_of(&*constraint1).1, "foobar_phpcr");
    assert_eq!(property_of(&*constraint2).1, "barfoo_phpcr");
    Ok(())
}

type Constraint = Arc<dyn ConstraintInterface>;

/// The two constraints of an `AndInterface` or `OrInterface`.
fn parts(constraint: &dyn ConstraintInterface) -> (Constraint, Constraint) {
    match constraint.kind() {
        ConstraintKind::And(and) => (
            Arc::clone(and.get_constraint1()),
            Arc::clone(and.get_constraint2()),
        ),
        ConstraintKind::Or(or) => (
            Arc::clone(or.get_constraint1()),
            Arc::clone(or.get_constraint2()),
        ),
        other => panic!("{other:?}"),
    }
}

/// Upstream always skips `testDispatchFromJoin()` ("Joins temporarily
/// disabled"). This has its data, without the condition `sameDocument`,
/// which is not a method of the factory.
#[rstest]
#[case(JCR_JOIN_TYPE_INNER, "equi")]
#[case(JCR_JOIN_TYPE_LEFT_OUTER, "equi")]
#[case(JCR_JOIN_TYPE_RIGHT_OUTER, "equi")]
#[case(JCR_JOIN_TYPE_INNER, "child")]
#[case(JCR_JOIN_TYPE_INNER, "descendant")]
fn a_join_has_two_selectors(#[case] r#type: &str, #[case] join_cond: &str) -> TestResult {
    let t = set_up()?;
    let from = t.qb.from(Some("alias_1"))?;
    let join = match r#type {
        JCR_JOIN_TYPE_LEFT_OUTER => from.join_left_outer()?,
        JCR_JOIN_TYPE_RIGHT_OUTER => from.join_right_outer()?,
        _ => from.join_inner()?,
    };
    let condition = join
        .left()?
        .document("foobar", "alias_1")?
        .end()?
        .right()?
        .document("barfoo", "alias_2")?
        .end()?
        .condition()?;
    match join_cond {
        "child" => condition.child("alias_1", "alias_2")?,
        "descendant" => condition.descendant("alias_1", "alias_2")?,
        _ => condition.equi("alias_1.prop_1", "alias_2.prop_2")?,
    };
    let Walked::Source(res) = t.converter.dispatch(&t.qb.get_child_of_type(NT_FROM)?)? else {
        panic!("not a source");
    };
    let SourceKind::Join(join) = res.kind() else {
        panic!("{res:?}");
    };
    assert_eq!(join.get_join_type(), r#type);
    assert_eq!(interface(&join.get_left().kind()), "Selector");
    assert_eq!(interface(&join.get_right().kind()), "Selector");
    Ok(())
}

#[test]
fn testDispatchSelect() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let columns = |node: &AbstractNode| -> TestResult<Vec<(String, String)>> {
        let Walked::Columns(columns) = t.converter.dispatch(node)? else {
            panic!("no columns");
        };
        Ok(columns
            .iter()
            .map(|column| {
                let text = |name: Option<&str>| name.unwrap_or_default().to_owned();
                (
                    text(column.get_property_name()),
                    text(column.get_column_name()),
                )
            })
            .collect())
    };
    let select =
        t.qb.select()?
            .field("alias_1.prop_1")?
            .field("alias_1.prop_2")?;
    let both = |name: &str| (name.to_owned(), name.to_owned());
    assert_eq!(
        columns(&select)?,
        [both("prop_1_phpcr"), both("prop_2_phpcr")]
    );

    let add_select = t.qb.add_select()?.field("alias_1.prop_3")?;
    let res = columns(&add_select)?;
    assert_eq!(res.len(), 3);
    assert_eq!(res[2].0, "prop_3_phpcr");
    Ok(())
}

#[rstest]
#[case("andX", "PropertyExistence", 1)]
#[case("andX", "And", 2)]
#[case("andX", "And", 3)]
#[case("orX", "PropertyExistence", 1)]
#[case("orX", "Or", 2)]
#[case("orX", "Or", 3)]
fn testDispatchCompositeConstraints(
    #[case] method: &str,
    #[case] expected_class: &str,
    #[case] nb_constraints: usize,
) -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let r#where = t.qb.r#where()?;
    if method == "andX" {
        let composite = r#where.and_x()?;
        for _ in 0..nb_constraints {
            composite.field_isset("alias_1.prop_2")?;
        }
    } else {
        let composite = r#where.or_x()?;
        for _ in 0..nb_constraints {
            composite.field_isset("alias_1.prop_2")?;
        }
    }
    let res = t.constraint(&r#where)?;
    assert_eq!(interface(&res.kind()), expected_class);
    if nb_constraints >= 2 {
        let (constraint1, constraint2) = parts(&*res);
        let first = if nb_constraints == 2 {
            "PropertyExistence"
        } else {
            expected_class
        };
        assert_eq!(interface(&constraint1.kind()), first);
        assert_eq!(interface(&constraint2.kind()), "PropertyExistence");
    }
    Ok(())
}

#[test]
fn testDispatchConstraintsLeaf() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    for (kind, expected_class) in [
        (
            NodeKind::ConstraintFieldIsset(ConstraintFieldIsset::new("alias_1.rop_1")?),
            "PropertyExistence",
        ),
        (
            NodeKind::ConstraintFullTextSearch(ConstraintFullTextSearch::new(
                "alias_1.prop_1",
                "search_expr",
            )?),
            "FullTextSearch",
        ),
        (
            NodeKind::ConstraintSame(ConstraintSame::new("alias_1", "/path")),
            "SameNode",
        ),
        (
            NodeKind::ConstraintDescendant(ConstraintDescendant::new("alias_1", "/ancestor/path")),
            "DescendantNode",
        ),
        (
            NodeKind::ConstraintChild(ConstraintChild::new("alias_1", "/parent/path")),
            "ChildNode",
        ),
    ] {
        let res = t.constraint(&t.create_node(kind))?;
        assert_eq!(interface(&res.kind()), expected_class);
    }
    Ok(())
}

#[rstest]
#[case("eq", JCR_OPERATOR_EQUAL_TO)]
#[case("neq", JCR_OPERATOR_NOT_EQUAL_TO)]
#[case("gt", JCR_OPERATOR_GREATER_THAN)]
#[case("gte", JCR_OPERATOR_GREATER_THAN_OR_EQUAL_TO)]
#[case("lt", JCR_OPERATOR_LESS_THAN)]
#[case("lte", JCR_OPERATOR_LESS_THAN_OR_EQUAL_TO)]
#[case("like", JCR_OPERATOR_LIKE)]
fn testDispatchConstraintsComparison(
    #[case] method: &str,
    #[case] expected_operator: &str,
) -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let r#where = t.qb.r#where()?;
    let comparison = match method {
        "eq" => r#where.eq(),
        "neq" => r#where.neq(),
        "gt" => r#where.gt(),
        "gte" => r#where.gte(),
        "lt" => r#where.lt(),
        "lte" => r#where.lte(),
        _ => r#where.like(),
    }?;
    comparison.field("alias_1.prop_1")?.literal("foobar")?;
    let res = t.constraint(&comparison)?;
    let ConstraintKind::Comparison(comparison) = res.kind() else {
        panic!("{res:?}");
    };
    assert_eq!(
        interface(&comparison.get_operand1().kind()),
        "PropertyValue"
    );
    assert_eq!(interface(&comparison.get_operand2().kind()), "Literal");
    assert_eq!(comparison.get_operator(), expected_operator);
    Ok(())
}

#[test]
fn testDispatchConstraintsNot() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let not = t.qb.r#where()?.not()?.field_isset("alias_1.prop_1")?;
    let res = t.constraint(&not)?;
    let ConstraintKind::Not(not) = res.kind() else {
        panic!("{res:?}");
    };
    assert_eq!(interface(&not.get_constraint().kind()), "PropertyExistence");
    Ok(())
}

/// What a test case looks at in an operand: its interface, then the values
/// of its methods.
fn describe(operand: &dyn OperandInterface) -> String {
    let kind = operand.kind();
    let values = match kind {
        OperandKind::NodeLocalName(node) => node.get_selector_name().to_owned(),
        OperandKind::NodeName(node) => node.get_selector_name().to_owned(),
        OperandKind::FullTextSearchScore(node) => node.get_selector_name().to_owned(),
        OperandKind::Length(node) => describe(&**node.get_property_value()),
        OperandKind::PropertyValue(node) => {
            format!("{}.{}", node.get_selector_name(), node.get_property_name())
        }
        OperandKind::LowerCase(node) => describe(&**node.get_operand()),
        OperandKind::UpperCase(node) => describe(&**node.get_operand()),
        OperandKind::BindVariableValue(node) => node.get_bind_variable_name().to_owned(),
        OperandKind::Literal(node) => text(node.get_literal_value()),
        OperandKind::Other => String::new(),
    };
    format!("{}({values})", interface(&kind))
}

#[test]
fn testDispatchOperands() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let local_name = || NodeKind::OperandDynamicLocalName(OperandDynamicLocalName::new("alias_1"));
    for (kind, expected) in [
        // leaf
        (local_name(), "NodeLocalName(alias_1)"),
        (
            NodeKind::OperandDynamicName(OperandDynamicName::new("alias_1")),
            "NodeName(alias_1)",
        ),
        (
            NodeKind::OperandDynamicFullTextSearchScore(OperandDynamicFullTextSearchScore::new(
                "alias_1",
            )),
            "FullTextSearchScore(alias_1)",
        ),
        (
            NodeKind::OperandDynamicLength(OperandDynamicLength::new("alias_1.field")?),
            "Length(PropertyValue(alias_1.field_phpcr))",
        ),
        (
            NodeKind::OperandDynamicField(OperandDynamicField::new("alias_1.field")?),
            "PropertyValue(alias_1.field_phpcr)",
        ),
        // non-leaf
        (
            NodeKind::OperandDynamicLowerCase,
            "LowerCase(NodeLocalName(alias_1))",
        ),
        (
            NodeKind::OperandDynamicUpperCase,
            "UpperCase(NodeLocalName(alias_1))",
        ),
        // static
        (
            NodeKind::OperandStaticParameter(OperandStaticParameter::new("variable_name")),
            "BindVariableValue(variable_name)",
        ),
    ] {
        let operand = t.create_node(kind);
        if !operand.is_leaf() {
            operand.add_child(&t.create_node(local_name()))?;
        }
        let res = match t.converter.dispatch(&operand)? {
            Walked::DynamicOperand(operand) => describe(&*operand),
            Walked::StaticOperand(operand) => describe(&*operand),
            other => panic!("{other:?}"),
        };
        assert_eq!(res, expected);
    }
    Ok(())
}

/// The case `OperandStaticLiteral` of `testDispatchOperands`. The mocked
/// parent of upstream has a child of each type; this one has a name.
#[test]
fn a_literal_keeps_its_value() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let any = (None, None);
    let map = vec![
        ("operand_dynamic".into(), any),
        ("operand_static".into(), any),
    ];
    let parent = AbstractNode::new(None, custom_node("ParentNode", map, false));
    let name = NodeKind::OperandDynamicLocalName(OperandDynamicLocalName::new("alias_1"));
    parent.add_child(&AbstractNode::new(Some(&parent), name))?;
    let literal = NodeKind::OperandStaticLiteral(OperandStaticLiteral::new("literal_value"));
    let Walked::StaticOperand(operand) = t
        .converter
        .dispatch(&AbstractNode::new(Some(&parent), literal))?
    else {
        panic!("not a static operand");
    };
    assert_eq!(describe(&*operand), "Literal(literal_value)");
    Ok(())
}

fn ordering(t: &Fixture, order: &str, operand: NodeKind) -> TestResult<AbstractNode> {
    let ordering = t.create_node(NodeKind::Ordering(order.to_owned()));
    ordering.add_child(&t.create_node(operand))?;
    Ok(ordering)
}

#[test]
fn testOrderBy() -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let op = || NodeKind::OperandDynamicLocalName(OperandDynamicLocalName::new("alias_1"));
    let order_by = t.create_node(NodeKind::OrderBy);
    order_by.add_child(&ordering(&t, JCR_ORDER_ASCENDING, op())?)?;
    order_by.add_child(&ordering(&t, JCR_ORDER_ASCENDING, op())?)?;
    let order_by_add = t.create_node(NodeKind::OrderByAdd);
    order_by_add.add_child(&ordering(&t, JCR_ORDER_DESCENDING, op())?)?;

    // original adds 2 orderings
    assert_eq!(t.count(&order_by)?, 2);
    // orderByAdd adds 1 ordering, making 3
    assert_eq!(t.count(&order_by_add)?, 3);
    // redispatching orderBy resets so we only have 2 again
    assert_eq!(t.count(&order_by)?, 2);
    Ok(())
}

#[rstest]
#[case("alias_1.ok_field", None)]
#[case(
    "alias_1.nodenameProperty",
    Some(r#"Cannot use nodename property "nodenameProperty" of class "MyClassName" as a dynamic operand use "localname()" instead."#)
)]
#[case(
    "alias_1.associationfield",
    Some(r#"Cannot use association property "associationfield" of class "MyClassName" as a dynamic operand."#)
)]
fn testOrderByDynamicField(
    #[case] field: &str,
    #[case] exception_message: Option<&str>,
) -> TestResult {
    let t = set_up()?;
    t.prime_builder()?;
    let op = NodeKind::OperandDynamicField(OperandDynamicField::new(field)?);
    let order_by = t.create_node(NodeKind::OrderBy);
    order_by.add_child(&ordering(&t, JCR_ORDER_ASCENDING, op)?)?;
    if exception_message.is_some() {
        return expect_exception(INVALID_ARGUMENT_EXCEPTION, exception_message, || {
            t.count(&order_by).map(drop)
        });
    }
    assert_eq!(t.count(&order_by)?, 1);
    Ok(())
}

#[test]
fn testGetQuery() -> TestResult {
    let t = set_up()?;
    t.qb.select()?.field("alias_1.foobar")?;
    t.qb.from(Some("alias_1"))?.document("Fooar", "alias_1")?;
    t.qb.r#where()?.field_isset("alias_1.foobar")?;
    t.qb.order_by()?.asc()?.name("alias_1")?;

    let query = t.qb.get_query()?;
    let phpcr_query: &dyn Any = &**query.get_phpcr_query();
    let model = phpcr_query
        .downcast_ref::<QueryObjectModel>()
        .expect("a query object model");
    assert_eq!(interface(&model.get_source().kind()), "Selector");
    // test that we append the phpcr:class and classparents constraints
    let constraint = model.get_constraint().expect("a constraint");
    assert_eq!(interface(&constraint.kind()), "And");
    let (constraint1, constraint2) = parts(&*constraint);
    assert_eq!(interface(&constraint1.kind()), "PropertyExistence");
    assert_eq!(interface(&constraint2.kind()), "Or");
    let (class, class_parents) = parts(&*constraint2);
    for (constraint, property) in [
        (class, "phpcr:class"),
        (class_parents, "phpcr:classparents"),
    ] {
        let ConstraintKind::Comparison(comparison) = constraint.kind() else {
            panic!("{constraint:?}");
        };
        let operand1 = describe(&**comparison.get_operand1());
        assert_eq!(operand1, format!("PropertyValue(alias_1.{property})"));
        assert_eq!(describe(&**comparison.get_operand2()), "Literal(Fooar)");
    }
    assert_eq!(model.get_columns().len(), 1);
    assert_eq!(model.get_orderings().len(), 1);
    Ok(())
}

#[test]
fn testGetQueryMoreThanOneSourceNoPrimaryAlias() -> TestResult {
    let t = set_up()?;
    t.qb.from(None)?
        .join_inner()?
        .left()?
        .document("foobar", "alias_1")?
        .end()?
        .right()?
        .document("barfoo", "alias_2")?
        .end()?
        .condition()?
        .child("child_alias", "parent_alias")?
        .end()?;
    let message = "You must specify a primary alias";
    expect_exception(INVALID_ARGUMENT_EXCEPTION, Some(message), || {
        t.qb.get_query().map(drop)
    })
}
