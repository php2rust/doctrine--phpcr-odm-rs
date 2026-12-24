//! A proxy as `PhpObject`: code that knows no Doctrine can load it.
//!
//! Upstream: none

use php2rs_doctrine_phpcr_odm::object::DocumentObject;

use crate::support::prelude::*;

const CMS_USER: &str = "Doctrine\\Tests\\Models\\CMS\\CmsUser";

#[test]
fn a_proxy_loads_as_a_php_object() -> TestResult {
    let dm = create_document_manager()?;
    reset_functional_node(&dm)?;
    let user = new(CMS_USER, &[])?;
    user.assign("name", "Dominik")?;
    user.assign("username", "domnikl")?;
    user.assign("status", "developer")?;
    dm.persist(&user)?;
    dm.flush()?;
    dm.clear()?;

    let user = dm.get_reference(CMS_USER, &text(&user.read("id")?))?;
    let object = object(&user);
    let proxy = object.downcast_ref::<DocumentObject>().expect("a document");
    assert!(proxy.get("name").is_none());

    object.initialize_lazy()?;

    assert_eq!(proxy.get("name"), Some(Value::from("Dominik")));
    Ok(())
}
