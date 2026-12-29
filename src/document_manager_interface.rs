//! What a document manager does.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/DocumentManagerInterface.php

use std::sync::{Arc, Weak};

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::EventManager;
use php2rs_doctrine_persistence::ObjectManager;
use php2rs_phpcr_phpcr::query::QueryInterface;
use php2rs_phpcr_phpcr::{Filter, NodeInterface, SessionInterface};
use php2rs_phpcr_phpcr_utils::qom::QueryBuilder as PhpcrQueryBuilder;

use crate::configuration::Configuration;
use crate::mapping::ClassMetadata;
use crate::persistent_collection::PersistentCollection;
use crate::proxy::ProxyFactory;
use crate::query::Query;
use crate::query::builder::QueryBuilder;
use crate::repository::DocumentRepositoryInterface;
use crate::translation::locale_chooser::LocaleChooserInterface;
use crate::translation::translation_strategy::TranslationStrategyInterface;
use crate::unit_of_work::UnitOfWork;

/// Documents by path.
pub type Documents = IndexMap<String, Object>;

/// `Doctrine\ODM\PHPCR\DocumentManagerInterface`.
///
/// Some methods have a more special signature than the method of
/// `ObjectManager` with the same name. They have another name here:
///
/// | PHP | Here |
/// |---|---|
/// | `find(?string, $id)` | [`find_document`](Self::find_document) |
/// | `flush($document)` | [`flush_documents`](Self::flush_documents) |
/// | `getClassMetadata()` | [`get_document_metadata`](Self::get_document_metadata) |
/// | `getRepository()` | [`get_document_repository`](Self::get_document_repository) |
pub trait DocumentManagerInterface: ObjectManager {
    /// `getClassMetadata()`.
    fn get_document_metadata(&self, class_name: &str) -> Result<Arc<ClassMetadata>, Thrown>;

