//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/FixPHPCR1Test.php

use crate::support::prelude::*;

const FIX_PHPCR1_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\FixPHPCR1TestObj";
const FILE: &str = "Doctrine\\ODM\\PHPCR\\Document\\File";

const FOO: &str = "tests/data/files/foo.txt";

struct Fixture {
    dm: Dm,
    node: Arc<dyn NodeInterface>,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let node = reset_functional_node(&dm)?;
    Ok(Fixture { dm, node })
}

#[test]
#[cfg_attr(not(unix), ignore = "fstat() has PHP's answer only on Unix")]
fn testCreateFromFile() -> TestResult {
    let t = set_up()?;
    let parent = new(FIX_PHPCR1_TEST_OBJ, &[])?;
    parent.assign("id", "/functional/filetest")?;
    t.dm.persist(&parent)?;
    parent.assign("file", new(FILE, &[])?)?;
    parent
        .read("file")?
        .invoke("setFileContentFromFilesystem", &[Value::from(FOO)])?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert!(t.node.get_node("filetest")?.has_node("file")?);
    assert!(
        t.node
            .get_node("filetest")?
            .get_node("file")?
            .has_node("jcr:content")?
    );
    assert!(
        t.node
            .get_node("filetest")?
            .get_node("file")?
            .get_node("jcr:content")?
            .has_property("jcr:data")?
    );
    Ok(())
}
