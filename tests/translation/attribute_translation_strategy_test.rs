//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Translation/AttributeTranslationStrategyTest.php

use php2rs_phpcr_phpcr::mocks::{MockNode, MockProperty, MockSession};
use php2rs_phpcr_phpcr::{Filter, named_items};

use crate::support::prelude::*;

/// The manager is here because the strategy does not keep it.
fn set_up() -> TestResult<(Dm, AttributeTranslationStrategy)> {
    let dm = mock_manager(MockSession::new())?;
    let strategy = AttributeTranslationStrategy::new(Arc::downgrade(&dm.0));
    strategy.set_prefix("test");
    Ok((dm, strategy))
}

#[test]
fn testSetPrefixAndGetPropertyName() -> TestResult {
    let (_dm, strategy) = set_up()?;
    let name = strategy.get_translated_property_name("fr", "field");
    assert_eq!(name, "test:fr-field");
    Ok(())
}

#[test]
fn testSubRegion() -> TestResult {
    let (_dm, strategy) = set_up()?;
    let name = strategy.get_translated_property_name("en_GB", "field");
    assert_eq!(name, "test:en_GB-field");
    Ok(())
}

#[test]
fn testGetLocalesFor() -> TestResult {
    let (_dm, strategy) = set_up()?;
    let localized_prop_names = [
        ("test:de-prop1", Some("de")),
        ("test:de_at-prop2", Some("de_at")),
        (
            "test:en_Hans_CN_nedis_rozaj_x_prv1_prv2-prop3",
            Some("en_Hans_CN_nedis_rozaj_x_prv1_prv2"),
        ),
        ("i18n:de-asdf", None),
        ("asdf", None),
        ("de_asdf", None),
    ];
    let mut node = MockNode::new();
    node.expect_get_properties()
        .withf(|filter| *filter == Some(&Filter::from("test:*")))
        .times(1)
        .returning(move |_| {
            Ok(named_items(
                localized_prop_names
                    .iter()
                    .map(|(name, _)| {
                        let mut property = MockProperty::new();
                        property
                            .expect_get_name()
                            .returning(|| Ok((*name).to_owned()));
                        let property: Arc<dyn PropertyInterface> = Arc::new(property);
                        ((*name).to_owned(), property)
                    })
                    .collect(),
            ))
        });
    let node: Arc<dyn NodeInterface> = Arc::new(node);
    let class_metadata = ClassMetadata::new("stdClass").info();
    let locales = strategy.get_locales_for(&object(&std_class()), &node, &class_metadata)?;
    let expected: Vec<_> = localized_prop_names
        .iter()
        .filter_map(|(_, locale)| *locale)
        .collect();
    assert_eq!(locales, expected);
    Ok(())
}
