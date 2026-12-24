//! The document manager of the tests.
//!
//! Upstream: doctrine/phpcr-odm tests/Doctrine/Tests/ODM/PHPCR/PHPCRFunctionalTestCase.php

use std::any::Any;
use std::cell::OnceCell;
use std::ops::Deref;
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_persistence::ObjectManager;
use php2rs_doctrine_persistence::event::{LifecycleEventArgs, ManagerEventArgs};
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory;
use php2rs_doctrine_phpcr_odm::collection_object::ArrayCollectionObject;
use php2rs_doctrine_phpcr_odm::event::{MoveEventArgs, PreUpdateEventArgs};
use php2rs_doctrine_phpcr_odm::mapping::driver::AttributeDriver;
use php2rs_doctrine_phpcr_odm::mapping::{ClassMetadata, ClassMetadataFactory};
use php2rs_doctrine_phpcr_odm::object::Call;
use php2rs_doctrine_phpcr_odm::query::Query;
use php2rs_doctrine_phpcr_odm::repository::DocumentRepositoryInterface;
use php2rs_doctrine_phpcr_odm::translation::LOCALE_NAMESPACE;
use php2rs_doctrine_phpcr_odm::translation::locale_chooser::LocaleChooser;
use php2rs_doctrine_phpcr_odm::{
    Configuration, DocumentManager, DocumentManagerInterface, Documents, NodeTypeRegistrator,
    PersistentCollection, object,
};
use php2rs_jackalope_jackalope::{Item, Node};
use php2rs_jackalope_jackalope_doctrine_dbal::{
    Parameters, RepositoryFactoryDoctrineDbal, RepositorySchema, RepositorySchemaOptions,
};
use php2rs_phpcr_phpcr::{
    CredentialsInterface, Filter, NodeInterface, RepositoryFactoryInterface, SessionInterface,
    SimpleCredentials,
};
use php2rust_doctrine_dbal::{Connection, DriverManager};

use super::assertions::object;
use super::php::{entries, text, texts};
use super::{TestResult, models};

const TESTS: &str = "Doctrine/Tests/Models";

thread_local! {
    /// The connection of this test: every test runs in a thread of its own.
    static CONNECTION: OnceCell<Arc<Connection>> = const { OnceCell::new() };
}

/// The connection to an SQLite database in memory, with the schema of
/// Jackalope. The sessions of one test share it.
fn connection() -> TestResult<Arc<Connection>> {
    if let Some(connection) = CONNECTION.with(|cell| cell.get().cloned()) {
        return Ok(connection);
    }
    let params = PhpArray::from_iter([
        ("driver", Value::from("pdo_sqlite")),
        ("memory", Value::Bool(true)),
    ]);
    let connection = Arc::new(DriverManager::get_connection(params, None).unwrap());
    RepositorySchema::new(
        RepositorySchemaOptions::default(),
        Some(Arc::clone(&connection)),
    )?
    .reset()?;
    CONNECTION
        .with(|cell| cell.set(Arc::clone(&connection)))
        .unwrap();
    Ok(connection)
}

/// A new session of Jackalope, with the node types of the ODM.
pub fn session() -> TestResult<Arc<dyn SessionInterface>> {
    let params = PhpArray::from(Parameters::new(connection()?));
    let repository = RepositoryFactoryDoctrineDbal
        .get_repository(Some(&params))?
        .expect("a repository");
    let credentials: Arc<dyn CredentialsInterface> = Arc::new(SimpleCredentials::new("admin", ""));
    let session = repository.login(Some(&credentials), Some("default"))?;
    NodeTypeRegistrator.register_node_types(&*session)?;
    Ok(session)
}

/// `createDocumentManager()`.
pub fn create_document_manager() -> TestResult<Dm> {
    document_manager_with(
        Configuration::new(),
        AttributeDriver::new(vec![TESTS.to_owned()]),
    )
}

/// A manager with another configuration and driver.
pub fn document_manager_with(config: Configuration, driver: AttributeDriver) -> TestResult<Dm> {
    models::register();
    config.set_metadata_driver_impl(Arc::new(driver), true);
    DocumentManager::create(session()?, Some(Arc::new(config)), None)
        .map(|manager| Dm(manager as _))
}

/// `resetFunctionalNode()`.
pub fn reset_functional_node(dm: &Dm) -> TestResult<Arc<dyn NodeInterface>> {
    let session = dm.get_phpcr_session();
    let root = session.get_node("/", -1)?;
    if root.has_node("functional")? {
        root.get_node("functional")?.remove()?;
        session.save()?;
    }
    let node = root.add_node("functional", None)?;
    session.save()?;
    dm.clear()?;
    Ok(node)
}

/// A document manager with methods for PHP values.
#[derive(Clone)]
pub struct Dm(pub Arc<dyn DocumentManagerInterface>);

impl Deref for Dm {
    type Target = Arc<dyn DocumentManagerInterface>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// A text that can be `null`.
pub trait OptionalText<'a> {
    fn optional(self) -> Option<&'a str>;
}

