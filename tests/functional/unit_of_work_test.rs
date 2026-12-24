//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Functional/UnitOfWorkTest.php

use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";
const CMS_ADDRESS: &str = "Doctrine\\Tests\\Models\\CMS\\CmsAddress";
const PARENT_TEST_OBJ: &str = "Doctrine\\Tests\\Models\\References\\ParentTestObj";
const PARENT_NO_NODENAME_TEST_OBJ: &str =
    "Doctrine\\Tests\\Models\\References\\ParentNoNodenameTestObj";
const EXCEPTION: &str = "Exception";
const PARENT_WITH_CHILDREN_TEST_OBJ: &str =
    "Doctrine\\Tests\\Models\\References\\ParentWithChildrenTestObj";
const COMMENT: &str = "Doctrine\\Tests\\Models\\Translation\\Comment";
const CMS_ARTICLE_FOLDER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticleFolder";
const CMS_GROUP: &str = "Doctrine\\Tests\\Models\\CMS\\CmsGroup";
const OUT_OF_BOUNDS_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Exception\\OutOfBoundsException";
const CMS_ARTICLE: &str = "Doctrine\\Tests\\Models\\CMS\\CmsArticle";
const CMS_BLOG_POST: &str = "Doctrine\\Tests\\Models\\CMS\\CmsBlogPost";
const CMS_BLOG_FOLDER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsBlogFolder";
const CMS_BLOG_INVALID_CHILD: &str = "Doctrine\\Tests\\Models\\CMS\\CmsBlogInvalidChild";

struct Fixture {
    dm: Dm,
    uow: Arc<UnitOfWork>,
}

fn set_up() -> TestResult<Fixture> {
    let dm = create_document_manager()?;
    let uow = dm.get_unit_of_work();
    reset_functional_node(&dm)?;
    Ok(Fixture { dm, uow })
}

#[test]
fn testSchedules() -> TestResult {
    let t = set_up()?;
    let user1 = new(CMS_USER, &[])?;
    user1.assign("username", "dantleech")?;
    let address = new(CMS_ADDRESS, &[])?;
    address.assign("city", "Springfield")?;
    address.assign("zip", "12354")?;
    address.assign("country", "Germany")?;
    user1.assign("address", &address)?;
    // getScheduledInserts
    t.uow.schedule_insert(&object(&user1))?;
    t.uow.compute_change_sets()?;
    let scheduled_inserts = t.uow.get_scheduled_inserts();
    assert_eq!(scheduled_inserts.len(), 2);
    assert_equals(&user1, Value::Object(Arc::clone(&scheduled_inserts[0])));
    // PHP also checks that each key is an object hash. The port gives a list.
    user1.assign("username", "leechtdan")?;
    // getScheduledUpdates
    t.uow.commit(None)?;
    t.uow.schedule_insert(&object(&user1))?;
    t.uow.compute_change_sets()?;
    let scheduled_updates = t.uow.get_scheduled_updates();
    assert_eq!(scheduled_updates.len(), 1);
    assert_equals(&user1, Value::Object(Arc::clone(&scheduled_updates[0])));

    // getScheduledRemovals
    t.uow.schedule_remove(&object(&user1))?;
    let scheduled_removals = t.uow.get_scheduled_removals();
    assert_eq!(scheduled_removals.len(), 1);
    assert_equals(&user1, Value::Object(Arc::clone(&scheduled_removals[0])));

    // getScheduledMoves
    t.uow.schedule_move(&object(&user1), "/foobar")?;
    let scheduled_moves = t.uow.get_scheduled_moves();
    assert_eq!(scheduled_moves.len(), 1);

    assert_equals(&user1, Value::Object(Arc::clone(&scheduled_moves[0].0)));
    assert_eq!(scheduled_moves[0].1, "/foobar");
    Ok(())
}

#[test]
fn testMoveParentNoNodeName() -> TestResult {
    let t = set_up()?;
    let root = t.dm.find(None, "functional")?;
    let parent1 = new(PARENT_TEST_OBJ, &[])?;
    parent1.assign("nodename", "root1")?;
    parent1.assign("name", "root1")?;
    parent1.invoke("setParentDocument", slice::from_ref(&root))?;
    let parent2 = new(PARENT_TEST_OBJ, &[])?;
    parent2.assign("name", "/root2")?;
    parent2.assign("nodename", "root2")?;
    parent2.invoke("setParentDocument", slice::from_ref(&root))?;
    let child = new(PARENT_NO_NODENAME_TEST_OBJ, &[])?;
    child.invoke("setParentDocument", slice::from_ref(&parent1))?;
    child.assign("name", "child")?;
    t.dm.persist(&parent1)?;
    t.dm.persist(&parent2)?;
    t.dm.persist(&child)?;
    t.dm.flush()?;
    child.invoke("setParentDocument", slice::from_ref(&parent2))?;
    t.dm.persist(&child)?;
    let result: TestResult = (|| {
        t.dm.flush()?;
        Ok(())
    })();
    match result {
        Err(error) if is_a(&error, EXCEPTION) => {
            panic!(
                "{}",
                "An exception has been raised moving a child node from parent1 to parent2."
            );
        }
        result => result?,
    }
    Ok(())
}

