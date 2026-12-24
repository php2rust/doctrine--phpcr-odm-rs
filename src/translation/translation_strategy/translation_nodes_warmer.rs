//! A strategy that can load the nodes of the translations before their use.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Translation/TranslationStrategy/TranslationNodesWarmer.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::{NamedIter, NodeInterface, SessionInterface};

/// `Doctrine\ODM\PHPCR\Translation\TranslationStrategy\TranslationNodesWarmer`.
pub trait TranslationNodesWarmer {
    /// Gets the nodes that have the translations of `nodes`, in one call.
    fn get_translations_for_nodes(
        &self,
        nodes: &[Arc<dyn NodeInterface>],
        locales: &[String],
        session: &dyn SessionInterface,
    ) -> Result<NamedIter<Arc<dyn NodeInterface>>, Thrown>;
}
