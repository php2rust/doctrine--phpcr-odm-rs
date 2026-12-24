//! Shows the mapped documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/InfoDoctrineCommand.php

use php2rs_compatibility_tools::value::Thrown;
use php2rs_phpcr_phpcr::ExceptionClass;
use symfony_console::application::Application;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::formatter::output_formatter::OutputFormatter;
use symfony_console::input::input::Input;
use symfony_console::output::output::{OutputInterface, VERBOSITY_QUIET, VERBOSITY_VERBOSE};

use crate::mapping::MappingException;
use crate::tools::console::error;
use crate::tools::console::helper::DocumentManagerHelper;

const HELP: &str = r"The <info>%command.name%</info> shows basic information about which
documents exist and possibly if their mapping information contains errors or
not.

<info>php app/console doctrine:phpcr:mapping:info</info>";

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\InfoDoctrineCommand`: shows the mapped documents, and the errors of their mapping.
#[derive(Debug, Clone, Copy, Default)]
pub struct InfoDoctrineCommand;

impl InfoDoctrineCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for InfoDoctrineCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\InfoDoctrineCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:mapping:info")?
            .set_description("Shows basic information about all mapped documents")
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
        let class_names = document_manager
            .get_configuration()
            .get_metadata_driver_impl()
            .map(|driver| driver.get_all_class_names())
            .transpose()
            .map_err(ConsoleError::Thrown)?
            .unwrap_or_default();
        if class_names.is_empty() {
            return Err(error(
                "LogicException",
                "You do not have any mapped Doctrine PHPCR ODM documents according to the current configuration. If you have entities or mapping files you should check your mapping configuration for errors.",
            ));
        }
        output.writeln(&format!(
            "Found <info>{}</info> documents mapped in document manager:",
            class_names.len()
        ))?;
        let mut failure = false;
        for class_name in class_names {
            let error = match document_manager.get_document_metadata(&class_name) {
                Ok(_) => {
                    output.writeln(&format!("<info>[OK]</info>   {class_name}"))?;
                    continue;
                }
                Err(error) if MappingException::is_class_of(&error) => error,
                Err(error) => return Err(ConsoleError::Thrown(error)),
            };
            output.writeln(&format!("<error>[FAIL]</error> {class_name}"))?;
            output.writeln(&format!(
                "<comment>{}</comment>",
                error.message.to_string_lossy()
            ))?;
            if output.get_verbosity() >= VERBOSITY_VERBOSE && command.get_application().is_some() {
                render_throwable(command, error, output)?;
            }
            output.writeln("")?;
            failure = true;
        }
        Ok(i64::from(failure))
    }
}

/// `$application->renderThrowable()`: a command has only a handle of its
/// application, so this adds the synopsis of the running command here.
fn render_throwable(
    command: &mut Command,
    error: Thrown,
    output: &mut dyn OutputInterface,
) -> Result<()> {
    Application::default().render_throwable(&ConsoleError::Thrown(error), output)?;
    output.write_messages(
        &[
            &format!(
                "<info>{}</info>",
                OutputFormatter::escape(&command.get_synopsis(false))
            ),
            "",
        ],
        true,
        VERBOSITY_QUIET,
    )
}
