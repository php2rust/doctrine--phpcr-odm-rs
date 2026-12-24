//! Makes the proxies of documents.
//!
//! PHP writes a file with a proxy class for each document class. Here the
//! factory declares the proxy class in the class registry on its first use,
//! and [`crate::object`] has the behaviour of the generated code. There are
//! no files, so the modes of `autoGenerateProxyClasses` give the same result.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Proxy/ProxyFactory.php

use std::fmt;
use std::sync::{Arc, Weak};

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo};
use php2rs_doctrine_persistence::proxy::Proxy;
use php2rs_phpcr_phpcr::ExceptionClass;

use super::exception::{InvalidArgumentException, OutOfBoundsException, UnexpectedValueException};
use crate::class_utils::{self, generate_proxy_class_name};
use crate::document_manager_interface::{DocumentManagerInterface, upgrade};
use crate::mapping::{ClassMetadata, ClassMetadataInfo};
use crate::object::{self, DocumentObject, PROXY, ProxyClass, ProxyClosure, find_method};

/// `Doctrine\ODM\PHPCR\Proxy\ProxyFactory`.
pub struct ProxyFactory {
    dm: Weak<dyn DocumentManagerInterface>,
    proxy_dir: String,
    proxy_namespace: String,
}

impl fmt::Debug for ProxyFactory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProxyFactory")
            .field("proxy_dir", &self.proxy_dir)
            .field("proxy_namespace", &self.proxy_namespace)
            .finish_non_exhaustive()
    }
}

impl ProxyFactory {
    /// `new ProxyFactory($documentManager, $proxyDir, $proxyNamespace)`.
    pub fn new(
        dm: &Arc<dyn DocumentManagerInterface>,
        proxy_dir: &str,
        proxy_namespace: &str,
    ) -> Self {
        Self::for_manager(Arc::downgrade(dm), proxy_dir, proxy_namespace)
    }

    /// The factory of a manager that is not complete.
    pub(crate) fn for_manager(
        dm: Weak<dyn DocumentManagerInterface>,
        proxy_dir: &str,
        proxy_namespace: &str,
    ) -> Self {
        Self {
            dm,
            proxy_dir: proxy_dir.to_owned(),
            proxy_namespace: proxy_namespace.to_owned(),
        }
    }

    /// `getProxy()`: a proxy of the class with the identifier fields set.
    ///
    /// # Errors
    ///
    /// `OutOfBoundsException` when `identifier` does not have the
    /// identifier field, and the errors of the metadata.
    pub fn get_proxy(&self, class_name: &str, identifier: &PhpArray) -> Result<Object, Thrown> {
        let metadata = upgrade(&self.dm)?.get_document_metadata(class_name)?.info();
        let proxy_class = self.declare(&metadata)?;
        let proxy = DocumentObject::instantiate(&proxy_class)
            .ok_or_else(|| php_reflection::class_does_not_exist(&proxy_class))?;
        proxy.set_initializer(Some(self.initializer(&metadata.name)));
        proxy.set_cloner(Some(self.cloner(&metadata.name)));
        if let Some(field) = &metadata.identifier {
            let Some(value) = identifier.get(&Key::from(field.as_str())) else {
                return Err(OutOfBoundsException::thrown(format!(
                    "Missing value for primary key {field} on {}",
                    metadata.name
                )));
            };
            metadata
                .get_reflection_property(field)?
                .set_value(&*proxy, value.clone())?;
        }
        Ok(proxy)
    }

    /// `resetUninitializedProxy()`: makes the proxy load its document again.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for a proxy that is loaded.
    pub fn reset_uninitialized_proxy(&self, proxy: &DocumentObject) -> Result<(), Thrown> {
        let class = class_utils::get_real_class(PhpObject::class(proxy));
        if proxy.is_loaded() {
            return Err(InvalidArgumentException::thrown(format!(
                "Provided proxy of type \"{class}\" must not be initialized."
            )));
        }
        let metadata = upgrade(&self.dm)?.get_document_metadata(class)?.info();
        proxy.set_initializer(Some(self.initializer(&metadata.name)));
        proxy.set_cloner(Some(self.cloner(&metadata.name)));
        Ok(())
    }

    /// `generateProxyClasses()`: declares the proxy classes and gives their
    /// number. `proxy_dir` has no effect, because there are no files.
    pub fn generate_proxy_classes(
        &self,
        classes: &[Arc<ClassMetadata>],
        _proxy_dir: Option<&str>,
    ) -> Result<usize, Thrown> {
        let mut generated = 0;
        for class in classes {
            let metadata = class.info();
            // `skipClass()`
            if metadata.is_mapped_superclass || metadata.get_reflection_class()?.is_abstract() {
                continue;
            }
            generated += 1;
            self.declare(&metadata)?;
        }
        Ok(generated)
    }

