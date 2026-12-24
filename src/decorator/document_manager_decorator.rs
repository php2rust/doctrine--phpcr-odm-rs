//! Base class to simplify decorators of the document manager.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Decorator/DocumentManagerDecorator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::EventManager;
use php2rs_doctrine_persistence::ObjectManagerDecorator;
use php2rs_phpcr_phpcr::query::QueryInterface;
use php2rs_phpcr_phpcr::{Filter, NodeInterface, SessionInterface};
use php2rs_phpcr_phpcr_utils::qom::QueryBuilder as PhpcrQueryBuilder;

use crate::configuration::Configuration;
use crate::document_manager_interface::{DocumentManagerInterface, Documents};
use crate::mapping::ClassMetadata;
use crate::persistent_collection::PersistentCollection;
use crate::proxy::ProxyFactory;
use crate::query::Query;
use crate::query::builder::QueryBuilder;
use crate::repository::DocumentRepositoryInterface;
use crate::translation::locale_chooser::LocaleChooserInterface;
use crate::translation::translation_strategy::TranslationStrategyInterface;
use crate::unit_of_work::UnitOfWork;

/// `Doctrine\ODM\PHPCR\Decorator\DocumentManagerDecorator`: gives each
/// call to the manager that it wraps.
///
/// A decorator has one in a field, and
/// implements [`DocumentManagerInterface`] with other bodies for the
/// methods that it changes.
pub type DocumentManagerDecorator = ObjectManagerDecorator<dyn DocumentManagerInterface>;

