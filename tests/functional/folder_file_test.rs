//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/FolderFileTest.php

use crate::support::prelude::*;

const FOLDER: &str = "Doctrine\\ODM\\PHPCR\\Document\\Folder";
const FILE: &str = "Doctrine\\ODM\\PHPCR\\Document\\File";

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
fn testCreateManual() -> TestResult {
    let t = set_up()?;
    let folder = new(FOLDER, &[])?;
    folder.invoke("setId", &[Value::from("/functional/folder")])?;
    let file = new(FILE, &[])?;
    file.invoke("setId", &[Value::from("/functional/folder/file")])?;
    file.invoke(
        "setFileContent",
        &[Value::from("Lorem ipsum dolor sit amet")],
    )?;
    t.dm.persist(&folder)?;
    t.dm.persist(&file)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert_folder_and_file(&t.node)?;
    Ok(())
}

#[test]
fn testCreateCascade() -> TestResult {
    let t = set_up()?;
    let folder = new(FOLDER, &[])?;
    folder.invoke("setId", &[Value::from("/functional/folder")])?;
    let file = new(FILE, &[])?;
    file.invoke(
        "setFileContent",
        &[Value::from("Lorem ipsum dolor sit amet")],
    )?;
    file.invoke("setNodename", &[Value::from("file")])?;
    folder.invoke("addChild", slice::from_ref(&file))?;
    t.dm.persist(&folder)?;
    t.dm.flush()?;
    t.dm.clear()?;
    assert_folder_and_file(&t.node)?;
    Ok(())
}

fn assert_folder_and_file(node: &Arc<dyn NodeInterface>) -> TestResult {
    assert!(node.has_node("folder")?);
    let folder = node.get_node("folder")?;
    assert!(folder.has_property("jcr:created")?);
    assert_instance_of("DateTime", folder.get_property_value("jcr:created", None)?);
    assert!(folder.has_node("file")?);
    let file = folder.get_node("file")?;
    assert!(file.has_node("jcr:content")?);
    let resource = file.get_node("jcr:content")?;
    assert!(resource.has_property("jcr:lastModified")?);
    assert_instance_of(
        "DateTime",
        resource.get_property_value("jcr:lastModified", None)?,
    );
    assert!(resource.has_property("jcr:data")?);
    let binary = file
        .get_node("jcr:content")?
        .get_property("jcr:data")?
        .get_binary()?;
    let content = stream_contents(binary);
    assert_equals("Lorem ipsum dolor sit amet", &content);
    Ok(())
}
