//! Registers the namespaces and the node type that the ODM needs.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/NodeTypeRegistrator.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::SessionInterface;

use crate::translation::{LOCALE_NAMESPACE, LOCALE_NAMESPACE_URI};

const PHPCR_NAMESPACE: &str = "phpcr";
const PHPCR_NAMESPACE_URI: &str = "http://www.doctrine-project.org/projects/phpcr_odm";

/// `Doctrine\ODM\PHPCR\NodeTypeRegistrator`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NodeTypeRegistrator;

#[expect(
    clippy::unused_self,
    clippy::trivially_copy_pass_by_ref,
    reason = "a method of an object in PHP"
)]
impl NodeTypeRegistrator {
    /// `registerNodeTypes()`: registers `phpcr:managed` and the namespace
    /// of the translations.
    pub fn register_node_types(&self, session: &dyn SessionInterface) -> Result<(), Thrown> {
        let cnd = format!(
            "// register phpcr_locale namespace
<{LOCALE_NAMESPACE}='{LOCALE_NAMESPACE_URI}'>
// register phpcr namespace
<{PHPCR_NAMESPACE}='{PHPCR_NAMESPACE_URI}'>
[phpcr:managed]
mixin
- phpcr:class (STRING)
- phpcr:classparents (STRING) multiple"
        );
        session
            .get_workspace()?
            .get_node_type_manager()?
            .register_node_types_cnd(&cnd, true)
            .map(drop)
    }
}