impl DocumentManagerInterface for DocumentManagerDecorator {
    fn get_document_metadata(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown> {
        self.wrapped().get_document_metadata(class_name)
    }

    fn get_document_repository(
        &self,
        class_name: &str,
    ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown> {
        self.wrapped().get_document_repository(class_name)
    }

    fn set_translation_strategy(&self, key: &str, strategy: Arc<dyn TranslationStrategyInterface>) {
        self.wrapped().set_translation_strategy(key, strategy);
    }

    fn get_translation_strategy(
        &self,
        key: &str,
    ) -> Result<Arc<dyn TranslationStrategyInterface>, Thrown> {
        self.wrapped().get_translation_strategy(key)
    }

    fn has_locale_chooser_strategy(&self) -> bool {
        self.wrapped().has_locale_chooser_strategy()
    }

    fn get_locale_chooser_strategy(&self) -> Result<Arc<dyn LocaleChooserInterface>, Thrown> {
        self.wrapped().get_locale_chooser_strategy()
    }

    fn set_locale_chooser_strategy(&self, strategy: Arc<dyn LocaleChooserInterface>) {
        self.wrapped().set_locale_chooser_strategy(strategy);
    }

    fn get_proxy_factory(&self) -> Arc<ProxyFactory> {
        self.wrapped().get_proxy_factory()
    }

    fn get_event_manager(&self) -> Arc<EventManager> {
        self.wrapped().get_event_manager()
    }

    fn get_phpcr_session(&self) -> Arc<dyn SessionInterface> {
        self.wrapped().get_phpcr_session()
    }

    fn get_configuration(&self) -> Arc<Configuration> {
        self.wrapped().get_configuration()
    }

    fn is_open(&self) -> bool {
        self.wrapped().is_open()
    }

    fn find_document(&self, class_name: Option<&str>, id: &str) -> Result<Option<Object>, Thrown> {
        self.wrapped().find_document(class_name, id)
    }

    fn find_many(&self, class_name: Option<&str>, ids: &[String]) -> Result<Documents, Thrown> {
        self.wrapped().find_many(class_name, ids)
    }

    fn find_translation(
        &self,
        class_name: Option<&str>,
        id: &str,
        locale: &str,
        fallback: bool,
    ) -> Result<Option<Object>, Thrown> {
        self.wrapped()
            .find_translation(class_name, id, locale, fallback)
    }

    fn quote(&self, val: &Value, r#type: i64) -> Result<String, Thrown> {
        self.wrapped().quote(val, r#type)
    }

    fn escape_full_text(&self, string: &str) -> String {
        self.wrapped().escape_full_text(string)
    }

    fn create_phpcr_query(
        &self,
        statement: &str,
        language: &str,
    ) -> Result<Arc<dyn QueryInterface>, Thrown> {
        self.wrapped().create_phpcr_query(statement, language)
    }

    fn create_query(&self, statement: &str, language: &str) -> Result<Query, Thrown> {
        self.wrapped().create_query(statement, language)
    }

    fn create_query_builder(&self) -> Result<QueryBuilder, Thrown> {
        self.wrapped().create_query_builder()
    }

    fn create_phpcr_query_builder(&self) -> Result<PhpcrQueryBuilder, Thrown> {
        self.wrapped().create_phpcr_query_builder()
    }

    fn get_documents_by_phpcr_query(
        &self,
        query: &Arc<dyn QueryInterface>,
        class_name: Option<&str>,
        primary_selector: Option<&str>,
    ) -> Result<Documents, Thrown> {
        self.wrapped()
            .get_documents_by_phpcr_query(query, class_name, primary_selector)
    }

    fn bind_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        self.wrapped().bind_translation(document, locale)
    }

    fn remove_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown> {
        self.wrapped().remove_translation(document, locale)
    }

    fn get_locales_for(
        &self,
        document: &Object,
        include_fallbacks: bool,
    ) -> Result<Vec<String>, Thrown> {
        self.wrapped().get_locales_for(document, include_fallbacks)
    }

    fn is_document_translatable(&self, document: &Object) -> Result<bool, Thrown> {
        self.wrapped().is_document_translatable(document)
    }

    fn r#move(&self, document: &Object, target_path: &str) -> Result<(), Thrown> {
        self.wrapped().r#move(document, target_path)
    }

    fn reorder(
        &self,
        document: &Object,
        src_name: &str,
        target_name: &str,
        before: bool,
    ) -> Result<(), Thrown> {
        self.wrapped()
            .reorder(document, src_name, target_name, before)
    }

    fn get_children(
        &self,
        document: &Object,
        filter: Option<Filter>,
        fetch_depth: i64,
        locale: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        self.wrapped()
            .get_children(document, filter, fetch_depth, locale)
    }

    fn get_referrers(
        &self,
        document: &Object,
        r#type: Option<&str>,
        name: Option<&str>,
        locale: Option<&str>,
        ref_class: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown> {
        self.wrapped()
            .get_referrers(document, r#type, name, locale, ref_class)
    }

    fn get_reference(&self, document_name: &str, id: &str) -> Result<Object, Thrown> {
        self.wrapped().get_reference(document_name, id)
    }

    fn checkin(&self, document: &Object) -> Result<(), Thrown> {
        self.wrapped().checkin(document)
    }

    fn checkout(&self, document: &Object) -> Result<(), Thrown> {
        self.wrapped().checkout(document)
    }

    fn checkpoint(&self, document: &Object) -> Result<(), Thrown> {
        self.wrapped().checkpoint(document)
    }

    fn restore_version(
        &self,
        document_version: &Object,
        remove_existing: bool,
    ) -> Result<(), Thrown> {
        self.wrapped()
            .restore_version(document_version, remove_existing)
    }

    fn remove_version(&self, document_version: &Object) -> Result<(), Thrown> {
        self.wrapped().remove_version(document_version)
    }

    fn get_all_linear_versions(&self, document: &Object, limit: i64) -> Result<PhpArray, Thrown> {
        self.wrapped().get_all_linear_versions(document, limit)
    }

    fn find_version_by_name(
        &self,
        class_name: Option<&str>,
        id: &str,
        version_name: &str,
    ) -> Result<Option<Object>, Thrown> {
        self.wrapped()
            .find_version_by_name(class_name, id, version_name)
    }

    fn get_unit_of_work(&self) -> Arc<UnitOfWork> {
        self.wrapped().get_unit_of_work()
    }

    fn flush_documents(&self, documents: &[Object]) -> Result<(), Thrown> {
        self.wrapped().flush_documents(documents)
    }

    fn close(&self) -> Result<(), Thrown> {
        self.wrapped().close()
    }

    fn get_node_for_document(&self, document: &Object) -> Result<Arc<dyn NodeInterface>, Thrown> {
        self.wrapped().get_node_for_document(document)
    }

    fn get_document_id(&self, document: &Object) -> Result<String, Thrown> {
        self.wrapped().get_document_id(document)
    }
}
