//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Tools/Test/QueryBuilderTesterTest.php

use php2rs_doctrine_phpcr_odm::query::builder::NodeKind;
use php2rs_doctrine_phpcr_odm::tools::test::QueryBuilderTester;

use crate::support::prelude::*;

fn set_up() -> TestResult<QueryBuilderTester> {
    let qb = QueryBuilder::new();
    qb.r#where()?
        .and_x()?
        .eq()?
        .field("a.foo")?
        .literal("Foo")?
        .end()?
        .eq()?
        .field("a.foo")?
        .literal("Bar")?;
    Ok(QueryBuilderTester::new(qb))
}

#[test]
fn testDumpPaths() -> TestResult {
    let res = set_up()?.dump_paths(None)?;
    let expected = "\
where (Where)
where.constraint (ConstraintAndx)
where.constraint.constraint (ConstraintComparison)
where.constraint.constraint.operand_dynamic (OperandDynamicField)
where.constraint.constraint.operand_static (OperandStaticLiteral)
where.constraint.constraint (ConstraintComparison)
where.constraint.constraint.operand_dynamic (OperandDynamicField)
where.constraint.constraint.operand_static (OperandStaticLiteral)";
    assert_eq!(res, expected);
    Ok(())
}

#[test]
fn testGetNode() -> TestResult {
    let qb_tester = set_up()?;

    // test field of 2nd part of and statement
    let node = qb_tester.get_node("where[0].constraint[0].constraint[1].operand_dynamic")?;
    let NodeKind::OperandDynamicField(operand) = node.kind() else {
        panic!("{node:?}");
    };
    assert_eq!(operand.get_alias(), "a");
    assert_eq!(operand.get_field(), "foo");

    // test literal of 2nd part of and statement
    let node = qb_tester.get_node("where[0].constraint[0].constraint[1].operand_static")?;
    let NodeKind::OperandStaticLiteral(operand) = node.kind() else {
        panic!("{node:?}");
    };
    assert_equals("Bar", operand.get_value());
    Ok(())
}

#[test]
fn testGetAllNodes() -> TestResult {
    assert_eq!(set_up()?.get_all_nodes(None)?.len(), 8);
    Ok(())
}
