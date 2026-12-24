//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Performance/InsertPerformanceTest.php

use std::time::{Duration, Instant};

use crate::support::prelude::*;

const COUNT: usize = 100;

#[test]
fn testInsertDocuments() -> TestResult {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let start = Instant::now();
    for _ in 0..COUNT {
        let user = new("Doctrine\\Tests\\Models\\CMS\\CmsUser", &[])?;
        user.assign("name", "Benjamin")?;
        user.assign("username", "beberlei")?;
        user.assign("status", "active")?;
        dm.persist(&user)?;
    }
    dm.flush()?;
    let diff = start.elapsed();
    assert!(
        diff < Duration::from_secs(1),
        "Inserting {COUNT} documents shouldn't take longer than one second, took {diff:?}."
    );
    Ok(())
}
