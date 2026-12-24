//! The commands and helpers for symfony/console.
//!
//! [`application`] gives the program of `bin/phpcrodm`.
//!
//! Upstream: doctrine/phpcr-odm bin/phpcrodm.php

pub mod command;
pub mod helper;
mod metadata_filter;

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpString, Thrown, Value};
use php2rs_phpcr_phpcr_utils::console::command as phpcr;
use symfony_console::application::Application;
use symfony_console::command::command::Command;
use symfony_console::exception::{ConsoleError, Result};
use symfony_console::helper::helper_set::HelperSet;

use self::command::{
    DocumentConvertTranslationCommand, DocumentMigrateClassCommand,
    DumpQueryBuilderReferenceCommand, GenerateProxiesCommand, InfoDoctrineCommand,
    RegisterSystemNodeTypesCommand, VerifyUniqueNodeTypesMappingCommand,
};
pub use self::metadata_filter::MetadataFilter;
use crate::version;

/// The application of `bin/phpcrodm`. `extra_commands` is
/// `$extraCommands` of `cli-config.php`, such as the command that makes the
/// tables of Jackalope.
///
/// # Errors
///
/// The errors of the console.
pub fn application(
    helper_set: Arc<HelperSet>,
    extra_commands: impl IntoIterator<Item = Command>,
) -> Result<Application> {
    let mut application = Application::new(
        "Doctrine ODM PHPCR Command Line Interface",
        version::VERSION,
    );
    application.set_catch_exceptions(true);
    application.set_helper_set(helper_set);
    let commands = [
        phpcr::NodeDumpCommand::command()?,
        phpcr::NodeMoveCommand::command()?,
        phpcr::NodeRemoveCommand::command()?,
        phpcr::NodesUpdateCommand::command()?,
        phpcr::NodeTouchCommand::command()?,
        phpcr::NodeTypeListCommand::command()?,
        phpcr::NodeTypeRegisterCommand::command()?,
        phpcr::WorkspaceCreateCommand::command()?,
        phpcr::WorkspaceDeleteCommand::command()?,
        phpcr::WorkspaceExportCommand::command()?,
        phpcr::WorkspaceImportCommand::command()?,
        phpcr::WorkspaceListCommand::command()?,
        phpcr::WorkspacePurgeCommand::command()?,
        phpcr::WorkspaceQueryCommand::command()?,
        DocumentMigrateClassCommand::command()?,
        DocumentConvertTranslationCommand::command(None)?,
        GenerateProxiesCommand::command()?,
        DumpQueryBuilderReferenceCommand::command()?,
        InfoDoctrineCommand::command()?,
        VerifyUniqueNodeTypesMappingCommand::command()?,
        RegisterSystemNodeTypesCommand::command()?,
    ];
    for command in commands.into_iter().chain(extra_commands) {
        application.add_command(command)?;
    }
    Ok(application)
}

/// An exception of PHP's own class `class`.
fn error(class: &str, message: impl Into<PhpString>) -> ConsoleError {
    ConsoleError::Thrown(Thrown::new(class, message, 0))
}

/// The value as the text that PHP writes for it.
fn text(value: &Value) -> String {
    value
        .to_php_string_or_stringable()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// The texts of an array option.
fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Null => Vec::new(),
        Value::Array(values) => values.values().map(text).collect(),
        value => vec![text(value)],
    }
}
