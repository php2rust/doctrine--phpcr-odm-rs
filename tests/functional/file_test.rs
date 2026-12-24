//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/FileTest.php

use crate::support::prelude::*;

const FILE_TEST_OBJ: &str = "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\FileTestObj";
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
    let parent = new(FILE_TEST_OBJ, &[])?;
    parent.assign("file", new(FILE, &[])?)?;
    parent.assign("id", "/functional/filetest")?;
    parent
        .read("file")?
        .invoke("setFileContentFromFilesystem", &[Value::from(FOO)])?;
    t.dm.persist(&parent)?;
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

#[test]
fn testCreateFromString() -> TestResult {
    let t = set_up()?;
    let parent = new(FILE_TEST_OBJ, &[])?;
    parent.assign("file", new(FILE, &[])?)?;
    parent.assign("id", "/functional/filetest")?;
    parent.read("file")?.invoke(
        "setFileContent",
        &[Value::from("Lorem ipsum dolor sit amet")],
    )?;
    t.dm.persist(&parent)?;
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
    let binary = t
        .node
        .get_node("filetest")?
        .get_node("file")?
        .get_node("jcr:content")?
        .get_property("jcr:data")?
        .get_binary()?;
    let content = stream_contents(binary);
    assert_equals("Lorem ipsum dolor sit amet", &content);
    Ok(())
}

#[test]
#[cfg_attr(not(unix), ignore = "fstat() has PHP's answer only on Unix")]
fn testCreatedDate() -> TestResult {
    let t = set_up()?;
    let parent = new(FILE_TEST_OBJ, &[])?;
    parent.assign("file", new(FILE, &[])?)?;
    parent.assign("id", "/functional/filetest")?;
    parent
        .read("file")?
        .invoke("setFileContentFromFilesystem", &[Value::from(FOO)])?;
    t.dm.persist(&parent)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let file = t.dm.find(FILE, "/functional/filetest/file")?;
    assert!(!file.is_null());
    assert!(!file.invoke("getCreated", &[])?.is_null());
    Ok(())
}
