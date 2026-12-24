//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Query/QueryTest.php

use php2rs_doctrine_phpcr_odm::query::{HYDRATE_DOCUMENT, HYDRATE_PHPCR, Query, QueryResult};
use php2rs_phpcr_phpcr::items;
use php2rs_phpcr_phpcr::mocks::{MockQuery, MockQueryResult, MockRow, MockSession};
use php2rs_phpcr_phpcr::query::{QueryInterface, QueryResultInterface, RowInterface};

use crate::support::prelude::*;

const QUERY_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Query\\QueryException";
const NO_RESULT_EXCEPTION: &str = "Doctrine\\ODM\\PHPCR\\Query\\NoResultException";
const GENERIC: &str = "Doctrine\\ODM\\PHPCR\\Document\\Generic";
const FOLDER: &str = "Doctrine\\ODM\\PHPCR\\Document\\Folder";

// The mocks of upstream give the text `ok` for a document, and an array for
// a PHPCR result. Here the documents are those of nodes in a session, and a
// PHPCR result is a `QueryResultInterface`.

/// A result with a row for each path.
fn result(
    paths: &'static [&'static str],
    alias: Option<&'static str>,
) -> Arc<dyn QueryResultInterface> {
    let mut result = MockQueryResult::new();
    result.expect_get_rows().returning(move || {
        let row = |path: &&'static str| {
            let path = *path;
            let mut row = MockRow::new();
            row.expect_get_path()
                .withf(move |selector| *selector == alias)
                .returning(move |_| Ok(Some(path.to_owned())));
            Arc::new(row) as Arc<dyn RowInterface>
        };
        Ok(items(paths.iter().map(row).collect()))
    });
    Arc::new(result)
}

/// A query that runs `times` times.
fn phpcr_query(
    times: usize,
    paths: &'static [&'static str],
    alias: Option<&'static str>,
) -> MockQuery {
    let mut query = MockQuery::new();
    query
        .expect_execute()
        .times(times)
        .returning(move || Ok(result(paths, alias)));
    query
}

/// A manager whose session has the nodes `/ok1` and `/ok2`.
fn manager() -> TestResult<Dm> {
    let dm = create_document_manager()?;
    let session = dm.get_phpcr_session();
    NodeHelper::create_path(&*session, "/ok1")?;
    NodeHelper::create_path(&*session, "/ok2")?;
    Ok(dm)
}

/// A query that no test runs.
fn idle_query() -> TestResult<Query> {
    let dm = mock_manager(MockSession::new())?;
    Ok(Query::new(Arc::new(MockQuery::new()), &dm.0, None))
}

/// The class and the path of the first document.
fn first(dm: &Dm, result: QueryResult) -> TestResult<(String, String)> {
    let first = result.into_documents().expect("documents").first();
    Ok((class_of(&first), dm.get_document_id(&first)?))
}

#[test]
fn testGetSetHydrationMode() -> TestResult {
    let query = idle_query()?;
    query.set_hydration_mode(HYDRATE_PHPCR)?;
    assert_eq!(query.get_hydration_mode(), HYDRATE_PHPCR);
    Ok(())
}

#[test]
fn testGetSetParameters() -> TestResult {
    let query = idle_query()?;
    for [one, two] in [["bar", "foo"], ["far", "boo"]] {
        let parameters = map([(two, Value::from(one)), (one, Value::from(two))]);
        query.set_parameters(array(&parameters));
        assert_equals(parameters, Value::Array(query.get_parameters()));
    }
    Ok(())
}

#[test]
fn testGetSetParameter() -> TestResult {
    let query = idle_query()?;
    query.set_parameter("foo", "bar");
    assert_equals("bar", query.get_parameter("foo"));
    assert!(query.get_parameter("boo").is_null());
    Ok(())
}

#[test]
fn testExecuteHydrateNone() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let ok = result(&[], None);
    let answer = Arc::clone(&ok);
    let mut phpcr_query = MockQuery::new();
    phpcr_query
        .expect_execute()
        .times(1)
        .returning(move || Ok(Arc::clone(&answer)));
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    let res = query.execute(None, Some(HYDRATE_PHPCR))?;
    assert!(Arc::ptr_eq(&res.into_phpcr().expect("a PHPCR result"), &ok));
    Ok(())
}

#[rstest]
fn testExecuteHydrateDocument() -> TestResult {
    hydrates_documents(None)
}

#[test]
fn testExecuteHydrateDocumentWithAlias() -> TestResult {
    hydrates_documents(Some("a"))
}

fn hydrates_documents(alias: Option<&'static str>) -> TestResult {
    let dm = manager()?;
    let query = Query::new(Arc::new(phpcr_query(2, &["/ok1"], alias)), &dm.0, alias);
    let ok = (GENERIC.to_owned(), "/ok1".to_owned());
    assert_eq!(first(&dm, query.execute(None, None)?)?, ok);
    assert_eq!(
        first(&dm, query.execute(None, Some(HYDRATE_DOCUMENT))?)?,
        ok
    );
    Ok(())
}

#[test]
fn testExecuteHydrateUnknown() -> TestResult {
    let query = idle_query()?;
    expect_exception(QUERY_EXCEPTION, None, || {
        query.execute(None, Some(42)).map(drop)
    })
}

