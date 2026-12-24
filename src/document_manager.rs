//! The way into the ODM: it loads and stores documents.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/DocumentManager.php

use std::any::Any;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use indexmap::{IndexMap, IndexSet};
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_event_manager::EventManager;
use php2rs_doctrine_persistence::mapping::{
    ClassMetadata as PersistenceClassMetadata, ClassMetadataFactory as PersistenceFactory,
};
use php2rs_doctrine_persistence::{ObjectManager, ObjectRepository};
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::query::QueryInterface;
use php2rs_phpcr_phpcr::{
    ExceptionClass, Filter, ItemNotFoundException, NodeInterface, PathNotFoundException,
    PropertyType, SessionInterface,
};
use php2rs_phpcr_phpcr_utils::qom::QueryBuilder as PhpcrQueryBuilder;
use php2rs_phpcr_phpcr_utils::{UUIDHelper, ValueConverter};

use crate::children_collection::ChildrenCollection;
use crate::configuration::Configuration;
use crate::document_manager_interface::{DocumentManagerInterface, Documents};
use crate::exception::{ClassMismatchException, InvalidArgumentException};
use crate::mapping::{ClassMetadata, class_metadata_factory};
use crate::persistent_collection::PersistentCollection;
use crate::phpcr_exception::PHPCRException;
use crate::proxy::ProxyFactory;
use crate::query::Query;
use crate::query::builder::{ConverterPhpcr, QueryBuilder};
use crate::referrers_collection::ReferrersCollection;
use crate::repository::{DocumentRepositoryInterface, RepositoryFactory};
use crate::translation::locale_chooser::LocaleChooserInterface;
use crate::translation::translation_strategy::{
    AttributeTranslationStrategy, ChildTranslationStrategy, TranslationStrategyInterface,
};
use crate::unit_of_work::{Hints, UnitOfWork};
use crate::{class_table, object};

/// `Doctrine\ODM\PHPCR\DocumentManager`.
pub struct DocumentManager {
    this: Weak<Self>,
    session: Arc<dyn SessionInterface>,
    config: Arc<Configuration>,
    metadata_factory: Arc<dyn PersistenceFactory>,
    unit_of_work: Arc<UnitOfWork>,
    proxy_factory: Arc<ProxyFactory>,
    repository_factory: Arc<dyn RepositoryFactory>,
    evm: Arc<EventManager>,
    closed: AtomicBool,
    translation_strategy: RwLock<IndexMap<String, Arc<dyn TranslationStrategyInterface>>>,
    locale_chooser_strategy: Mutex<Option<Arc<dyn LocaleChooserInterface>>>,
}

