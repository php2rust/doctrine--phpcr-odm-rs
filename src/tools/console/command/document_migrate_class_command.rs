//! Changes the class name in stored documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/DocumentMigrateClassCommand.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_persistence::php_reflection;
use php2rs_phpcr_phpcr_utils::console::command::NodesUpdateCommand;
use php2rs_phpcr_phpcr_utils::console::helper::NodeClosure;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::Result;
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::output::output::OutputInterface;

use crate::class_table;
use crate::tools::console::helper::DocumentManagerHelper;
use crate::tools::console::{error, text};

const HELP: &str = r#"The <info>doctrine:phpcr:docment:migrate-class</info> command migrates document
classes from the old class to the new class, updating the parent class
information too.

  <info>$ php ./app/console/phpcr doctrine:phpcr:document:migrate-class "Old\ClassName" "New\ClassName"</info>

Note that the command only changes the class meta information, but does <comment>not</comment>
validate whether the repository contains all required properties for your
document. If you have data changes, you additionally need to run a nodes update
command or similar to migrate data."#;

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\DocumentMigrateClassCommand`: changes the
/// class name of the stored documents of a class.
#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentMigrateClassCommand;

impl DocumentMigrateClassCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for DocumentMigrateClassCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\DocumentMigrateClassCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:document:migrate-class")?
            .set_description(
                "Update the class name stored in the repository, e.g. after refactoring.",
            )
            .add_argument(
                "classname",
                Some(REQUIRED),
                "Old class name (does not need to exist in current codebase",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_argument(
                "new-classname",
                Some(REQUIRED),
                "New class name (must exist in current codebase",
                Value::Null,
                SuggestedValues::None,
            )?
            .set_help(HELP);
        Ok(())
    }

    fn execute(
        &mut self,
        command: &mut Command,
        input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        // The options of the parent are not for the user, but the input needs
        // them to pass the query and the closure to the parent.
        let mut parent = NodesUpdateCommand;
        parent.configure(command)?;
        command.merge_application_definition(true)?;
        input.bind(command.get_definition().clone())?;
        let class_name = text(&input.get_argument("classname")?);
        let new_class_name = text(&input.get_argument("new-classname")?);
        class_table::register();
        if !php_reflection::class_exists(&new_class_name) {
            return Err(error(
                "Exception",
                format!("New class name \"{new_class_name}\" does not exist."),
            ));
        }

        let document_manager = DocumentManagerHelper::document_manager_of(command)?;
        let mapper = document_manager
            .get_configuration()
            .get_document_class_mapper();
        input.set_option(
            "query",
            Value::from(format!(
                "SELECT * FROM [nt:base] WHERE [phpcr:class] = \"{class_name}\""
            )),
        )?;
        let closure = NodeClosure::new(move |_, node| {
            mapper.write_metadata(&document_manager, &Arc::clone(node), &new_class_name)
        });
        input.set_option(
            "apply-closure",
            Value::Array(PhpArray::list([closure.into_value()])),
        )?;
        parent.execute(command, input, output)
    }
}
