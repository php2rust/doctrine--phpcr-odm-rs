# phpcr-odm

A port of `doctrine/phpcr-odm` 3.0.0 (`db00e550`): the Doctrine object
document mapper for PHPCR. MIT; source and tests copyright Doctrine Project.
Unofficial, not affiliated with or endorsed by the Doctrine project.

A program declares its document classes one time, with the attributes of
their properties. A document is then an object of such a class:

```rust
use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_doctrine_persistence::ObjectManager;
use php2rs_doctrine_persistence::php_reflection::{ClassInfo, PropertyInfo, register_class};
use php2rs_doctrine_phpcr_odm::mapping::attributes::{
    ClassAttributes, Document, Field, Id, register_attributes,
};
use php2rs_doctrine_phpcr_odm::mapping::driver::AttributeDriver;
use php2rs_doctrine_phpcr_odm::object::construct;
use php2rs_doctrine_phpcr_odm::{Configuration, DocumentManager, NodeTypeRegistrator};
use php2rs_phpcr_phpcr::SessionInterface;

const ARTICLE: &str = "App\\Document\\Article";

fn declare_documents() {
    register_class(
        ClassInfo::class(ARTICLE)
            .property(PropertyInfo::typed("id", "string", false))
            .property(PropertyInfo::typed("title", "string", false)),
    );
    register_attributes(
        ClassAttributes::new(ARTICLE)
            .class(Document::default())
            .property("id", [Id::default().into()])
            .property("title", [Field::of_type("string").into()]),
    );
}

fn example(session: Arc<dyn SessionInterface>) -> Result<(), Thrown> {
    declare_documents();
    // One time for each repository.
    NodeTypeRegistrator.register_node_types(&*session)?;

    let config = Configuration::new();
    config.set_metadata_driver_impl(
        Arc::new(AttributeDriver::new(vec!["src/Document".to_owned()])),
        true,
    );
    let dm = DocumentManager::create(session, Some(Arc::new(config)), None)?;

    let article = construct(ARTICLE, &[])?;
    article.assign("id", "/hello")?;
    article.assign("title", "Hello")?;
    let article: Object = article;
    dm.persist(&article)?;
    dm.flush()?;

    let found = ObjectManager::find(&*dm, ARTICLE, &Value::from("/hello"))?;
    assert!(found.is_some());
    Ok(())
}
```

`session` is a session of any repository that implements
`php2rs-phpcr-phpcr`, such as `php2rs-jackalope-jackalope-doctrine-dbal`.

| Contract | Source | Evidence |
|---|---|---|
| `DocumentManager`, `UnitOfWork`: find, persist, remove, merge, detach, refresh, move, reorder, flush, events | `DocumentManager.php`, `UnitOfWork.php` | the functional tests; recorded scenarios |
| `mapping`: `ClassMetadata`, its factory, and the attribute, XML and YAML drivers | `Mapping/` | the mapping tests, with the mapping files of upstream |
| `PersistentCollection` and the collections of children, references and referrers | `*Collection.php` | the functional tests |
| `query`: `Query`, the query builder, the converter to PHPCR, the expressions | `Query/` | the query tests; the functional tests of queries |
| `translation`: the strategies `attribute` and `child`, the locale chooser | `Translation/` | the translation tests |
| `id`: the generators of paths | `Id/` | their tests |
| `document`: `Generic`, `Folder`, `File`, `Resource` | `Document/` | `FolderTest`, `FileTest` and others |
| `proxy`: documents that load themselves | `Proxy/` | `ProxyFactoryTest`; the functional tests |
| `repository`, `DocumentRepository` | `Repository/`, `DocumentRepository.php` | their tests |
| `tools::helper`: `PrefetchHelper`, `TranslationConverter`, `UniqueNodeTypeHelper`; `tools::test` | `Tools/` | their tests |
| `tools::console` (feature `console`): the commands, the helper, and `application()`, which is `bin/phpcrodm` | `Tools/Console/`, `bin/phpcrodm.php` | the tests of the commands; the recorded output of the reference of the query builder |
| versions of documents | `UnitOfWork.php` | see below |

The recorded scenarios (`tests/data/odm.json`) are 35 scenarios that PHP and
the port do on Jackalope Doctrine DBAL with SQLite. The tests compare each
answer and error, and the output of the commands.

The feature `jackalope` adds the fetch depth, which PHP sets on a session of
Jackalope: `UnitOfWork::set_fetch_depth()`. For another session, or without
the feature, the fetch depth has no effect.

What PHP does in another way:

- PHP reads the classes and the attributes from the source. Here a program
  declares them with `register_class()`, `register_attributes()` and, for
  methods such as the callbacks of events, `object::register_method()`.
- A proxy is an object of a class that the port declares in memory. There
  are no generated PHP files, so `doctrine:phpcr:generate-proxies` declares
  the classes and writes no files.
- Collections do not keep their document or the manager alive. The program
  keeps the manager as long as it uses the documents.
- A class and its parent that have a private property with the same name
  share the value.
- The helper sets of the console have two helpers, `phpcr` and `dm`, where
  PHP has one object with two names.
- The MIME type of a file comes from the crate `pure-magic`, and the
  character set from rules of the port. PHP uses libmagic, which knows more
  types.
- `spl_object_hash()` in a text is the address of the object.

Kept as upstream has it:

- `ConverterPhpcr` uses the condition for child nodes for a condition
  "same document" of a join, and does not use its path.
- `getAllLinearVersions()` does not use the limit.
- A text in a field for a reference is a `TypeError` when the manager
  computes the changes.

Not reproduced, and so not claimed:

- The 33 tests of versions do not run. Upstream skips them for a repository
  without versions; of the repositories of PHP, only Jackrabbit has them.
  The methods are ported from the source, without evidence from a run.
- `Query\Expression\NodeLocalName` has no equivalent: in PHP its constructor
  always throws a `TypeError`.
- The warnings of PHP.