    /// `getRepository()`.
    fn get_document_repository(
        &self,
        class_name: &str,
    ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown>;

    /// Sets the translation strategy for a value of `translator` in the
    /// mapping.
    fn set_translation_strategy(&self, key: &str, strategy: Arc<dyn TranslationStrategyInterface>);

    /// The translation strategy for a value of `translator` in the mapping.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for an unknown key.
    fn get_translation_strategy(
        &self,
        key: &str,
    ) -> Result<Arc<dyn TranslationStrategyInterface>, Thrown>;

    /// Whether there is a locale chooser.
    fn has_locale_chooser_strategy(&self) -> bool;

    /// The locale chooser.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` when there is none.
    fn get_locale_chooser_strategy(&self) -> Result<Arc<dyn LocaleChooserInterface>, Thrown>;

    /// Sets the locale chooser: documents with translated fields need one.
    fn set_locale_chooser_strategy(&self, strategy: Arc<dyn LocaleChooserInterface>);

    /// The proxy factory.
    fn get_proxy_factory(&self) -> Arc<ProxyFactory>;

    /// The event manager.
    fn get_event_manager(&self) -> Arc<EventManager>;

    /// The PHPCR session.
    fn get_phpcr_session(&self) -> Arc<dyn SessionInterface>;

    /// The configuration.
    fn get_configuration(&self) -> Arc<Configuration>;

    /// Whether [`close`](Self::close) was not called.
    fn is_open(&self) -> bool;

    /// `find()`: the document with the path or the UUID. `None` when there
    /// is no node, or when the document is not of the class `class_name`.
    fn find_document(&self, class_name: Option<&str>, id: &str) -> Result<Option<Object>, Thrown>;

    /// The documents with the paths or the UUIDs that exist, by path.
    fn find_many(&self, class_name: Option<&str>, ids: &[String]) -> Result<Documents, Thrown>;

    /// The document with the path or the UUID in one locale. `fallback`
    /// permits other locales.
    ///
    /// # Errors
    ///
    /// `MissingTranslationException` when there is no translation, and
    /// `ClassMismatchException` for a document of another class.
    fn find_translation(
        &self,
        class_name: Option<&str>,
        id: &str,
        locale: &str,
        fallback: bool,
    ) -> Result<Option<Object>, Thrown>;

    /// Quotes a value for an SQL2 statement. `type` is one of the
    /// `PropertyType` constants.
    fn quote(&self, val: &Value, r#type: i64) -> Result<String, Thrown>;

    /// Escapes the characters with a meaning in a full text search.
    fn escape_full_text(&self, string: &str) -> String;

    /// A PHPCR query.
    fn create_phpcr_query(
        &self,
        statement: &str,
        language: &str,
    ) -> Result<Arc<dyn QueryInterface>, Thrown>;

    /// A query for documents.
    fn create_query(&self, statement: &str, language: &str) -> Result<Query, Thrown>;

    /// The fluent query builder.
    fn create_query_builder(&self) -> Result<QueryBuilder, Thrown>;

    /// The query builder of `phpcr-utils`.
    fn create_phpcr_query_builder(&self) -> Result<PhpcrQueryBuilder, Thrown>;

    /// The documents for the rows of a PHPCR query, by path.
    /// `primary_selector` names the selector whose nodes are wanted.
    fn get_documents_by_phpcr_query(
        &self,
        query: &Arc<dyn QueryInterface>,
        class_name: Option<&str>,
        primary_selector: Option<&str>,
    ) -> Result<Documents, Thrown>;

    /// Takes the translated fields of the document as the translation in
    /// the locale. The document must be managed.
    fn bind_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown>;

    /// Removes the translation in the locale.
    fn remove_translation(&self, document: &Object, locale: &str) -> Result<(), Thrown>;

    /// The locales of the document's translations, with their fallback
    /// locales on request.
    fn get_locales_for(
        &self,
        document: &Object,
        include_fallbacks: bool,
    ) -> Result<Vec<String>, Thrown>;

    /// Whether the class of the document has translated fields.
    fn is_document_translatable(&self, document: &Object) -> Result<bool, Thrown>;

    /// Moves the document on the next flush.
    fn r#move(&self, document: &Object, target_path: &str) -> Result<(), Thrown>;

    /// Moves the child `src_name` of the document to the child
    /// `target_name` on the next flush.
    fn reorder(
        &self,
        document: &Object,
        src_name: &str,
        target_name: &str,
        before: bool,
    ) -> Result<(), Thrown>;

    /// The children of the document whose names agree with the filter.
    fn get_children(
        &self,
        document: &Object,
        filter: Option<Filter>,
        fetch_depth: i64,
        locale: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown>;

    /// The documents that refer to the document: see
    /// [`ReferrersCollection::new`](crate::ReferrersCollection::new).
    fn get_referrers(
        &self,
        document: &Object,
        r#type: Option<&str>,
        name: Option<&str>,
        locale: Option<&str>,
        ref_class: Option<&str>,
    ) -> Result<Arc<PersistentCollection>, Thrown>;

    /// The document if it is loaded, else a proxy for it.
    fn get_reference(&self, document_name: &str, id: &str) -> Result<Object, Thrown>;

    /// Makes a version of the document, which is read-only then.
    fn checkin(&self, document: &Object) -> Result<(), Thrown>;

    /// Makes a document writable after [`checkin`](Self::checkin).
    fn checkout(&self, document: &Object) -> Result<(), Thrown>;

    /// Makes a version of the document, which stays writable.
    fn checkpoint(&self, document: &Object) -> Result<(), Thrown>;

    /// Takes back a version that
    /// [`find_version_by_name`](Self::find_version_by_name) gave.
    fn restore_version(
        &self,
        document_version: &Object,
        remove_existing: bool,
    ) -> Result<(), Thrown>;

    /// Removes a version from the history.
    fn remove_version(&self, document_version: &Object) -> Result<(), Thrown>;

    /// The versions of the document: `name` and `created` of each, by name.
    /// `limit` is -1 for all.
    fn get_all_linear_versions(&self, document: &Object, limit: i64) -> Result<PhpArray, Thrown>;

    /// A version of the document with the path or the UUID. It is not
    /// managed.
    fn find_version_by_name(
        &self,
        class_name: Option<&str>,
        id: &str,
        version_name: &str,
    ) -> Result<Option<Object>, Thrown>;

    /// The unit of work.
    fn get_unit_of_work(&self) -> Arc<UnitOfWork>;

    /// `flush($documents)`: writes the changes of only these documents.
    fn flush_documents(&self, documents: &[Object]) -> Result<(), Thrown>;

    /// Clears the manager, which permits no more changes.
    fn close(&self) -> Result<(), Thrown>;

    /// The PHPCR node of the document.
    fn get_node_for_document(&self, document: &Object) -> Result<Arc<dyn NodeInterface>, Thrown>;

    /// The path of the document.
    fn get_document_id(&self, document: &Object) -> Result<String, Thrown>;
}

/// `$manager instanceof DocumentManagerInterface ? $manager : null` for an
/// `ObjectManager`, such as the one that a data fixture gets.
///
/// A decorator of its own type answers with its
/// [`into_any()`](ObjectManager::into_any).
pub fn document_manager_of(
    manager: Arc<dyn ObjectManager>,
) -> Option<Arc<dyn DocumentManagerInterface>> {
    manager
        .into_any()?
        .downcast::<Arc<dyn DocumentManagerInterface>>()
        .ok()
        .map(|dm| *dm)
}

/// The manager that a part of it refers to.
///
/// # Errors
///
/// PHP's `Error` when nothing holds the manager any more. (PHP keeps it
/// alive.)
pub fn upgrade(
    dm: &Weak<dyn DocumentManagerInterface>,
) -> Result<Arc<dyn DocumentManagerInterface>, Thrown> {
    dm.upgrade()
        .ok_or_else(|| Thrown::new("Error", "The document manager does not exist any more", 0))
}