    /// Declares the proxy class of a document class: its name.
    fn declare(&self, metadata: &ClassMetadataInfo) -> Result<String, Thrown> {
        if self.proxy_dir.is_empty() {
            return Err(InvalidArgumentException::thrown(
                "You must configure a proxy directory. See docs for details",
            ));
        }
        if self.proxy_namespace.is_empty() {
            return Err(InvalidArgumentException::thrown(
                "You must configure a proxy namespace",
            ));
        }
        let name = generate_proxy_class_name(&metadata.name, &self.proxy_namespace);
        if php_reflection::class_exists(&name) {
            return Ok(name);
        }
        let class = metadata.get_reflection_class()?;
        let kind = if class.is_final() {
            Some("a final")
        } else if class.is_abstract() {
            Some("an abstract")
        } else {
            None
        };
        if let Some(kind) = kind {
            return Err(InvalidArgumentException::thrown(format!(
                "Unable to create a proxy for {kind} class \"{}\".",
                metadata.name
            )));
        }

        let lazy_properties = class_utils::get_properties(class)?
            .into_iter()
            .filter(|property| property.is_public() && !property.is_static())
            .filter(|property| {
                let name = property.get_name();
                (metadata.has_field(name) || metadata.has_association(name))
                    && !metadata.is_identifier(name)
            })
            .map(|property| {
                let default = property
                    .has_default_value()
                    .then(|| property.get_default_value());
                (property.get_name().to_owned(), default)
            })
            .collect();
        // `isShortIdentifierGetter()`
        let identifier_getter = metadata
            .identifier
            .as_ref()
            .filter(|identifier| metadata.has_field(identifier.as_str()))
            .map(|identifier| format!("get{identifier}"))
            .filter(|getter| {
                class
                    .get_method(getter)
                    .is_ok_and(|method| method.get_number_of_required_parameters() == 0)
            });
        object::register_proxy_class(
            &name,
            ProxyClass {
                lazy_properties,
                identifier_getter,
            },
        );
        php_reflection::register_class(
            ClassInfo::class(name.as_str())
                .extends(metadata.name.as_str())
                .implements(PROXY),
        );
        Ok(name)
    }

    /// `createInitializer()`.
    fn initializer(&self, class_name: &str) -> ProxyClosure {
        let dm = Weak::clone(&self.dm);
        let class_name = class_name.to_owned();
        Arc::new(move |proxy| {
            proxy.set_initializer(None);
            proxy.set_cloner(None);
            if proxy.is_loaded() {
                return Ok(());
            }
            for (name, default) in proxy.get_lazy_properties() {
                if proxy.get(&name).is_none_or(|value| value.is_null()) {
                    proxy.set(&name, default);
                }
            }
            proxy.set_initialized(true);
            let object: Object = Arc::clone(proxy) as _;
            if let Some(wakeup) = find_method(&class_name, "__wakeup") {
                wakeup(&object, object::Call::default())?;
            }
            upgrade(&dm)?
                .get_unit_of_work()
                .refresh_document_for_proxy(&class_name, &object)
        })
    }

    /// `createCloner()`.
    fn cloner(&self, class_name: &str) -> ProxyClosure {
        let dm = Weak::clone(&self.dm);
        let class_name = class_name.to_owned();
        Arc::new(move |proxy| {
            if proxy.is_loaded() {
                return Ok(());
            }
            proxy.set_initialized(true);
            proxy.set_initializer(None);
            let dm = upgrade(&dm)?;
            let metadata = dm.get_document_metadata(&class_name)?.info();
            let object: Object = Arc::clone(proxy) as _;
            let id = metadata.get_identifier_value(&object)?;
            if id.is_empty() || id == "0" {
                return Ok(());
            }
            let original = dm.find_document(Some(&class_name), &id)?.ok_or_else(|| {
                UnexpectedValueException::thrown(format!(
                    "Proxy with ID \"{id}\" could not be loaded"
                ))
            })?;
            for property in class_utils::get_properties(metadata.get_reflection_class()?)? {
                let name = property.get_name();
                if metadata.has_field(name) || metadata.has_association(name) {
                    let value: Value = property.get_value(&*original)?;
                    property.set_value(&*object, value)?;
                }
            }
            Ok(())
        })
    }
}
