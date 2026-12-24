//! The tests of the console commands.
//!
//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Tools/Command/DocumentConvertTranslationCommandTest.php tests/Doctrine/Tests/ODM/PHPCR/Tools/Command/DumpQueryBuilderReferenceCommandTest.php

use indexmap::IndexMap;
use php2rs_doctrine_phpcr_odm::tools::console::command::{
    ConvertTranslations, DocumentConvertTranslationCommand, DumpQueryBuilderReferenceCommand,
};
use php2rs_phpcr_phpcr::mocks::MockSession;
use php2rs_phpcr_phpcr_utils::console::helper::PhpcrHelper;
use symfony_console::helper::helper_set::HelperSet;
use symfony_console::tester::command_tester::{CommandTester, ExecuteOptions};

use crate::support::prelude::*;

mockall::mock! {
    Converter {}

    impl ConvertTranslations for Converter {
        fn convert(
            &mut self,
            document_class: &str,
            locales: &[String],
            fields: &[String],
            previous_strategy_name: &str,
        ) -> Result<bool, Thrown>;
        fn get_last_notices(&self) -> &IndexMap<String, String>;
    }
}

/// `DocumentConvertTranslationCommandTest::testCommand()`.
#[test]
fn testCommand() {
    let mut converter = MockConverter::new();
    converter
        .expect_convert()
        .withf(|class, locales, fields, previous| {
            class == "Document\\MyClass"
                && locales == ["en"]
                && fields.is_empty()
                && previous == "none"
        })
        .times(1)
        .returning(|_, _, _, _| Ok(false));
    converter
        .expect_get_last_notices()
        .return_const(IndexMap::new());
    let mut session = MockSession::new();
    session.expect_save().times(1).returning(|| Ok(()));

    let mut command =
        DocumentConvertTranslationCommand::command(Some(Box::new(converter))).unwrap();
    let mut helpers = HelperSet::default();
    helpers.set(Arc::new(PhpcrHelper::new(Arc::new(session))), Some("phpcr"));
    command.set_helper_set(Arc::new(helpers));
    let mut tester = CommandTester::new(command);
    let input = map([
        ("classname", Value::from("Document\\MyClass")),
        ("--locales", list(["en"])),
        ("--force", Value::from(true)),
    ]);
    tester
        .execute(array(&input), ExecuteOptions::default())
        .unwrap();
    let display = tester.get_display(true).unwrap();
    assert_eq!(display.lines().collect::<Vec<_>>(), [".", "done"]);
}

mod dump_query_builder_reference_command_test {
    use super::*;

    /// `DumpQueryBuilderReferenceCommandTest::testCommand()`.
    #[test]
    fn testCommand() {
        let command = DumpQueryBuilderReferenceCommand::command().unwrap();
        let mut tester = CommandTester::new(command);
        tester
            .execute(PhpArray::new(), ExecuteOptions::default())
            .unwrap();
        let res = tester.get_display(false).unwrap();
        assert!(res.to_lowercase().contains("query builder reference"));
    }

    /// The whole text, as PHP writes it (`oracle/recorders/reference.php`).
    #[test]
    fn the_reference_is_that_of_php() {
        let recorded = include_str!("../data/reference.json");
        let recorded: serde_json::Value = serde_json::from_str(recorded).unwrap();
        for (input, key) in [
            (PhpArray::new(), "reference"),
            (
                PhpArray::from_iter([("search", Value::from("And"))]),
                "reference_and",
            ),
        ] {
            let command = DumpQueryBuilderReferenceCommand::command().unwrap();
            let mut tester = CommandTester::new(command);
            tester.execute(input, ExecuteOptions::default()).unwrap();
            let display = tester.get_display(true).unwrap().replace("\r\n", "\n");
            let expected = recorded[key].as_str().unwrap();
            for (line, (ours, theirs)) in display.lines().zip(expected.lines()).enumerate() {
                assert_eq!(ours, theirs, "line {line}");
            }
            assert_eq!(display, expected);
        }
    }
}
