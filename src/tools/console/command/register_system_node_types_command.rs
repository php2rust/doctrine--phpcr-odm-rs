//! Registers the node types of the ODM.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/RegisterSystemNodeTypesCommand.php

use php2rs_compatibility_tools::value::constants::PHP_EOL;
use php2rs_phpcr_phpcr_utils::console::command::BaseCommand;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::input::Input;
use symfony_console::output::output::OutputInterface;

use crate::node_type_registrator::NodeTypeRegistrator;
use crate::phpcr_exception_interface::is_exception;

const HELP: &str = r"Register system node types in the PHPCR repository.

This command registers the node types necessary for the ODM to work.";

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\RegisterSystemNodeTypesCommand`: registers the node types of the ODM.
#[derive(Debug, Clone, Copy, Default)]
pub struct RegisterSystemNodeTypesCommand;

impl RegisterSystemNodeTypesCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for RegisterSystemNodeTypesCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\RegisterSystemNodeTypesCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:register-system-node-types")?
            .set_description("Register system node types in the PHPCR repository")
            .set_help(HELP);
        Ok(())
    }

    fn execute(
        &mut self,
        command: &mut Command,
        _input: &mut Input,
        output: &mut dyn OutputInterface,
    ) -> Result<i64> {
        let session = command.get_phpcr_session()?;
        if let Err(error) = NodeTypeRegistrator.register_node_types(&*session) {
            if !is_exception(&error) {
                return Err(ConsoleError::Thrown(error));
            }
            output.writeln(&format!(
                "<error>{}</error>",
                error.message.to_string_lossy()
            ))?;
            return Ok(1);
        }
        output.write(&format!(
            "{PHP_EOL}Successfully registered system node types.{PHP_EOL}"
        ))?;
        Ok(0)
    }
}
