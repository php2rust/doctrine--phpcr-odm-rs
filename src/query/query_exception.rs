//! A query was used in a wrong way, or its result is not as expected.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/QueryException.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::phpcr_exception_interface::exception_class;

exception_class! {
    /// `Doctrine\ODM\PHPCR\Query\QueryException`.
    QueryException, "Doctrine\\ODM\\PHPCR\\Query\\QueryException", "Doctrine\\ODM\\PHPCR\\PHPCRException"
}

impl QueryException {
    /// The number is not one of the `HYDRATE_` constants.
    pub fn hydration_mode_not_known(hydration_mode: i64) -> Thrown {
        Self::thrown(format!(
            "Hydration mode \"{hydration_mode}\" not recognized, must be the value of one of the Doctrine\\ODM\\PHPCR\\Query::HYDRATE_ constants"
        ))
    }

    /// The query gave more than one result.
    pub fn non_unique_result() -> Thrown {
        Self::thrown("Expected unique result")
    }
}
