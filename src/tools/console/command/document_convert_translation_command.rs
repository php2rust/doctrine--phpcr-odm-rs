//! Converts the translations of stored documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Console/Command/DocumentConvertTranslationCommand.php

use std::fmt;

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr_utils::console::command::BaseCommand;
use symfony_console::command::command::{Command, CommandHandler};
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::input::SuggestedValues;
use symfony_console::input::input::Input;
use symfony_console::input::input_argument::REQUIRED;
use symfony_console::input::input_option::{Shortcut, VALUE_IS_ARRAY, VALUE_NONE, VALUE_OPTIONAL};
use symfony_console::output::output::OutputInterface;
use symfony_console::question::question::Question;

use crate::tools::console::helper::DocumentManagerHelper;
use crate::tools::console::{text, texts};
use crate::tools::helper::TranslationConverter;

const HELP: &str = r#"The <info>doctrine:phpcr:document:convert-translation</info> command migrates translations
from a previous format to the current mapping.

  <info>$ php ./app/console/phpcr doctrine:phpcr:document:convert-translation "Document\ClassName"</info>

<comment>When some fields already where translated, you need to specify which fields to convert.</comment>
Failing to do that would erase all fields already translated previously.

Note that when only some fields changed or when converting between translation strategies, you need
to specify the previous strategy. When converting to untranslated, you additionally need to specify
the fields that previously where translated."#;

/// The methods of the [`TranslationConverter`] that the command uses. A test
/// can give the command another implementation.
pub trait ConvertTranslations: Send + Sync {
    /// [`TranslationConverter::convert`].
    fn convert(
        &mut self,
        document_class: &str,
        locales: &[String],
        fields: &[String],
        previous_strategy_name: &str,
    ) -> Result<bool, Thrown>;

    /// [`TranslationConverter::get_last_notices`].
    fn get_last_notices(&self) -> &IndexMap<String, String>;
}

impl ConvertTranslations for TranslationConverter {
    fn convert(
        &mut self,
        document_class: &str,
        locales: &[String],
        fields: &[String],
        previous_strategy_name: &str,
    ) -> Result<bool, Thrown> {
        Self::convert(
            self,
            document_class,
            locales,
            fields,
            Some(previous_strategy_name),
        )
    }

    fn get_last_notices(&self) -> &IndexMap<String, String> {
        Self::get_last_notices(self)
    }
}

/// `Doctrine\ODM\PHPCR\Tools\Console\Command\DocumentConvertTranslationCommand`:
/// converts the translations after a change of the mapping.
#[derive(Default)]
pub struct DocumentConvertTranslationCommand {
    translation_converter: Option<Box<dyn ConvertTranslations>>,
}

impl fmt::Debug for DocumentConvertTranslationCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentConvertTranslationCommand")
            .finish_non_exhaustive()
    }
}

impl DocumentConvertTranslationCommand {
    /// The command, by default with a converter for the document manager of
    /// the helper set.
    ///
    /// # Errors
    ///
    /// The errors of the console.
    pub fn command(translation_converter: Option<Box<dyn ConvertTranslations>>) -> Result<Command> {
        Command::with_handler(
            Self {
                translation_converter,
            },
            None,
        )
    }
}

impl CommandHandler for DocumentConvertTranslationCommand {
    fn class(&self) -> &'static str {
        "Doctrine\\ODM\\PHPCR\\Tools\\Console\\Command\\DocumentConvertTranslationCommand"
    }

    fn configure(&mut self, command: &mut Command) -> Result<()> {
        command
            .set_name("doctrine:phpcr:document:convert-translation")?
            .set_description("Convert fields to translated or back to untranslated, and between different strategies after a refactoring.")
            .add_argument(
                "classname",
                Some(REQUIRED),
                "Class that has changed translation information",
                Value::Null,
                SuggestedValues::None,
            )?
            .add_option(
                "previous-strategy",
                Shortcut::One("prev"),
                Some(VALUE_OPTIONAL),
                "Name of the previous translation strategy if there was one. Omit for converting from non-translated to translated",
                Value::from("none"),
                SuggestedValues::None,
            )?
            .add_option(
                "fields",
                Shortcut::None,
                Some(VALUE_IS_ARRAY | VALUE_OPTIONAL),
                "The fields to convert. If not specified, all fields configured as translated will be converted.",
                Value::Array(PhpArray::new()),
                SuggestedValues::None,
            )?
            .add_option(
                "locales",
                Shortcut::None,
                Some(VALUE_IS_ARRAY | VALUE_OPTIONAL),
                "Locales to copy previously untranslated fields into.",
                Value::Array(PhpArray::new()),
                SuggestedValues::None,
            )?
            .add_option(
                "force",
                Shortcut::None,
                Some(VALUE_NONE),
                "Use to bypass the confirmation dialog",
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
        let class = text(&input.get_argument("classname")?);
        let locales = texts(&input.get_option("locales")?);
        let mut force = input.get_option("force")?.is_truthy();
        if !force {
            let question = Question::confirmation(
                format!(
                    "<question>Are you sure you want to migrate translations in {class} Y/N ?</question>"
                ),
                false,
                None,
            );
            force = command
                .get_question_helper()?
                .ask(input, output, &question)?
                .is_truthy();
        }
        if !force {
            output.writeln("<error>Aborted</error>")?;
            return Ok(1);
        }

        let session = command.get_phpcr_session()?;
        let converter = match &mut self.translation_converter {
            Some(converter) => converter,
            none => none.insert(Box::new(TranslationConverter::new(
                DocumentManagerHelper::document_manager_of(command)?,
            ))),
        };
        let previous = text(&input.get_option("previous-strategy")?);
        let fields = texts(&input.get_option("fields")?);
        loop {
            let has_more = converter
                .convert(&class, &locales, &fields, &previous)
                .map_err(ConsoleError::Thrown)?;
            for (path, real_class) in converter.get_last_notices() {
                output.writeln(&format!(
                    "Document at {path} is of class {real_class} but requested to convert {class}."
                ))?;
            }
            session.save().map_err(ConsoleError::Thrown)?;
            output.write(".")?;
            if !has_more {
                break;
            }
        }
        output.writeln("")?;
        output.writeln("done")?;
        Ok(0)
    }
}