impl fmt::Debug for DocumentManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DocumentManager")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl DocumentManager {
    /// `new DocumentManager($session, $config, $evm)`.
    ///
    /// # Errors
    ///
    /// What the constructors of the metadata factory and the proxy factory
    /// throw.
    pub fn new(
        session: Arc<dyn SessionInterface>,
        config: Option<Arc<Configuration>>,
        evm: Option<Arc<EventManager>>,
    ) -> Result<Arc<Self>, Thrown> {
        class_table::register();
        let config = config.unwrap_or_default();
        let evm = evm.unwrap_or_default();
        let mut failure = None;
        let manager = Arc::new_cyclic(|this: &Weak<Self>| {
            let dm: Weak<dyn DocumentManagerInterface> = this.clone() as _;
            let metadata_factory = class_metadata_factory::create_factory(
                &config.get_class_metadata_factory_name(),
                dm.clone(),
                &config,
                &evm,
            )
            .unwrap_or_else(|error| {
                failure = Some(error);
                class_metadata_factory::default_factory(dm.clone(), &config, &evm)
            });
            let strategies: [(&str, Arc<dyn TranslationStrategyInterface>); 2] = [
                (
                    AttributeTranslationStrategy::NAME,
                    Arc::new(AttributeTranslationStrategy::new(dm.clone())),
                ),
                (
                    ChildTranslationStrategy::NAME,
                    Arc::new(ChildTranslationStrategy::new(dm.clone())),
                ),
            ];
            Self {
                this: this.clone(),
                unit_of_work: Arc::new(UnitOfWork::for_manager(
                    dm.clone(),
                    &session,
                    &config,
                    &evm,
                )),
                proxy_factory: Arc::new(ProxyFactory::for_manager(
                    dm,
                    &config.get_proxy_dir(),
                    &config.get_proxy_namespace(),
                )),
                repository_factory: config.get_repository_factory(),
                metadata_factory,
                session,
                config,
                evm,
                closed: AtomicBool::new(false),
                translation_strategy: RwLock::new(
                    strategies
                        .into_iter()
                        .map(|(key, strategy)| (key.to_owned(), strategy))
                        .collect(),
                ),
                locale_chooser_strategy: Mutex::new(None),
            }
        });
        failure.map_or(Ok(manager), Err)
    }

    /// `DocumentManager::create()`: the same as [`new`](Self::new).
    pub fn create(
        session: Arc<dyn SessionInterface>,
        config: Option<Arc<Configuration>>,
        evm: Option<Arc<EventManager>>,
    ) -> Result<Arc<Self>, Thrown> {
        Self::new(session, config, evm)
    }

    fn this(&self) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
        self.this
            .upgrade()
            .map(|manager| manager as Arc<dyn DocumentManagerInterface>)
            .ok_or_else(|| Thrown::new("Error", "The document manager does not exist any more", 0))
    }

    fn error_if_closed(&self) -> Result<(), Thrown> {
        if self.is_open() {
            Ok(())
        } else {
            Err(PHPCRException::document_manager_closed())
        }
    }

    /// The path for an id, which can be a UUID: `None` when no node has the
    /// UUID.
    fn path_of(&self, id: &str) -> Result<Option<String>, Thrown> {
        if UUIDHelper::is_uuid(id) {
            return match self
                .session
                .get_node_by_identifier(id)
                .and_then(|node| node.get_path())
            {
                Ok(path) => Ok(Some(path)),
                Err(error)
                    if ItemNotFoundException::is_class_of(&error)
                        || PathNotFoundException::is_class_of(&error) =>
                {
                    Ok(None)
                }
                Err(error) => Err(error),
            };
        }
        Ok(Some(absolute(id)))
    }

    /// The node at the path, `None` when there is none.
    fn node_at(&self, path: &str) -> Result<Option<Arc<dyn NodeInterface>>, Thrown> {
        match self.session.get_node(path, -1) {
            Ok(node) => Ok(Some(node)),
            Err(error) if PathNotFoundException::is_class_of(&error) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

fn absolute(id: &str) -> String {
    if id.starts_with('/') {
        id.to_owned()
    } else {
        format!("/{id}")
    }
}

/// `None` in place of a `ClassMismatchException`.
fn unless_mismatch<T>(result: Result<Option<T>, Thrown>) -> Result<Option<T>, Thrown> {
    match result {
        Err(error) if ClassMismatchException::is_class_of(&error) => Ok(None),
        result => result,
    }
}

impl DocumentManagerInterface for DocumentManager {
    fn get_document_metadata(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown> {
        class_metadata_factory::downcast(self.metadata_factory.get_metadata_for(class_name)?)
    }

    fn get_document_repository(
        &self,
        class_name: &str,
    ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown> {
        self.repository_factory
            .get_repository(&self.this()?, class_name)
    }

    fn set_translation_strategy(&self, key: &str, strategy: Arc<dyn TranslationStrategyInterface>) {
        self.translation_strategy
            .write()
            .ignore_poison()
            .insert(key.to_owned(), strategy);
    }

    fn get_translation_strategy(
        &self,
        key: &str,
    ) -> Result<Arc<dyn TranslationStrategyInterface>, Thrown> {
        self.translation_strategy
            .read()
            .ignore_poison()
            .get(key)
            .cloned()
            .ok_or_else(|| {
                InvalidArgumentException::thrown(format!(
                    "You must set a valid translator strategy for a document that contains translatable fields ({key} is not a valid strategy or was not previously registered)"
                ))
            })
    }

    fn has_locale_chooser_strategy(&self) -> bool {
        self.locale_chooser_strategy
            .lock()
            .ignore_poison()
            .is_some()
    }

    fn get_locale_chooser_strategy(&self) -> Result<Arc<dyn LocaleChooserInterface>, Thrown> {
        self.locale_chooser_strategy
            .lock()
            .ignore_poison()
            .clone()
            .ok_or_else(|| {
                InvalidArgumentException::thrown(
                    "You must configure a language chooser strategy when having documents with the translatable mapping",
                )
            })
    }

    fn set_locale_chooser_strategy(&self, strategy: Arc<dyn LocaleChooserInterface>) {
        *self.locale_chooser_strategy.lock().ignore_poison() = Some(strategy);
    }

    fn get_proxy_factory(&self) -> Arc<ProxyFactory> {
        Arc::clone(&self.proxy_factory)
    }

    fn get_event_manager(&self) -> Arc<EventManager> {
        Arc::clone(&self.evm)
    }

    fn get_phpcr_session(&self) -> Arc<dyn SessionInterface> {
        Arc::clone(&self.session)
    }

    fn get_configuration(&self) -> Arc<Configuration> {
        Arc::clone(&self.config)
    }

    fn is_open(&self) -> bool {
        !self.closed.load(Ordering::Acquire)
    }

    fn find_document(&self, class_name: Option<&str>, id: &str) -> Result<Option<Object>, Thrown> {
        let Some(id) = self.path_of(id)? else {
            return Ok(None);
        };
        if let Some(document) = self.unit_of_work.get_document_by_id(&id) {
            return unless_mismatch(
                self.unit_of_work
                    .validate_class_name(&document, class_name)
                    .map(|()| Some(document)),
            );
        }
        let Some(node) = self.node_at(&id)? else {
            return Ok(None);
        };
        let hints = Hints {
            fallback: Some(true),
            ..Hints::default()
        };
        unless_mismatch(
            self.unit_of_work
                .get_or_create_document(class_name, &node, &hints),
        )
    }

    fn find_many(&self, class_name: Option<&str>, ids: &[String]) -> Result<Documents, Thrown> {
        let ids: IndexSet<&String> = ids.iter().collect();
        let mut paths = Vec::with_capacity(ids.len());
        let mut uuids: IndexMap<String, usize> = IndexMap::new();
        for (index, id) in ids.into_iter().enumerate() {
            if UUIDHelper::is_uuid(id) {
                uuids.insert(id.clone(), index);
                paths.push(id.clone());
            } else {
                paths.push(absolute(id));
            }
        }
        if !uuids.is_empty() {
            let identifiers: Vec<String> = uuids.keys().cloned().collect();
            for node in self.session.get_nodes_by_identifier(&identifiers)? {
                let (_, node) = node?;
                if let Some(&index) = uuids.get(&node.get_identifier()?) {
                    paths[index] = node.get_path()?;
                }
            }
            // The UUIDs that no node has.
            paths.retain(|path| !uuids.contains_key(path));
        }
        let nodes = self
            .session
            .get_nodes(&paths)?
            .map(|node| node.map(|(_, node)| node))
            .collect::<Result<Vec<_>, _>>()?;
        let hints = Hints {
            fallback: Some(true),
            ..Hints::default()
        };
        self.unit_of_work
            .get_or_create_documents(class_name, &nodes, &hints)
    }

    fn find_translation(
        &self,
        class_name: Option<&str>,
        id: &str,
        locale: &str,
        fallback: bool,
    ) -> Result<Option<Object>, Thrown> {
        let Some(id) = self.path_of(id)? else {
            return Ok(None);
        };
        if let Some(document) = self.unit_of_work.get_document_by_id(&id) {
            self.unit_of_work
                .validate_class_name(&document, class_name)?;
            let class = self.get_document_metadata(document.class())?.info();
            let loaded = self.unit_of_work.do_load_translation(
                &document,
                &class,
                Some(locale),
                fallback,
                false,
            );
            return match loaded {
                Ok(()) => Ok(Some(document)),
                Err(error) if PathNotFoundException::is_class_of(&error) => Ok(None),
                Err(error) => Err(error),
            };
        }
        let Some(node) = self.node_at(&id)? else {
            return Ok(None);
        };
        let hints = Hints {
            locale: Some(locale.to_owned()),
            fallback: Some(fallback),
            ..Hints::default()
        };
        self.unit_of_work
            .get_or_create_document(class_name, &node, &hints)
    }

    fn quote(&self, val: &Value, r#type: i64) -> Result<String, Thrown> {
        let val = ValueConverter.convert_type(val, r#type, PropertyType::UNDEFINED)?;
        let val = ops::to_string(&val)?;
        Ok(format!("'{}'", val.to_string_lossy().replace('\'', "''")))
    }

    fn escape_full_text(&self, string: &str) -> String {
        let mut escaped = String::with_capacity(string.len());
        let mut characters = string.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '!' | '(' | ':' | '^' | '[' | ']' | '{' | '}' | '?' => {
                    escaped.push('\\');
                    escaped.push(character);
                }
                // The key of upstream is a backslash and a double quote.
                '\\' if characters.peek() == Some(&'"') => {
                    characters.next();
                    escaped.push_str("\\\\\"");
                }
                '\'' => escaped.push_str("''"),
                _ => escaped.push(character),
            }
        }
        escaped
    }

    fn create_phpcr_query(
        &self,
        statement: &str,
        language: &str,
    ) -> Result<Arc<dyn QueryInterface>, Thrown> {
        self.session
            .get_workspace()?
            .get_query_manager()?
            .create_query(statement, language)
    }

    fn create_query(&self, statement: &str, language: &str) -> Result<Query, Thrown> {
        let phpcr_query = self.create_phpcr_query(statement, language)?;
        Ok(Query::new(phpcr_query, &self.this()?, None))
    }

    fn create_query_builder(&self) -> Result<QueryBuilder, Thrown> {
        let qomf = self
            .session
            .get_workspace()?
            .get_query_manager()?
            .get_qom_factory()?;
        let builder = QueryBuilder::new();
        builder.set_converter(Arc::new(ConverterPhpcr::new(&self.this()?, qomf)));
        Ok(builder)
    }

    fn create_phpcr_query_builder(&self) -> Result<PhpcrQueryBuilder, Thrown> {
        let qomf = self
            .session
            .get_workspace()?
            .get_query_manager()?
            .get_qom_factory()?;
        Ok(PhpcrQueryBuilder::new(qomf))
    }

    fn get_documents_by_phpcr_query(
        &self,
        query: &Arc<dyn QueryInterface>,
        class_name: Option<&str>,
        primary_selector: Option<&str>,
    ) -> Result<Documents, Thrown> {
        self.error_if_closed()?;
        let mut ids = Vec::new();
        for row in query.execute()?.get_rows()? {
            ids.push(row?.get_path(primary_selector)?.unwrap_or_default());
        }
        self.find_many(class_name, &ids)
    }

    fn bind_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.bind_translation(document, locale)
    }

    fn remove_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.remove_translation(document, locale)
    }

    fn get_locales_for(
        &self,
        document: &Object,
        include_fallbacks: bool,
    ) -> Result<Vec<String>, Thrown> {
        self.error_if_closed()?;
        let metadata = self.get_document_metadata(document.class())?.info();
        let mut locales: IndexSet<String> = self
            .unit_of_work
            .get_locales_for(document)?
            .into_iter()
            .collect();
        if include_fallbacks && !locales.is_empty() {
            let chooser = self.get_locale_chooser_strategy()?;
            for locale in locales.clone() {
                locales.extend(chooser.get_fallback_locales(
                    Some(document),
                    &metadata,
                    Some(&locale),
                )?);
            }
        }
        Ok(locales.into_iter().collect())
    }

    fn is_document_translatable(&self, document: &Object) -> Result<bool, Thrown> {
        let metadata = self.get_document_metadata(document.class())?.info();
        Ok(self.unit_of_work.is_document_translatable(&metadata))
    }

    fn r#move(&self, document: &Object, target_path: &str) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work
            .schedule_move(document, &absolute(target_path))
    }

    fn reorder(
        &self,
        document: &Object,
        src_name: &str,
        target_name: &str,
        before: bool,
    ) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work
            .schedule_reorder(document, src_name, target_name, before)
    }

    fn get_children(
        &self,
        document: &Object,
        filter: Option<Filter>,
        fetch_depth: i64,
        locale: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        self.error_if_closed()?;
        Ok(ChildrenCollection::new(
            &self.this()?,
            document,
            filter,
            fetch_depth,
            locale,
        ))
    }

    fn get_referrers(
        &self,
        document: &Object,
        r#type: Option<&str>,
        name: Option<&str>,
        locale: Option<&str>,
        ref_class: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        self.error_if_closed()?;
        Ok(ReferrersCollection::new(
            &self.this()?,
            document,
            r#type,
            name,
            locale,
            ref_class,
        ))
    }

    fn get_reference(&self, document_name: &str, id: &str) -> Result<Object, Thrown> {
        self.unit_of_work
            .get_or_create_proxy(id, document_name, None)
    }

    fn checkin(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.checkin(document)
    }

    fn checkout(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.checkout(document)
    }

    fn checkpoint(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.checkpoint(document)
    }

    fn restore_version(
        &self,
        document_version: &Object,
        remove_existing: bool,
    ) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work
            .restore_version(document_version, remove_existing)
    }

    fn remove_version(&self, document_version: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.remove_version(document_version)
    }

    fn get_all_linear_versions(&self, document: &Object, limit: i64) -> Result<PhpArray, Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.get_all_linear_versions(document, limit)
    }

    fn find_version_by_name(
        &self,
        class_name: Option<&str>,
        id: &str,
        version_name: &str,
    ) -> Result<Option<Object>, Thrown> {
        self.error_if_closed()?;
        self.unit_of_work
            .find_version_by_name(class_name, id, version_name)
    }

    fn get_unit_of_work(&self) -> Arc<UnitOfWork> {
        Arc::clone(&self.unit_of_work)
    }

    fn flush_documents(&self, documents: &[Object]) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.commit(Some(documents))
    }

    fn close(&self) -> Result<(), Thrown> {
        self.clear()?;
        self.closed.store(true, Ordering::Release);
        Ok(())
    }

    fn get_node_for_document(&self, document: &Object) -> Result<Arc<dyn NodeInterface>, Thrown> {
        let path = self.unit_of_work.get_document_id(document)?;
        self.session.get_node(&path, -1)
    }

    fn get_document_id(&self, document: &Object) -> Result<String, Thrown> {
        self.unit_of_work.get_document_id(document)
    }
}