#[test]
fn testMoveChildThroughNodeNameChangeWithPreUpdateListener() -> TestResult {
    let t = set_up()?;
    // preparing
    let functional = t.dm.find(None, "functional")?;
    let root = new(PARENT_WITH_CHILDREN_TEST_OBJ, &[])?;
    root.assign("nodename", "root")?;
    root.assign("name", "root")?;
    root.invoke("setParentDocument", slice::from_ref(&functional))?;
    t.dm.persist(&root)?;
    let parent = new(PARENT_WITH_CHILDREN_TEST_OBJ, &[])?;
    parent.assign("nodename", "parent")?;
    parent.assign("name", "parent")?;
    parent.invoke("setParentDocument", slice::from_ref(&root))?;
    t.dm.persist(&parent)?;
    let child = new(PARENT_TEST_OBJ, &[])?;
    child.invoke("setParentDocument", slice::from_ref(&parent))?;
    child.assign("name", "child")?;
    child.assign("nodename", child.read("name")?)?;
    t.dm.persist(&child)?;
    let child2 = new(PARENT_TEST_OBJ, &[])?;
    child2.invoke("setParentDocument", slice::from_ref(&parent))?;
    child2.assign("name", "child2")?;
    child2.assign("nodename", child2.read("name")?)?;
    t.dm.persist(&child2)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let parent = t.dm.find(None, "/functional/root/parent")?;
    parent.read("children")?.invoke("toArray", &[])?;
    // force container init
    let child2 = t.dm.find(None, "/functional/root/parent/child2")?;
    // testing
    t.dm.get_event_manager()
        .add_event_listener(&[event::PRE_UPDATE], Arc::new(NoListener));
    child2.assign("nodename", "moved-child2")?;
    t.dm.persist(&child2)?;
    t.dm.flush()?;
    let moved_child = t.dm.find(None, "/functional/root/parent/moved-child2")?;
    assert_instance_of(PARENT_TEST_OBJ, &moved_child);
    Ok(())
}

#[test]
fn testGetScheduledReorders() -> TestResult {
    let t = set_up()?;
    assert!(t.uow.get_scheduled_reorders().is_empty());
    Ok(())
}

#[test]
fn testComputeChangeSetForTranslatableDocument() -> TestResult {
    let t = set_up()?;
    let root = t.dm.find(None, "functional")?;
    let c1 = new(COMMENT, &[])?;
    c1.assign("name", "c1")?;
    c1.assign("parent", &root)?;
    c1.invoke("setText", &[Value::from("deutsch")])?;
    t.dm.persist(&c1)?;
    t.dm.bind_translation(&c1, "de")?;
    c1.invoke("setText", &[Value::from("english")])?;
    t.dm.bind_translation(&c1, "en")?;
    t.dm.flush()?;
    let c2 = new(COMMENT, &[])?;
    c2.assign("name", "c2")?;
    c2.assign("parent", &root)?;
    c2.invoke("setText", &[Value::from("deutsch")])?;
    t.dm.persist(&c2)?;
    t.dm.bind_translation(&c2, "de")?;
    c2.invoke("setText", &[Value::from("english")])?;
    t.dm.bind_translation(&c2, "en")?;
    t.uow.compute_change_sets()?;
    assert_eq!(t.uow.get_scheduled_inserts().len(), 1);
    assert_eq!(t.uow.get_scheduled_updates().len(), 0);
    Ok(())
}

#[test]
fn testFetchingMultipleHierarchicalObjectsWithChildIdFirst() -> TestResult {
    let t = set_up()?;
    let parent = new(PARENT_TEST_OBJ, &[])?;
    parent.assign("nodename", "parent")?;
    parent.assign("name", "parent")?;
    parent.assign("parent", t.dm.find(None, "functional")?)?;
    let child = new(PARENT_TEST_OBJ, &[])?;
    child.assign("nodename", "child")?;
    child.assign("name", "child")?;
    child.assign("parent", &parent)?;
    t.dm.persist(&parent)?;
    t.dm.persist(&child)?;
    let parent_id = t.uow.get_document_id(&object(&parent))?;
    let child_id = t.uow.get_document_id(&object(&child))?;
    t.dm.flush()?;
    t.dm.clear()?;
    // this forces the objects to be loaded in an order where the $parent will become a proxy
    let documents = t.dm.find_many(PARENT_TEST_OBJ, &[child_id, parent_id])?;
    assert_count(2, &documents)?;
    let child = first(&documents)?;
    let parent = last(&documents)?;
    assert_same(child.read("parent")?, &parent);
    assert_same("parent", parent.read("nodename")?);
    Ok(())
}