#[test]
fn testExecuteParameters() -> TestResult {
    let dm = manager()?;
    let mut phpcr_query = phpcr_query(1, &[], None);
    for (key, value) in [("kfoo", "bar"), ("kbar", "foo")] {
        phpcr_query
            .expect_bind_value()
            .withf(move |name, bound| name == key && bound.identical(&Value::from(value)))
            .times(1)
            .returning(|_, _| Ok(()));
    }
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    let parameters = map([("kfoo", Value::from("bar")), ("kbar", Value::from("foo"))]);
    query.execute(Some(array(&parameters)), None).map(drop)
}

#[test]
fn testExecuteMaxResults() -> TestResult {
    let dm = manager()?;
    let mut phpcr_query = phpcr_query(1, &[], None);
    phpcr_query
        .expect_set_limit()
        .withf(|limit| *limit == 5)
        .times(1)
        .returning(|_| Ok(()));
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    query.set_max_results(5);
    query.execute(None, None).map(drop)
}

#[test]
fn testExecuteFirstResult() -> TestResult {
    let dm = manager()?;
    let mut phpcr_query = phpcr_query(1, &[], None);
    phpcr_query
        .expect_set_offset()
        .withf(|offset| *offset == 5)
        .times(1)
        .returning(|_| Ok(()));
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    query.set_first_result(5);
    query.execute(None, None).map(drop)
}

#[test]
fn testGetResult() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let query = Query::new(Arc::new(phpcr_query(1, &[], None)), &dm.0, None);
    query.get_result(HYDRATE_PHPCR)?;
    assert_eq!(query.get_hydration_mode(), HYDRATE_PHPCR);
    Ok(())
}

#[test]
fn testGetPhpcrNodeResult() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let query = Query::new(Arc::new(phpcr_query(1, &[], None)), &dm.0, None);
    query.get_phpcr_node_result()?;
    assert_eq!(query.get_hydration_mode(), HYDRATE_PHPCR);
    Ok(())
}

/// A query for the documents with the paths, run one time.
fn documents_query(dm: &Dm, paths: &'static [&'static str]) -> Query {
    Query::new(Arc::new(phpcr_query(1, paths, None)), &dm.0, None)
}

#[test]
fn testGetOneOrNullResultNoResults() -> TestResult {
    let dm = manager()?;
    assert!(
        documents_query(&dm, &[])
            .get_one_or_null_result(None)?
            .is_none()
    );
    Ok(())
}

#[test]
fn testGetOneOrNullResultWithOneResult() -> TestResult {
    let dm = manager()?;
    let res = documents_query(&dm, &["/ok1"]).get_one_or_null_result(None)?;
    let res = Value::Object(res.expect("a document"));
    assert_eq!(dm.get_document_id(&res)?, "/ok1");
    Ok(())
}

#[test]
fn testGetOneOrNullResultWithTwoResults() -> TestResult {
    let dm = manager()?;
    let query = documents_query(&dm, &["/ok1", "/ok2"]);
    expect_exception(QUERY_EXCEPTION, None, || {
        query.get_one_or_null_result(None).map(drop)
    })
}

#[test]
fn testGetSingleResultNoResult() -> TestResult {
    let dm = manager()?;
    let query = documents_query(&dm, &[]);
    expect_exception(NO_RESULT_EXCEPTION, None, || {
        query.get_single_result(None).map(drop)
    })
}

#[test]
fn testGetSingleResultWithOneResult() -> TestResult {
    let dm = manager()?;
    let res = Value::Object(documents_query(&dm, &["/ok1"]).get_single_result(None)?);
    assert_eq!(dm.get_document_id(&res)?, "/ok1");
    Ok(())
}

#[test]
fn testGetSingleResultWithTwoResults() -> TestResult {
    let dm = manager()?;
    let query = documents_query(&dm, &["/ok1", "/ok2"]);
    expect_exception(QUERY_EXCEPTION, None, || {
        query.get_single_result(None).map(drop)
    })
}

#[test]
fn testGetSetMaxResults() -> TestResult {
    let query = idle_query()?;
    query.set_max_results(5);
    assert_eq!(query.get_max_results(), Some(5));
    Ok(())
}

#[test]
fn testGetSetFirstResult() -> TestResult {
    let query = idle_query()?;
    query.set_first_result(5);
    assert_eq!(query.get_first_result(), Some(5));
    Ok(())
}

#[test]
fn testGetStatement() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let mut phpcr_query = MockQuery::new();
    phpcr_query
        .expect_get_statement()
        .times(1)
        .returning(|| Ok("foo".to_owned()));
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    assert_eq!(query.get_statement()?, "foo");
    Ok(())
}

#[test]
fn testGetLanguage() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let mut phpcr_query = MockQuery::new();
    phpcr_query
        .expect_get_language()
        .times(1)
        .returning(|| Ok("foo".to_owned()));
    let query = Query::new(Arc::new(phpcr_query), &dm.0, None);
    assert_eq!(query.get_language()?, "foo");
    Ok(())
}

#[test]
fn testGetPhpcrQuery() -> TestResult {
    let dm = mock_manager(MockSession::new())?;
    let phpcr_query: Arc<dyn QueryInterface> = Arc::new(MockQuery::new());
    let query = Query::new(Arc::clone(&phpcr_query), &dm.0, None);
    assert!(Arc::ptr_eq(query.get_phpcr_query(), &phpcr_query));
    Ok(())
}

/// The class goes to the manager: the document of a node without a class is
/// of that class.
#[test]
fn testSetDocumentClass() -> TestResult {
    let dm = manager()?;
    let query = documents_query(&dm, &["/ok1"]);
    query.set_document_class(FOLDER);
    let (class, _) = first(&dm, query.execute(None, None)?)?;
    assert_eq!(class, FOLDER);
    Ok(())
}
