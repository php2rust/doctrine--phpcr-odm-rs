//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/Translation/LocaleChooserTest.php

use php2rs_doctrine_phpcr_odm::translation::locale_chooser::LocaleChooser;

use crate::support::prelude::*;

const MISSING_TRANSLATION_EXCEPTION: &str =
    "Doctrine\\ODM\\PHPCR\\Translation\\MissingTranslationException";

const ORDER_EN: [&str; 1] = ["de"];
const ORDER_DE: [&str; 1] = ["en"];

fn set_up() -> Arc<LocaleChooser> {
    locale_chooser(&map([("en", list(ORDER_EN)), ("de", list(ORDER_DE))]), "en")
}

fn fallback_locales(chooser: &LocaleChooser, locale: Option<&str>) -> TestResult<Vec<String>> {
    chooser.get_fallback_locales(None, &ClassMetadata::new("stdClass").info(), locale)
}

#[test]
fn testGetFallbackLocales() -> TestResult {
    let chooser = set_up();
    assert_eq!(fallback_locales(&chooser, Some("de"))?, ORDER_DE);
    assert_eq!(fallback_locales(&chooser, Some("en"))?, ORDER_EN);
    chooser.set_locale("de")?;
    assert_eq!(fallback_locales(&chooser, None)?, ORDER_DE);
    Ok(())
}

#[test]
fn testSetFallbackLocalesMerge() -> TestResult {
    let chooser = set_up();
    chooser.set_fallback_locales("de", vec!["fr".to_owned()], false);
    assert_eq!(fallback_locales(&chooser, Some("de"))?, ["fr", "en"]);
    Ok(())
}

#[test]
fn testSetFallbackLocalesReplace() -> TestResult {
    let chooser = set_up();
    chooser.set_fallback_locales("de", vec!["fr".to_owned()], true);
    assert_eq!(fallback_locales(&chooser, Some("de"))?, ["fr"]);
    Ok(())
}

#[test]
fn testGetFallbackLocalesNonexisting() -> TestResult {
    let chooser = set_up();
    expect_exception(MISSING_TRANSLATION_EXCEPTION, None, || {
        fallback_locales(&chooser, Some("notexisting")).map(drop)
    })
}

#[test]
fn testGetDefaultLocalesOrder() -> TestResult {
    let chooser = set_up();
    chooser.set_locale("de")?;
    // default should not use current locale but default locale
    assert_eq!(chooser.get_default_locales_order(), ["en", "de"]);
    Ok(())
}

#[test]
fn testGetLocale() -> TestResult {
    let chooser = set_up();
    assert_eq!(chooser.get_locale(), "en");
    chooser.set_locale("de")?;
    assert_eq!(chooser.get_locale(), "de");
    Ok(())
}

#[test]
fn testSetLocaleNonexisting() -> TestResult {
    let chooser = set_up();
    expect_exception(MISSING_TRANSLATION_EXCEPTION, None, || {
        chooser.set_locale("nonexisting")
    })
}

#[test]
fn testGetDefaultLocale() {
    assert_eq!(set_up().get_default_locale(), "en");
}

#[test]
fn testSetLocaleRegionNotConfigured() -> TestResult {
    let chooser = set_up();
    chooser.set_locale("en_GB")?;
    assert_eq!(chooser.get_locale(), "en");
    Ok(())
}

#[test]
fn testSubRegion() -> TestResult {
    let order_en_gb = ["en", "de"];
    let preference = map([
        ("en_GB", list(order_en_gb)),
        ("en", list(ORDER_EN)),
        ("de", list(ORDER_DE)),
    ]);
    let chooser = locale_chooser(&preference, "en");
    assert_eq!(fallback_locales(&chooser, Some("en_GB"))?, order_en_gb);
    chooser.set_locale("en_GB")?;
    assert_eq!(chooser.get_locale(), "en_GB");
    assert_eq!(chooser.get_default_locales_order(), order_en_gb);
    Ok(())
}
