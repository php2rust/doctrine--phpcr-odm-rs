//! What the nodes without children have in common.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Query/Builder/AbstractLeafNode.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::exception::RuntimeException;

/// `explodeField()`: the alias and the name of `alias.field`.
///
/// # Errors
///
/// `RuntimeException` for another form.
pub(super) fn explode_field(field: &str) -> Result<(String, String), Thrown> {
    match field.split_once('.') {
        Some((alias, name)) if !name.contains('.') => Ok((alias.to_owned(), name.to_owned())),
        _ => Err(RuntimeException::thrown(format!(
            "Invalid field specification, expected string like \"[alias].[field_name]\", got \"{field}\""
        ))),
    }
}
