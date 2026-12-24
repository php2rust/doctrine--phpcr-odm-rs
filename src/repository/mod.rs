//! What makes the repositories of the document classes.
//!
//! PHP makes a repository from the name of its class. Here
//! [`register_repository`] gives the constructor for a name.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Repository/RepositoryFactory.php

mod default_repository_factory;

use std::any::Any;
use std::sync::{Arc, RwLock};

pub use default_repository_factory::DefaultRepositoryFactory;
use php2rs_compatibility_tools::value::{Object, Thrown};
use php2rs_doctrine_persistence::ObjectRepository;
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo};
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::class_table;
use crate::document_manager_interface::DocumentManagerInterface;
use crate::document_repository::{self, DocumentRepository};
use crate::id::RepositoryIdInterface;
use crate::mapping::ClassMetadata;

/// `Doctrine\ODM\PHPCR\Repository\RepositoryFactory`.
pub trait RepositoryFactory: Send + Sync {
    /// The repository of a document class.
    fn get_repository(
        &self,
        dm: &Arc<dyn DocumentManagerInterface>,
        document_class: &str,
    ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown>;
}

/// A repository of the ODM: an `ObjectRepository` with what the ODM asks
/// of its class.
///
/// A repository class that extends [`DocumentRepository`] has one in a
/// field, returns it in [`base`](Self::base) and forwards the methods of
/// `ObjectRepository` to it.
pub trait DocumentRepositoryInterface: ObjectRepository + Any {
    /// `get_class($repository)`.
    fn class(&self) -> String;

    /// `parent`, for a class that extends [`DocumentRepository`].
    fn base(&self) -> Option<&DocumentRepository>;

    /// `$repository instanceof RepositoryIdInterface`.
    fn as_repository_id(&self) -> Option<&dyn RepositoryIdInterface> {
        None
    }

    /// `refreshDocumentForProxy()`: loads the document of a proxy. A
    /// repository without this method does nothing.
    fn refresh_document_for_proxy(&self, document: &Object) -> Result<(), Thrown> {
        self.base()
            .map_or(Ok(()), |base| base.load_document_for_proxy(document))
    }
}

impl dyn DocumentRepositoryInterface {
    /// The repository as its own type.
    pub fn downcast<T: Any + Send + Sync>(self: Arc<Self>) -> Option<Arc<T>> {
        (self as Arc<dyn Any + Send + Sync>).downcast::<T>().ok()
    }
}

/// `new $repositoryClassName($dm, $metadata)`.
pub type RepositoryConstructor = Arc<
    dyn Fn(
            &Arc<dyn DocumentManagerInterface>,
            &Arc<ClassMetadata>,
        ) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown>
        + Send
        + Sync,
>;

static CONSTRUCTORS: RwLock<Vec<(String, RepositoryConstructor)>> = RwLock::new(Vec::new());

/// Declares the repository class `class` and its constructor.
///
/// The class counts as one that extends `DocumentRepository`, unless
/// `php_reflection::register_class` declared it before.
pub fn register_repository(class: &str, constructor: RepositoryConstructor) {
    class_table::register();
    php_reflection::register_class(ClassInfo::class(class).extends(document_repository::CLASS));
    let mut constructors = CONSTRUCTORS.write().ignore_poison();
    constructors.retain(|(known, _)| !known.eq_ignore_ascii_case(class));
    constructors.push((class.to_owned(), constructor));
}

/// `new $class($dm, $metadata)`.
///
/// # Errors
///
/// PHP's `Error` for a class without a constructor, or what the
/// constructor throws.
pub fn create_repository(
    class: &str,
    dm: &Arc<dyn DocumentManagerInterface>,
    metadata: &Arc<ClassMetadata>,
) -> Result<Arc<dyn DocumentRepositoryInterface>, Thrown> {
    let class = class.trim_start_matches('\\');
    if class.eq_ignore_ascii_case(document_repository::CLASS) {
        return Ok(Arc::new(DocumentRepository::new(dm, metadata)));
    }
    let constructor = CONSTRUCTORS
        .read()
        .ignore_poison()
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(class))
        .map(|(_, constructor)| Arc::clone(constructor))
        .ok_or_else(|| Thrown::new("Error", format!("Class \"{class}\" not found"), 0))?;
    constructor(dm, metadata)
}