#[test]
fn testRequiredClassesInvalidChildren() -> TestResult {
    let t = set_up()?;
    let article_folder = new(CMS_ARTICLE_FOLDER, &[])?;
    article_folder.assign("id", "/functional/articles")?;
    let article = new(CMS_GROUP, &[])?;
    article.assign("id", "/functional/articles/address")?;
    article.assign("name", "invalid-child")?;
    t.dm.persist(&article_folder)?;
    t.dm.persist(&article)?;
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some(
            "Document \"Doctrine\\Tests\\Models\\CMS\\CmsArticleFolder\" does not allow children of type \"Doctrine\\Tests\\Models\\CMS\\CmsGroup\". Allowed child classes \"Doctrine\\Tests\\Models\\CMS\\CmsArticle\"",
        ),
        || {
            t.dm.flush()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testRequiredClassesValidChildren() -> TestResult {
    let t = set_up()?;
    let article_folder = new(CMS_ARTICLE_FOLDER, &[])?;
    article_folder.assign("id", "/functional/articles")?;
    let article = new(CMS_ARTICLE, &[])?;
    article.assign("id", "/functional/articles/article")?;
    article.assign("topic", "greetings")?;
    article.assign("text", "Hello World")?;
    t.dm.persist(&article_folder)?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    Ok(())
}

#[test]
fn testRequiredClassesInvalidUpdate() -> TestResult {
    let t = set_up()?;
    let article_folder = new(CMS_ARTICLE_FOLDER, &[])?;
    article_folder.assign("id", "/functional/articles")?;
    let article = new(CMS_GROUP, &[])?;
    article.assign("id", "/functional/address")?;
    article.assign("name", "invalid-child")?;
    t.dm.persist(&article_folder)?;
    t.dm.persist(&article)?;
    t.dm.flush()?;
    t.dm.move_to(&article, "/functional/articles/address")?;
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some(
            "Document \"Doctrine\\Tests\\Models\\CMS\\CmsArticleFolder\" does not allow children of type \"Doctrine\\Tests\\Models\\CMS\\CmsGroup\". Allowed child classes \"Doctrine\\Tests\\Models\\CMS\\CmsArticle\"",
        ),
        || {
            t.dm.flush()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testRequiredClassesAddToChildrenValid() -> TestResult {
    let t = set_up()?;
    let post = new(CMS_BLOG_POST, &[])?;
    post.assign("name", "hello")?;
    let post_folder = new(CMS_BLOG_FOLDER, &[])?;
    post_folder.assign("id", "/functional/posts")?;
    post_folder.assign("posts", array_collection(list([post])))?;
    t.dm.persist(&post_folder)?;
    t.dm.flush()?;
    Ok(())
}

#[test]
fn testRequiredClassesAddToChildrenInvalid() -> TestResult {
    let t = set_up()?;
    let post = new(CMS_BLOG_INVALID_CHILD, &[])?;
    post.assign("name", "hello")?;
    let post_folder = new(CMS_BLOG_FOLDER, &[])?;
    post_folder.assign("id", "/functional/posts")?;
    post_folder.assign("posts", array_collection(list([post])))?;
    t.dm.persist(&post_folder)?;
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some(
            "Document \"Doctrine\\Tests\\Models\\CMS\\CmsBlogFolder\" does not allow children of type \"Doctrine\\Tests\\Models\\CMS\\CmsBlogInvalidChild\". Allowed child classes \"Doctrine\\Tests\\Models\\CMS\\CmsBlogPost\"",
        ),
        || {
            t.dm.flush()?;
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn testRequiredClassesAddToChildrenInvalidOnUpdate() -> TestResult {
    let t = set_up()?;
    let post = new(CMS_BLOG_POST, &[])?;
    post.assign("name", "hello")?;
    let post_folder = new(CMS_BLOG_FOLDER, &[])?;
    post_folder.assign("id", "/functional/posts")?;
    post_folder.assign("posts", array_collection(list([post])))?;
    t.dm.persist(&post_folder)?;
    t.dm.flush()?;
    t.dm.clear()?;
    let post_folder = t.dm.find(None, "/functional/posts")?;
    let post = new(CMS_BLOG_INVALID_CHILD, &[])?;
    post.assign("name", "wolrd")?;
    post_folder
        .read("posts")?
        .invoke("add", slice::from_ref(&post))?;
    t.dm.persist(&post_folder)?;
    expect_exception(
        OUT_OF_BOUNDS_EXCEPTION,
        Some(
            "Document \"Doctrine\\Tests\\Models\\CMS\\CmsBlogFolder\" does not allow children of type \"Doctrine\\Tests\\Models\\CMS\\CmsBlogInvalidChild\". Allowed child classes \"Doctrine\\Tests\\Models\\CMS\\CmsBlogPost\"",
        ),
        || {
            t.dm.flush()?;
            Ok(())
        },
    )?;
    Ok(())
}

/// Upstream uses an anonymous `EventSubscriber` without behaviour.
struct NoListener;

impl EventListener for NoListener {
    fn call(&self, _event_name: &str, _event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        Ok(())
    }
}
