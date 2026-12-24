//! Gives the commands the document manager.
//!
//! In PHP this class extends the `PhpcrHelper`, and one object is the
//! helper `phpcr` for the commands of both packages. The commands of
//! phpcr-utils need its own `PhpcrHelper` here, so there are two helpers:
//! `phpcr`, and this one as `dm`, the name that upstream's `cli-config.php`
//! gives it. [`DocumentManagerHelper::helper_set`] makes both.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Helper/DocumentManagerHelper.php

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use php2rs_phpcr_phpcr::SessionInterface;
use php2rs_phpcr_phpcr_utils::console::helper::{PhpcrConsoleDumperHelper, PhpcrHelper};
use symfony_console::command::command::Command;
use symfony_console::exception::Result;
use symfony_console::helper::helper_set::{HelperInterface, HelperSet};
use symfony_console::helper::question_helper::QuestionHelper;

use crate::document_manager_interface::DocumentManagerInterface;
use crate::tools::console::error;

const NAME: &str = "dm";

/// `Doctrine\ODM\PHPCR\Tools\Console\Helper\DocumentManagerHelper`.
pub struct DocumentManagerHelper {
    session: Arc<dyn SessionInterface>,
    dm: Arc<dyn DocumentManagerInterface>,
}

impl fmt::Debug for DocumentManagerHelper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentManagerHelper")
            .field("session", &self.session)
            .finish_non_exhaustive()
    }
}

impl DocumentManagerHelper {
    /// `new DocumentManagerHelper($session, $dm)`: the session is by default
    /// the one of the document manager.
    pub fn new(
        session: Option<Arc<dyn SessionInterface>>,
        dm: Arc<dyn DocumentManagerInterface>,
    ) -> Self {
        Self {
            session: session.unwrap_or_else(|| dm.get_phpcr_session()),
            dm,
        }
    }

    /// The helpers that `cli-config.php` makes: this one, and those that the
    /// commands of phpcr-utils use.
    pub fn helper_set(self) -> HelperSet {
        let mut set = HelperSet::default();
        set.set(
            Arc::new(PhpcrHelper::new(self.get_session())),
            Some("phpcr"),
        );
        set.set(
            Arc::new(PhpcrConsoleDumperHelper::new()),
            Some("phpcr_console_dumper"),
        );
        set.set(Arc::new(QuestionHelper::new()), Some("question"));
        set.set(Arc::new(self), None);
        set
    }

    /// `getSession()`.
    pub fn get_session(&self) -> Arc<dyn SessionInterface> {
        Arc::clone(&self.session)
    }

    /// `getDocumentManager()`.
    pub fn get_document_manager(&self) -> Arc<dyn DocumentManagerInterface> {
        Arc::clone(&self.dm)
    }

    /// The document manager for a command.
    pub(crate) fn document_manager_of(
        command: &Command,
    ) -> Result<Arc<dyn DocumentManagerInterface>> {
        let helper: Arc<dyn Any + Send + Sync> = command.get_helper(NAME)?;
        helper
            .downcast::<Self>()
            .map(|helper| helper.get_document_manager())
            .map_err(|_| error("AssertionError", "dm must be the DocumentManagerHelper"))
    }
}

impl HelperInterface for DocumentManagerHelper {
    fn get_name(&self) -> &'static str {
        NAME
    }
}