impl<'a> OptionalText<'a> for Option<&'a str> {
    fn optional(self) -> Self {
        self
    }
}

impl<'a> OptionalText<'a> for &'a str {
    fn optional(self) -> Option<&'a str> {
        Some(self)
    }
}

impl<'a> OptionalText<'a> for &'a String {
    fn optional(self) -> Option<&'a str> {
        Some(self)
    }
}

fn optional(object: Option<Object>) -> Value {
    object.map_or(Value::Null, Value::Object)
}

/// The documents by path, as PHP's collection of them.
pub fn many(documents: Documents) -> Value {
    Value::Array(
        documents
            .into_iter()
            .map(|(path, document)| (Key::from(path), Value::Object(document)))
            .collect(),
    )
}

impl Dm {
    pub fn clear(&self) -> TestResult {
        ObjectManager::clear(&*self.0)
    }

    pub fn flush(&self) -> TestResult {
        ObjectManager::flush(&*self.0)
    }

    /// `flush($document)`: one document, or a list of them.
    pub fn flush_only(&self, documents: &Value) -> TestResult {
        let documents: Vec<Object> = match documents {
            Value::Array(array) => array.values().map(object).collect(),
            document => vec![object(document)],
        };
        self.0.flush_documents(&documents)
    }

    pub fn find<'a>(&self, class: impl OptionalText<'a>, id: &str) -> TestResult<Value> {
        self.0.find_document(class.optional(), id).map(optional)
    }

    pub fn find_many<'a>(&self, class: impl OptionalText<'a>, ids: &[String]) -> TestResult<Value> {
        self.0.find_many(class.optional(), ids).map(many)
    }

    pub fn find_translation<'a>(
        &self,
        class: impl OptionalText<'a>,
        id: &str,
        locale: &str,
        fallback: bool,
    ) -> TestResult<Value> {
        self.0
            .find_translation(class.optional(), id, locale, fallback)
            .map(optional)
    }

    pub fn persist(&self, document: &Value) -> TestResult {
        ObjectManager::persist(&*self.0, &object(document))
    }

    pub fn remove(&self, document: &Value) -> TestResult {
        ObjectManager::remove(&*self.0, &object(document))
    }

    pub fn detach(&self, document: &Value) -> TestResult {
        ObjectManager::detach(&*self.0, &object(document))
    }

    pub fn refresh(&self, document: &Value) -> TestResult {
        ObjectManager::refresh(&*self.0, &object(document))
    }

    pub fn contains(&self, document: &Value) -> TestResult<bool> {
        Ok(ObjectManager::contains(&*self.0, &object(document)))
    }

    pub fn bind_translation(&self, document: &Value, locale: &str) -> TestResult {
        self.0.bind_translation(&object(document), locale)
    }

    pub fn remove_translation(&self, document: &Value, locale: &str) -> TestResult {
        self.0.remove_translation(&object(document), locale)
    }

    pub fn get_locales_for(&self, document: &Value, fallbacks: bool) -> TestResult<Value> {
        self.0
            .get_locales_for(&object(document), fallbacks)
            .map(super::php::list)
    }

    pub fn move_to(&self, document: &Value, path: &str) -> TestResult {
        self.0.r#move(&object(document), path)
    }

    pub fn reorder(&self, document: &Value, name: &str, target: &str, before: bool) -> TestResult {
        self.0.reorder(&object(document), name, target, before)
    }

    pub fn get_children(
        &self,
        document: &Value,
        filter: Option<&str>,
        fetch_depth: i64,
        locale: Option<&str>,
    ) -> TestResult<Value> {
        let filter = filter.map(|filter| Filter::Pattern(filter.to_owned()));
        self.0
            .get_children(&object(document), filter, fetch_depth, locale)
            .map(|collection| Value::Object(collection as _))
    }

    pub fn get_referrers(
        &self,
        document: &Value,
        r#type: Option<&str>,
        name: Option<&str>,
    ) -> TestResult<Value> {
        self.0
            .get_referrers(&object(document), r#type, name, None, None)
            .map(|collection: Arc<PersistentCollection>| Value::Object(collection as _))
    }

    pub fn get_reference(&self, class: &str, id: &str) -> TestResult<Value> {
        self.0.get_reference(class, id).map(Value::Object)
    }

    pub fn get_class_metadata(&self, class: &str) -> TestResult<Arc<ClassMetadata>> {
        self.0.get_document_metadata(class)
    }

    pub fn get_repository(&self, class: &str) -> TestResult<Repository> {
        self.0.get_document_repository(class).map(Repository)
    }

    pub fn get_document_id(&self, document: &Value) -> TestResult<String> {
        self.0.get_unit_of_work().get_document_id(&object(document))
    }
}

/// A repository with methods for PHP values.
pub struct Repository(pub Arc<dyn DocumentRepositoryInterface>);

