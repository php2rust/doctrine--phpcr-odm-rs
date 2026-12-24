//! The repositories of the test models: each extends `DocumentRepository`,
//! and most of them have a `generateId()`.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_persistence::{ObjectRepository, php_reflection};
use php2rs_doctrine_phpcr_odm::DocumentRepository;
use php2rs_doctrine_phpcr_odm::id::RepositoryIdInterface;
use php2rs_doctrine_phpcr_odm::object::{Call, find_method};
use php2rs_doctrine_phpcr_odm::repository::{DocumentRepositoryInterface, register_repository};

use super::php::text;

const ID_INTERFACE: &str = "Doctrine\\ODM\\PHPCR\\Id\\RepositoryIdInterface";

const CLASSES: [&str; 16] = [
    "Doctrine\\Tests\\Models\\CMS\\CmsAddressRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsArticlePersonRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsItemRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsPageRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsPageTranslatableRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsProfileRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsTeamUserRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsUserRepository",
    "Doctrine\\Tests\\Models\\CMS\\CmsUserTranslatableRepository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User3Repository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenTestObjRepository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\Repository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Id\\ObjectRepositoryId",
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\DocumentRepository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\BarfooRepository",
    "Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\DocumentRepository",
];

/// Declares the constructors of the repositories.
pub fn register() {
    for class in CLASSES {
        register_repository(
            class,
            Arc::new(move |dm, metadata| {
                Ok(Arc::new(TestRepository {
                    class,
                    base: DocumentRepository::new(dm, metadata),
                }))
            }),
        );
    }
}

struct TestRepository {
    class: &'static str,
    base: DocumentRepository,
}

impl ObjectRepository for TestRepository {
    fn find(&self, id: &Value) -> Result<Option<Object>, Thrown> {
        self.base.find(id)
    }

    fn find_all(&self) -> Result<Vec<Object>, Thrown> {
        self.base.find_all()
    }

    fn find_by(
        &self,
        criteria: &PhpArray,
        order_by: Option<&PhpArray>,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<Object>, Thrown> {
        self.base.find_by(criteria, order_by, limit, offset)
    }

    fn find_one_by(&self, criteria: &PhpArray) -> Result<Option<Object>, Thrown> {
        self.base.find_one_by(criteria)
    }

    fn get_class_name(&self) -> String {
        self.base.get_class_name()
    }
}

impl RepositoryIdInterface for TestRepository {
    fn generate_id(&self, document: &Object, parent: Option<&Object>) -> Result<String, Thrown> {
        let body = find_method(self.class, "generateId").expect("generateId()");
        let value = |object: &Object| Value::Object(Arc::clone(object));
        let arguments = [value(document), parent.map_or(Value::Null, value)];
        body(document, Call::with(&arguments)).map(|id| text(&id))
    }
}

impl DocumentRepositoryInterface for TestRepository {
    fn class(&self) -> String {
        self.class.to_owned()
    }

    fn base(&self) -> Option<&DocumentRepository> {
        Some(&self.base)
    }

    fn as_repository_id(&self) -> Option<&dyn RepositoryIdInterface> {
        php_reflection::is_a(self.class, ID_INTERFACE).then_some(self as _)
    }
}
