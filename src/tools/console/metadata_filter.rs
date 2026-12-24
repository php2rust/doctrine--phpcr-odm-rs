//! Keeps the metadata of the classes with a matching name.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/MetadataFilter.php

use std::sync::Arc;

use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::Thrown;

use crate::mapping::ClassMetadata;

/// `Doctrine\ODM\PHPCR\Tools\Console\MetadataFilter`.
///
/// In PHP it is an iterator too, which counts the metadata before the
/// filter. Here it has only its function.
#[derive(Debug, Clone, Copy)]
pub struct MetadataFilter;

impl MetadataFilter {
    /// `MetadataFilter::filter()`: the metadata whose class name matches one
    /// of the patterns, or all without a pattern.
    ///
    /// # Errors
    ///
    /// `RuntimeException` for a wrong pattern.
    pub fn filter(
        metadatas: Vec<Arc<ClassMetadata>>,
        filter: &[String],
    ) -> Result<Vec<Arc<ClassMetadata>>, Thrown> {
        if filter.is_empty() {
            return Ok(metadatas);
        }
        let mut kept = Vec::new();
        for metadata in metadatas {
            if matches_any(&metadata.info().name, filter)? {
                kept.push(metadata);
            }
        }
        Ok(kept)
    }
}

fn matches_any(name: &str, filter: &[String]) -> Result<bool, Thrown> {
    for filter in filter {
        let error = || {
            Thrown::new(
                "RuntimeException",
                format!("Error while evaluating regex '/{filter}/'."),
                0,
            )
        };
        let pattern = Pcre::new(format!("/{filter}/").as_bytes()).map_err(|_| error())?;
        if pattern.is_match(name.as_bytes()).map_err(|_| error())? {
            return Ok(true);
        }
    }
    Ok(false)
}
