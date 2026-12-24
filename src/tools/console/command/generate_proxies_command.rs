//! Declares the proxy classes.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/GenerateProxiesCommand.php

use std::fs;
use std::path::Path;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Value;
use php2rs_compatibility_tools::value::constants::PHP_EOL;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::OPTIONAL;
use symfony_console::input::input_option::{Shortcut, VALUE_IS_ARRAY, VALUE_REQUIRED};
use symfony_console::output::output::OutputInterface;

use crate::mapping::class_metadata_factory::downcast;
use crate::tools::console::helper::DocumentManagerHelper;
use crate::tools::console::{MetadataFilter, error, text, texts};

const HELP: &str = r"Generates proxy classes for entity classes.";

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\GenerateProxiesCommand`: makes the proxy
/// classes. They need no files here, so the directory stays empty.
#[derive(Debug, Clone, Copy, Default)]
pub struct GenerateProxiesCommand;

impl GenerateProxiesCommand {
    /// The command.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command() -> Result<Command> {
        Command::with_handler(Self, None)
    }
}

impl CommandHandler for GenerateProxiesCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\GenerateProxiesCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:generate-proxies")?
            .set_description("Generates proxy classes for document classes.")
            .add_option(
                "filter",
                Shortcut::None,
                Some(VALUE_REQUIRED | VALUE_IS_ARRAY),
                "A string pattern used to match entities that should be processed.",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_argument(
                "dest-path",
                Some(OPTIONAL),
                "The path to generate your proxy classes. If none is provided, the path from the configuration will be used.",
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
        let document_manager = DocumentManagerHelper::document_manager_of(command)?;
        let filter = texts(&input.get_option("filter")?);
        let metadatas = document_manager
            .get_metadata_factory()
            .get_all_metadata()
            .and_then(|metadatas| {
                metadatas
                    .iter()
                    .map(|metadata| downcast(Arc::clone(metadata)))
                    .collect()
            })
            .and_then(|metadatas| MetadataFilter::filter(metadatas, &filter))
            .map_err(ConsoleError::Thrown)?;

        let configured = document_manager.get_configuration().get_proxy_dir();
        let dest_path = match input.get_argument("dest-path")? {
            Value::Null => configured.clone(),
            path => text(&path),
        };
        if !Path::new(&dest_path).is_dir() && fs::create_dir_all(&dest_path).is_err() {
            return Err(error(
                "RuntimeException",
                format!("Directory \"{dest_path}\" was not created"),
            ));
        }
        let Ok(dest_path) = fs::canonicalize(&dest_path) else {
            return Err(error(
                "InvalidArgumentException",
                format!(
                    "Proxies destination directory '<info>{configured}</info>' does not exist."
                ),
            ));
        };
        let is_writable =
            fs::metadata(&dest_path).is_ok_and(|metadata| !metadata.permissions().readonly());
        let dest_path = dest_path.to_string_lossy();
        if !is_writable {
            return Err(error(
                "InvalidArgumentException",
                format!(
                    "Proxies destination directory '<info>{dest_path}</info>' does not have write permissions."
                ),
            ));
        }

        if metadatas.is_empty() {
            output.write(&format!("No Metadata Classes to process.{PHP_EOL}"))?;
            return Ok(0);
        }
        for metadata in &metadatas {
            output.write(&format!(
                "Processing entity \"<info>{}</info>\"{PHP_EOL}",
                metadata.info().name
            ))?;
        }
        document_manager
            .get_proxy_factory()
            .generate_proxy_classes(&metadatas, Some(&dest_path))
            .map_err(ConsoleError::Thrown)?;
        output.write(&format!(
            "{PHP_EOL}Proxy classes generated to \"<info>{dest_path}</INFO>\"{PHP_EOL}"
        ))?;
        Ok(0)
    }
}
