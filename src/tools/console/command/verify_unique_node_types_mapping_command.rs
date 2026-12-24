//! Checks that unique node types are unique.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/VerifyUniqueNodeTypesMappingCommand.php

use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::{OutputInterface, VERBOSITY_DEBUG};

use crate::tools::console::helper::DocumentManagerHelper;
use crate::tools::helper::UniqueNodeTypeHelper;

const HELP: &str = r"The <info>%command.name%</info> command checks all mapped PHPCR-ODM documents
and verifies that any claiming to use unique node types are truly unique.";

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\VerifyUniqueNodeTypesMappingCommand`: checks the node types of all documents.
#[derive(Debug, Clone, Copy, Default)]
pub struct VerifyUniqueNodeTypesMappingCommand;

impl VerifyUniqueNodeTypesMappingCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for VerifyUniqueNodeTypesMappingCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\VerifyUniqueNodeTypesMappingCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:mapping:verify-unique-node-types")?
            .set_description(
                "Verify that documents claiming to have unique node types are truly unique",
            )
            .set_help(HELP);
        Ok(())
    }

    fn execute(
        &mut self,
        command: &mut Command,
        _input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let document_manager = DocumentManagerHelper::document_manager_of(command)?;
        let debug_information = UniqueNodeTypeHelper
            .check_node_type_mappings(&*document_manager)
            .map_err(ConsoleError::Thrown)?;
        if output.get_verbosity() >= VERBOSITY_DEBUG {
            for (class_name, debug) in debug_information {
                output.writeln(&format!(
                    "The document <info>{class_name}</info> uses {}node type <info>{}</info>",
                    if debug.unique_node_type {
                        "<comment>uniquely mapped</comment> "
                    } else {
                        ""
                    },
                    debug.node_type
                ))?;
            }
        }
        Ok(0)
    }
}