impl Repository {
    pub fn find(&self, id: &str) -> TestResult<Value> {
        self.0.find(&Value::from(id)).map(optional)
    }

    pub fn find_by(
        &self,
        criteria: &Value,
        order_by: Option<&Value>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> TestResult<Value> {
        let array = |value: &Value| value.as_array().expect("an array").clone();
        let order_by = order_by.map(array);
        let repository = self.0.base().expect("a DocumentRepository");
        repository
            .find_documents_by(&array(criteria), order_by.as_ref(), limit, offset)
            .map(Value::Array)
    }

    pub fn find_many(&self, ids: &[String]) -> TestResult<Value> {
        self.0
            .base()
            .expect("a DocumentRepository")
            .find_many(ids)
            .map(many)
    }

    pub fn find_one_by(&self, criteria: &Value) -> TestResult<Value> {
        self.0
            .find_one_by(criteria.as_array().expect("an array"))
            .map(optional)
    }
}

/// An event listener whose methods are those of a PHP object.
pub struct ObjectListener(pub Object);

impl EventListener for ObjectListener {
    fn call(&self, event_name: &str, event_args: &dyn EventArgs) -> Result<(), ListenerError> {
        object::call_method(&self.0, event_name, event_args)
            .map_err(|error: Thrown| Box::new(error) as ListenerError)
    }
}

/// The listener for `$evm->addEventListener($events, $listener)`.
pub fn object_listener(value: &Value) -> Arc<dyn EventListener> {
    Arc::new(ObjectListener(object(value)))
}

/// `$query->execute()`: the documents.
pub fn documents(query: &Query) -> TestResult<Value> {
    let documents = query.execute(None, None)?.into_documents();
    let elements = documents.expect("documents").to_array();
    Ok(ArrayCollectionObject::value(elements))
}

/// `$class->mappings[$field][$key] = $value`.
pub fn set_mapping(class: &ClassMetadata, field: &str, key: &str, value: i64) {
    class.update(|metadata| metadata.mappings[field].set(key, value));
}

/// `new LocaleChooser($preference, $default)`.
pub fn locale_chooser(preference: &Value, default: &str) -> Arc<LocaleChooser> {
    let preference = entries(preference)
        .unwrap()
        .iter()
        .map(|(locale, order)| (text(locale), texts(order).unwrap()))
        .collect();
    Arc::new(LocaleChooser::new(preference, default).unwrap())
}

/// `AttributeTranslationStrategyTest::propertyNameForLocale()`.
pub fn property_name_for_locale(locale: &str, property: &str) -> String {
    format!("{LOCALE_NAMESPACE}:{locale}-{property}")
}

/// `$factory->getMetadataFor($class)`.
pub fn metadata_for(factory: &ClassMetadataFactory, class: &str) -> TestResult<Arc<ClassMetadata>> {
    AbstractClassMetadataFactory::get_metadata_for(factory, class)
}

/// `$node->isDeleted()` of Jackalope.
pub fn is_deleted(node: &Arc<dyn NodeInterface>) -> bool {
    let node: &dyn Any = &**node;
    node.downcast_ref::<Node>()
        .expect("a node of Jackalope")
        .is_deleted()
}

/// The event arguments of a lifecycle callback or a listener.
pub fn event_args<T: EventArgs>(call: Call<'_>) -> &T {
    let args: &dyn Any = call.event.expect("event arguments");
    args.downcast_ref()
        .expect("the class of the event arguments")
}

/// `$args->getObject()`.
#[expect(clippy::option_if_let_else, reason = "a chain of classes")]
pub fn event_object(call: Call<'_>) -> Value {
    let args: &dyn Any = call.event.expect("event arguments");
    let object = if let Some(args) = args.downcast_ref::<LifecycleEventArgs>() {
        args.get_object()
    } else if let Some(args) = args.downcast_ref::<PreUpdateEventArgs>() {
        args.get_object()
    } else {
        event_args::<MoveEventArgs>(call).get_object()
    };
    Value::Object(Arc::clone(object))
}

/// `$args->getObjectManager()`.
#[expect(clippy::option_if_let_else, reason = "a chain of classes")]
pub fn event_manager(call: Call<'_>) -> EventObjectManager {
    let args: &dyn Any = call.event.expect("event arguments");
    let manager = if let Some(args) = args.downcast_ref::<LifecycleEventArgs>() {
        args.get_object_manager()
    } else if let Some(args) = args.downcast_ref::<PreUpdateEventArgs>() {
        args.get_object_manager()
    } else {
        event_args::<ManagerEventArgs>(call).get_object_manager()
    };
    EventObjectManager(Arc::clone(manager))
}

/// The object manager in event arguments.
pub struct EventObjectManager(Arc<dyn ObjectManager>);

impl EventObjectManager {
    pub fn persist(&self, document: &Value) -> TestResult {
        self.0.persist(&object(document))
    }

    pub fn flush(&self) -> TestResult {
        self.0.flush()
    }
}
