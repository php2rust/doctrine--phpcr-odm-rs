//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/PropertyNameTest.php

use crate::support::prelude::*;

const TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestObj";

struct Fixture {
    r#type: &'static str,
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let r#type = TEST_OBJ;
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    Ok(Fixture { r#type, dm, node })
}

#[test]
fn testPropertyname() -> TestResult {
    let t = set_up()?;
    let doc = new(TEST_OBJ, &[])?;
    doc.assign("id", "/functional/pn")?;
    doc.assign("name", "Testname")?;
    doc.assign("othername", "Testothername")?;
    t.dm.persist(&doc)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.node.get_node("pn")?.has_property("name")?);
    assert!(t.node.get_node("pn")?.has_property("myname")?);
    let doc = t.dm.find(t.r#type, "/functional/pn")?;
    assert!(!doc.read("name")?.is_null());
    assert_equals("Testname", doc.read("name")?);
    assert!(!doc.read("othername")?.is_null());
    assert_equals("Testothername", doc.read("othername")?);
    Ok(())
}
