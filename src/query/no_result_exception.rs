//! A query gave no result.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/NoResultException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Query\NoResultException`.
    NoResultException, "Doctrine\\ODM\\PHPCR\\Query\\NoResultException", "Doctrine\\ODM\\PHPCR\\Query\\QueryException"
}

impl NoResultException {
    /// `new NoResultException()`.
    pub fn new_thrown() -> Thrown {
        Self::thrown("Expected result from query, didn't get one.")
    }
}