impl ObjectManager for DocumentManager {
    /// `find()` with the types of `ObjectManager`.
    fn find(&self, class_name: &str, id: &Value) -> Result<Option<Object>, Thrown> {
        let id = ops::to_string(id)?;
        let class_name = Some(class_name).filter(|name| !name.is_empty());
        self.find_document(class_name, &id.to_string_lossy())
    }

    fn persist(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.schedule_insert(document)
    }

    fn remove(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.schedule_remove(document)
    }

    fn clear(&self) -> Result<(), Thrown> {
        self.unit_of_work.clear()
    }

    fn detach(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.detach(document)
    }

    fn refresh(&self, document: &Object) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.refresh(document)
    }

    fn flush(&self) -> Result<(), Thrown> {
        self.error_if_closed()?;
        self.unit_of_work.commit(None)
    }

    fn get_repository(&self, class_name: &str) -> Result<Arc<dyn ObjectRepository>, Thrown> {
        self.get_document_repository(class_name)
            .map(|repository| repository as Arc<dyn ObjectRepository>)
    }

    fn get_class_metadata(
        &self,
        class_name: &str,
    ) -> Result<Arc<dyn PersistenceClassMetadata>, Thrown> {
        self.metadata_factory.get_metadata_for(class_name)
    }

    fn get_metadata_factory(&self) -> Arc<dyn PersistenceFactory> {
        Arc::clone(&self.metadata_factory)
    }

    fn initialize_object(&self, document: &Object) -> Result<(), Thrown> {
        self.unit_of_work.initialize_object(document)
    }

    fn is_uninitialized_object(&self, value: &Value) -> bool {
        value
            .as_object()
            .and_then(object::as_proxy)
            .is_some_and(|proxy| !proxy.is_loaded())
    }

    fn contains(&self, document: &Object) -> bool {
        self.unit_of_work.contains(document)
    }

    fn into_any(self: Arc<Self>) -> Option<Box<dyn Any + Send + Sync>> {
        Some(Box::new(self as Arc<dyn DocumentManagerInterface>))
    }
}
