//! The methods of the test models.
//!
//! Upstream: none

use php2rs_doctrine_phpcr_odm::event::PreUpdateEventArgs;
use php2rs_doctrine_phpcr_odm::object::{self, Call, method, register_method};

use super::prelude::*;

/// The class that gets the methods.
struct Class(&'static str);

impl Class {
    fn method(
        &self,
        name: &str,
        body: impl Fn(&Value, Call<'_>) -> TestResult<Value> + Send + Sync + 'static,
    ) {
        let body = method(move |this, call| body(&Value::Object(this.clone()), call));
        register_method(self.0, name, body);
    }
}

/// An optional argument.
fn argument_or(call: Call<'_>, index: usize, default: Value) -> Value {
    call.arguments.get(index).cloned().unwrap_or(default)
}

/// Declares the methods.
pub fn register() {
    cms_address();
    cms_address_repository();
    cms_article();
    cms_article_person();
    cms_article_person_repository();
    cms_group();
    cms_item();
    cms_item_repository();
    object_repository_id();
    cms_page();
    cms_page_repository();
    cms_page_translatable();
    cms_page_translatable_repository();
    cms_profile();
    cms_profile_repository();
    cms_team_user();
    cms_team_user_repository();
    cms_user();
    cms_user_repository();
    cms_user_translatable();
    cms_user_translatable_repository();
    parent_no_nodename_test_obj();
    parent_test_obj();
    parent_with_children_test_obj();
    ref_cascade_many_test_obj();
    ref_many_test_obj();
    ref_many_test_obj_path_strategy();
    ref_many_with_parent_test_obj_for_cascade();
    ref_ref_test_obj();
    ref_test_private_obj();
    article();
    comment();
    extended_versionable_article();
    full_versionable_article();
    full_versionable_article_with_children();
    inconsistent_versionable_article();
    invalid_versionable_article();
    non_versionable_article();
    versionable_article();
    user3_repository();
    changeset_listener();
    test_event_document_changer();
    test_reset_listener();
    test_persistence_listener();
    test_event_document_changer2();
    children_test_obj();
    children_test_obj_repository();
    test_reset_reordering_listener();
    testclass();
    extending_class();
    repository();
    lifecycle_callback_mapping_object();
}

fn cms_address() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsAddress");
    class.method("getId", |this, _| this.read("id"));
    class.method("getUser", |this, _| this.read("user"));
    class.method("getCountry", |this, _| this.read("country"));
    class.method("getZipCode", |this, _| this.read("zip"));
    class.method("getCity", |this, _| this.read("city"));
    class.method("setUser", |this, call| {
        let user = call.argument(0);
        if !this.read("user")?.identical(&user) {
            this.assign("user", &user)?;
            user.invoke("setAddress", slice::from_ref(this))?;
        }
        Ok(Value::Null)
    });
}

fn cms_address_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsAddressRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}_{}",
            text(&document.read("city")?),
            text(&document.read("zip")?)
        )))
    });
}

fn cms_article() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsArticle");
    class.method("__construct", |this, _| {
        this.assign("persons", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("setAuthor", |this, call| {
        let author = call.argument(0);
        this.assign("user", &author)?;
        Ok(Value::Null)
    });
    class.method("addPerson", |this, call| {
        let person = call.argument(0);
        this.read("persons")?
            .invoke("add", slice::from_ref(&person))?;
        Ok(Value::Null)
    });
    class.method("setPersons", |this, call| {
        let persons = call.argument(0);
        this.assign("persons", &persons)?;
        Ok(Value::Null)
    });
    class.method("getPersons", |this, _| this.read("persons"));
}

fn cms_article_person() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsArticlePerson");
    class.method("__construct", |this, _| {
        this.assign("articlesReferrers", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("setArticlesReferrers", |this, call| {
        let articles_referrers = call.argument(0);
        this.assign("articlesReferrers", &articles_referrers)?;
        Ok(Value::Null)
    });
    class.method("getArticlesReferrers", |this, _| {
        this.read("articlesReferrers")
    });
    class.method("setId", |this, call| {
        let id = call.argument(0);
        this.assign("id", &id)?;
        Ok(Value::Null)
    });
    class.method("getId", |this, _| this.read("id"));
    class.method("setName", |this, call| {
        let name = call.argument(0);
        this.assign("name", &name)?;
        Ok(Value::Null)
    });
    class.method("getName", |this, _| this.read("name"));
}

fn cms_article_person_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsArticlePersonRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("name")?)
        )))
    });
}

fn cms_group() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsGroup");
    class.method("setName", |this, call| {
        let name = call.argument(0);
        this.assign("name", &name)?;
        Ok(Value::Null)
    });
    class.method("getName", |this, _| this.read("name"));
    class.method("addUser", |this, call| {
        let user = call.argument(0);
        this.push("users", &user)?;
        Ok(Value::Null)
    });
    class.method("getUsers", |this, _| this.read("users"));
}

fn cms_item() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsItem");
    class.method("getId", |this, _| this.read("id"));
    class.method("setDocumentTarget", |this, call| {
        let document_target = call.argument(0);
        this.assign("documentTarget", &document_target)?;
        Ok(this.clone())
    });
    class.method("getDocumentTarget", |this, _| this.read("documentTarget"));
    class.method("setName", |this, call| {
        let name = call.argument(0);
        this.assign("name", &name)?;
        Ok(this.clone())
    });
    class.method("getName", |this, _| this.read("name"));
}

fn object_repository_id() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Id\\ObjectRepositoryId");
    class.method("generateId", |_, call| {
        if text(&call.argument(0).read("id")?) == "moo" {
            Ok(Value::from("generatedid"))
        } else {
            Err(Thrown::new("Exception", "", 0))
        }
    });
}

fn cms_item_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsItemRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("name")?)
        )))
    });
}

fn cms_page() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsPage");
    class.method("getId", |this, _| this.read("id"));
    class.method("setContent", |this, call| {
        let content = call.argument(0);
        this.assign("content", &content)?;
        Ok(this.clone())
    });
    class.method("getContent", |this, _| this.read("content"));
    class.method("setTitle", |this, call| {
        let title = call.argument(0);
        this.assign("title", &title)?;
        Ok(this.clone())
    });
    class.method("getTitle", |this, _| this.read("title"));
    class.method("setItems", |this, call| {
        let items = call.argument(0);
        this.assign("items", &items)?;
        Ok(this.clone())
    });
    class.method("getItems", |this, _| this.read("items"));
    class.method("addItem", |this, call| {
        let item = call.argument(0);
        this.push("items", &item)?;
        Ok(Value::Null)
    });
    class.method("removeItem", |this, call| {
        let item = call.argument(0);
        for (key, value) in entries(&this.read("items")?)? {
            if value.identical(&item) {
                this.unset("items", to_key(&key))?;
            }
        }
        Ok(Value::Null)
    });
}

fn cms_page_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsPageRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("title")?)
        )))
    });
}

fn cms_page_translatable() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsPageTranslatable");
    class.method("getId", |this, _| this.read("id"));
    class.method("setContent", |this, call| {
        let content = call.argument(0);
        this.assign("content", &content)?;
        Ok(this.clone())
    });
    class.method("getContent", |this, _| this.read("content"));
    class.method("setTitle", |this, call| {
        let title = call.argument(0);
        this.assign("title", &title)?;
        Ok(this.clone())
    });
    class.method("getTitle", |this, _| this.read("title"));
    class.method("setItems", |this, call| {
        let items = call.argument(0);
        this.assign("items", &items)?;
        Ok(this.clone())
    });
    class.method("getItems", |this, _| this.read("items"));
    class.method("addItem", |this, call| {
        let item = call.argument(0);
        this.push("items", &item)?;
        Ok(Value::Null)
    });
    class.method("removeItem", |this, call| {
        let item = call.argument(0);
        for (key, value) in entries(&this.read("items")?)? {
            if value.identical(&item) {
                this.unset("items", to_key(&key))?;
            }
        }
        Ok(Value::Null)
    });
    class.method("setLocale", |this, call| {
        let locale = call.argument(0);
        this.assign("locale", &locale)?;
        Ok(Value::Null)
    });
    class.method("getLocale", |this, _| this.read("locale"));
}

fn cms_page_translatable_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsPageTranslatableRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("title")?)
        )))
    });
}

fn cms_profile() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsProfile");
    class.method("getId", |this, _| this.read("id"));
    class.method("getUuid", |this, _| this.read("uuid"));
    class.method("setData", |this, call| {
        let data = call.argument(0);
        this.assign("data", &data)?;
        Ok(Value::Null)
    });
    class.method("getData", |this, _| this.read("data"));
    class.method("setUser", |this, call| {
        let user = call.argument(0);
        this.assign("user", &user)?;
        Ok(Value::Null)
    });
    class.method("getUser", |this, _| this.read("user"));
}

fn cms_profile_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsProfileRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}/{}",
            text(&document.read("user")?.read("username")?),
            text(&document.read("data")?)
        )))
    });
}

fn cms_team_user() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsTeamUser");
    class.method("setParentDocument", |this, call| {
        let parent = call.argument(0);
        this.assign("parent", &parent)?;
        Ok(Value::Null)
    });
}

fn cms_team_user_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsTeamUserRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);

        Ok(Value::from(format!(
            "{}/{}",
            text(&document.read("parent")?.read("id")?),
            text(&document.read("username")?)
        )))
    });
}

fn cms_user() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsUser");
    class.method("__construct", |this, _| {
        this.assign("articlesReferrers", array_collection(list::<Value>([])))?;
        this.assign("groups", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("getId", |this, _| this.read("id"));
    class.method("getStatus", |this, _| this.read("status"));
    class.method("getUsername", |this, _| this.read("username"));
    class.method("getName", |this, _| this.read("name"));
    class.method("setAddress", |this, call| {
        let address = call.argument(0);
        this.assign("address", &address)?;
        address.invoke("setUser", slice::from_ref(this))?;
        Ok(Value::Null)
    });
    class.method("getAddress", |this, _| this.read("address"));
    class.method("addGroup", |this, call| {
        let group = call.argument(0);
        this.push("groups", &group)?;
        group.invoke("addUser", slice::from_ref(this))?;
        Ok(Value::Null)
    });
    class.method("getGroups", |this, _| this.read("groups"));
    class.method("addProfile", |this, call| {
        let profile = call.argument(0);
        this.push("profiles", &profile)?;
        profile.invoke("setUser", slice::from_ref(this))?;
        Ok(Value::Null)
    });
    class.method("getProfiles", |this, _| this.read("profiles"));
}

fn cms_user_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsUserRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("username")?)
        )))
    });
}

fn cms_user_translatable() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsUserTranslatable");
    class.method("__construct", |this, _| {
        this.assign("articlesReferrers", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("getId", |this, _| this.read("id"));
    class.method("getStatus", |this, _| this.read("status"));
    class.method("getUsername", |this, _| this.read("username"));
    class.method("getName", |this, _| this.read("name"));
    class.method("setAddress", |this, call| {
        let address = call.argument(0);
        this.assign("address", &address)?;
        address.invoke("setUser", slice::from_ref(this))?;
        Ok(Value::Null)
    });
    class.method("getAddress", |this, _| this.read("address"));
    class.method("addGroup", |this, call| {
        let group = call.argument(0);
        this.push("groups", &group)?;
        group.invoke("addUser", slice::from_ref(this))?;
        Ok(Value::Null)
    });
    class.method("getGroups", |this, _| this.read("groups"));
}

fn cms_user_translatable_repository() {
    let class = Class("Doctrine\\Tests\\Models\\CMS\\CmsUserTranslatableRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("username")?)
        )))
    });
}

fn parent_no_nodename_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\ParentNoNodenameTestObj");
    class.method("getParentDocument", |this, _| this.read("parent"));
    class.method("setParentDocument", |this, call| {
        let parent = call.argument(0);
        this.assign("parent", &parent)?;
        Ok(Value::Null)
    });
}

fn parent_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\ParentTestObj");
    class.method("getParentDocument", |this, _| this.read("parent"));
    class.method("setParentDocument", |this, call| {
        let parent = call.argument(0);
        this.assign("parent", &parent)?;
        Ok(Value::Null)
    });
}

fn parent_with_children_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\ParentWithChildrenTestObj");
    class.method("getParentDocument", |this, _| this.read("parent"));
    class.method("setParentDocument", |this, call| {
        let parent = call.argument(0);
        this.assign("parent", &parent)?;
        Ok(Value::Null)
    });
}

fn ref_cascade_many_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefCascadeManyTestObj");
    class.method("__construct", |this, _| {
        this.assign("references", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
}

fn ref_many_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefManyTestObj");
    class.method("__construct", |this, _| {
        this.assign("references", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
}

fn ref_many_test_obj_path_strategy() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefManyTestObjPathStrategy");
    class.method("__construct", |this, _| {
        this.assign("references", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
}

fn ref_many_with_parent_test_obj_for_cascade() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefManyWithParentTestObjForCascade");
    class.method("setReferences", |this, call| {
        let references = call.argument(0);
        for (_, reference) in entries(&references)? {
            reference.invoke("setParentDocument", slice::from_ref(this))?;
        }
        this.assign("references", &references)?;
        Ok(Value::Null)
    });
    class.method("getReferences", |this, _| this.read("references"));
}

fn ref_ref_test_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefRefTestObj");
    class.method("getId", |this, _| this.read("id"));
    class.method("getName", |this, _| this.read("name"));
    class.method("setName", |this, call| {
        let name = call.argument(0);
        this.assign("name", &name)?;
        Ok(Value::Null)
    });
}

fn ref_test_private_obj() {
    let class = Class("Doctrine\\Tests\\Models\\References\\RefTestPrivateObj");
    class.method("getReference", |this, _| this.read("reference"));
    class.method("setReference", |this, call| {
        let r#ref = call.argument(0);
        this.assign("reference", &r#ref)?;
        Ok(Value::Null)
    });
}

fn article() {
    let class = Class("Doctrine\\Tests\\Models\\Translation\\Article");
    class.method("__construct", |this, _| {
        this.assign("children", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
    class.method("getChildren", |this, _| this.read("children"));
    class.method("setChildren", |this, call| {
        let children = call.argument(0);
        this.assign("children", &children)?;
        Ok(Value::Null)
    });
    class.method("setSettings", |this, call| {
        let settings = argument_or(call, 0, Value::Array(PhpArray::new()));
        this.assign("settings", &settings)?;
        Ok(Value::Null)
    });
    class.method("getSettings", |this, _| this.read("settings"));
}

fn comment() {
    let class = Class("Doctrine\\Tests\\Models\\Translation\\Comment");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn extended_versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\ExtendedVersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn full_versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\FullVersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn full_versionable_article_with_children() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\FullVersionableArticleWithChildren");
    class.method("__construct", |this, _| {
        this.assign("childArticles", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
    class.method("addChildArticle", |this, call| {
        let a = call.argument(0);
        this.read("childArticles")?
            .invoke("add", slice::from_ref(&a))?;
        Ok(Value::Null)
    });
}

fn inconsistent_versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\InconsistentVersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn invalid_versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\InvalidVersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn non_versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\NonVersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn versionable_article() {
    let class = Class("Doctrine\\Tests\\Models\\Versioning\\VersionableArticle");
    class.method("getText", |this, _| this.read("text"));
    class.method("setText", |this, call| {
        let text = call.argument(0);
        this.assign("text", &text)?;
        Ok(Value::Null)
    });
}

fn user3_repository() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\User3Repository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("username")?)
        )))
    });
}

fn changeset_listener() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\ChangesetListener");
    class.method("postUpdate", |this, _| {
        this.assign("count", increment(&this.read("count")?))?;
        Ok(Value::Null)
    });
}

fn test_event_document_changer() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestEventDocumentChanger");
    class.method("prePersist", |_, call| {
        let document = event_object(call);
        document.assign("name", "prepersist")?;
        Ok(Value::Null)
    });
    class.method("postPersist", |_, call| {
        let document = event_object(call);
        document.assign("username", "postpersist")?;
        Ok(Value::Null)
    });
    class.method("preUpdate", |_, call| {
        let document = event_object(call);
        document.assign("name", "preupdate")?;
        Ok(Value::Null)
    });
    class.method("postUpdate", |_, call| {
        let document = event_object(call);
        document.assign("username", "postupdate")?;
        Ok(Value::Null)
    });
    class.method("preMove", |this, call| {
        this.assign("preMove", true)?;
        let document = event_object(call);
        document.assign("name", "premove")?;
        // I try to update the name of the document but after move, the document should never be modified
        document.assign("username", "premove")?;
        Ok(Value::Null)
    });
    class.method("postMove", |_, call| {
        let document = event_object(call);
        document.assign(
            "username",
            format!("{}-postmove", text(&document.read("username")?)),
        )?;
        Ok(Value::Null)
    });
    class.method("preCreateTranslation", |_, call| {
        let document = event_object(call);
        document.assign("name", "preCreateTranslation")?;
        Ok(Value::Null)
    });
    class.method("preUpdateTranslation", |_, call| {
        let document = event_object(call);
        document.assign("name", "preUpdateTranslation")?;
        Ok(Value::Null)
    });
    class.method("postLoadTranslation", |_, call| {
        let document = event_object(call);
        document.assign("username", "loadTranslation")?;
        Ok(Value::Null)
    });
    class.method("preRemoveTranslation", |_, call| {
        let document = event_object(call);
        document.assign("name", "preRemoveTranslation")?;
        Ok(Value::Null)
    });
    class.method("postRemoveTranslation", |_, call| {
        let document = event_object(call);
        document.assign("username", "postRemoveTranslation")?;
        Ok(Value::Null)
    });
}

fn test_reset_listener() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestResetListener");
    class.method("prePersist", |_, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage")
            && document
                .read("content")?
                .is_instance_of("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\CmsPageContent")
        {
            let content_reference = map([("id", document.read("content")?.read("id")?)]);
            document.assign("content", serialized(&content_reference))?;
        }
        Ok(Value::Null)
    });
    class.method("postPersist", |_, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            let content_reference = unserialized(&document.read("content")?);
            if !Value::from(false).identical(&content_reference)
                && content_reference.has_key("id")?
            {
                // Load real object using $contentReference['id']
                let page_content = new(
                    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\CmsPageContent",
                    &[],
                )?;
                page_content.assign("id", 1)?;
                document.assign("content", &page_content)?;
            }
        }
        Ok(Value::Null)
    });
    class.method("preUpdate", |_, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage")
            && !Value::from("my-page").identical(&document.read("title")?)
        {
            document.assign("title", "my-page")?;
        }
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage")
            && document
                .read("content")?
                .is_instance_of("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\CmsPageContent")
        {
            let content_reference = map([("id", document.read("content")?.read("id")?)]);
            document.assign("content", serialized(&content_reference))?;
        }
        Ok(Value::Null)
    });
    class.method("postUpdate", |_, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            let content_reference = unserialized(&document.read("content")?);
            if !Value::from(false).identical(&content_reference)
                && content_reference.has_key("id")?
            {
                // Load real object using $contentReference['id']
                let page_content = new(
                    "Doctrine\\Tests\\ODM\\PHPCR\\Functional\\CmsPageContent",
                    &[],
                )?;
                page_content.assign("id", 1)?;
                document.assign("content", &page_content)?;
            }
        }
        Ok(Value::Null)
    });
}

fn test_persistence_listener() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestPersistenceListener");
    class.method("prePersist", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePrePersist", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPrePersist", true)?;
        }
        Ok(Value::Null)
    });
    class.method("postPersist", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePostPersist", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPostPersist", true)?;
        }
        Ok(Value::Null)
    });
    class.method("preUpdate", |this, call| {
        let document = event_object(call);
        if !document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            return Ok(Value::Null);
        }
        let dm = event_manager(call);
        for (_, item) in entries(&document.invoke("getItems", &[])?)? {
            dm.persist(&item)?;
        }
        this.assign("preUpdate", true)?;
        let args = event_args::<PreUpdateEventArgs>(call);
        if args.has_changed_field("content") {
            let content = format!(
                "{} is now {}",
                text(&args.get_old_value("content")?),
                text(&args.get_new_value("content")?)
            );
            document.assign("content", &content)?;
            args.set_new_value("content", content)?;
        }
        Ok(Value::Null)
    });
    class.method("postUpdate", |this, _| {
        this.assign("postUpdate", true)?;
        Ok(Value::Null)
    });
    class.method("preRemove", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePreRemove", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPreRemove", true)?;
        }
        Ok(Value::Null)
    });
    class.method("postRemove", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePostRemove", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPostRemove", true)?;
        }
        Ok(Value::Null)
    });
    class.method("preMove", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePreMove", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPreMove", true)?;
        }
        Ok(Value::Null)
    });
    class.method("postMove", |this, call| {
        let document = event_object(call);
        if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsPage") {
            this.assign("pagePostMove", true)?;
        } else if document.is_instance_of("Doctrine\\Tests\\Models\\CMS\\CmsItem") {
            this.assign("itemPostMove", true)?;
        }
        Ok(Value::Null)
    });
    class.method("onFlush", |this, _| {
        this.assign("onFlush", true)?;
        Ok(Value::Null)
    });
    class.method("postFlush", |this, _| {
        this.assign("postFlush", true)?;
        Ok(Value::Null)
    });
    class.method("endFlush", |this, call| {
        this.assign("endFlush", true)?;
        let dm = event_manager(call);
        // endFlush can call ->flush(). The UOW should exit early if there is nothing
        // to do, avoiding an infinite recursion.
        dm.flush()?;
        Ok(Value::Null)
    });
    class.method("preFlush", |this, _| {
        this.assign("preFlush", true)?;
        Ok(Value::Null)
    });
    class.method("preCreateTranslation", |this, _| {
        this.assign("preCreateTranslation", true)?;
        Ok(Value::Null)
    });
    class.method("postLoadTranslation", |this, _| {
        this.assign("postLoadTranslation", true)?;
        Ok(Value::Null)
    });
    class.method("preRemoveTranslation", |this, _| {
        this.assign("preRemoveTranslation", true)?;
        Ok(Value::Null)
    });
    class.method("postRemoveTranslation", |this, _| {
        this.assign("postRemoveTranslation", true)?;
        Ok(Value::Null)
    });
}

fn test_event_document_changer2() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\TestEventDocumentChanger2");
    class.method("getSubscribedEvents", |_, _| {
        Ok(list([
            "postLoad",
            "prePersist",
            "preUpdate",
            "postPersist",
            "postUpdate",
        ]))
    });
    class.method("switchToObject", |_, call| {
        let object = event_object(call);
        let status = std_class();
        status.assign("value", object.read("status")?)?;
        object.assign("status", &status)?;
        Ok(Value::Null)
    });
    class.method("switchToId", |_, call| {
        let object = event_object(call);
        object.assign("status", object.read("status")?.read("value")?)?;
        Ok(Value::Null)
    });
    class.method("postLoad", |this, call| {
        object::invoke(&object(this), "switchToObject", call)?;
        Ok(Value::Null)
    });
    class.method("postPersist", |this, call| {
        object::invoke(&object(this), "switchToObject", call)?;
        Ok(Value::Null)
    });
    class.method("postUpdate", |this, call| {
        object::invoke(&object(this), "switchToObject", call)?;
        Ok(Value::Null)
    });
    class.method("prePersist", |this, call| {
        object::invoke(&object(this), "switchToId", call)?;
        Ok(Value::Null)
    });
    class.method("preUpdate", |this, call| {
        object::invoke(&object(this), "switchToId", call)?;
        Ok(Value::Null)
    });
}

fn children_test_obj() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenTestObj");
    class.method("__construct", |this, _| {
        this.assign("aChildren", array_collection(list::<Value>([])))?;
        this.assign("allChildren", array_collection(list::<Value>([])))?;
        Ok(Value::Null)
    });
}

fn children_test_obj_repository() {
    let class =
        Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenTestObjRepository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        let parent = call.argument(1);
        if document.read("id")?.is_truthy() {
            return document.read("id");
        }
        let parent = if parent.is_truthy() {
            parent.read("id")?
        } else {
            Value::from("/functional")
        };
        Ok(Value::from(format!(
            "{}/{}",
            text(&parent),
            text(&document.read("name")?)
        )))
    });
}

fn test_reset_reordering_listener() {
    let class =
        Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\TestResetReorderingListener");
    class.method("preUpdate", |_, call| {
        let document = event_object(call);
        if document
            .is_instance_of("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Hierarchy\\ChildrenTestObj")
            && Value::from("Child B").identical(
                &document
                    .read("allChildren")?
                    .invoke("first", &[])?
                    .read("name")?,
            )
        {
            let children_collection = document.read("allChildren")?;
            let children = children_collection.invoke("toArray", &[])?;
            children_collection.invoke("clear", &[])?;
            let expected_order = list(["Child A", "Child B", "Child C", "Child D"]);
            for (_, name) in entries(&expected_order)? {
                assert!(
                    children.has_key(to_key(&name))?,
                    "Missing index {name:?} in {children:?}"
                );
                children_collection.invoke("set", &[name.clone(), children.at(to_key(&name))?])?;
            }
            document.assign("allChildren", &children_collection)?;
        }
        Ok(Value::Null)
    });
}

fn testclass() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\Testclass");
    class.method("callback", |this, _| {
        this.assign("callback_run", increment(&this.read("callback_run")?))?;
        Ok(Value::Null)
    });
}

fn extending_class() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\ExtendingClass");
    class.method("extendingCallback", |this, _| {
        this.assign("extending_run", increment(&this.read("extending_run")?))?;
        Ok(Value::Null)
    });
}

fn repository() {
    let class = Class("Doctrine\\Tests\\ODM\\PHPCR\\Functional\\Mapping\\Repository");
    class.method("generateId", |_, call| {
        let document = call.argument(0);
        Ok(Value::from(format!(
            "/functional/{}",
            text(&document.read("title")?).replace(' ', "-")
        )))
    });
}

fn lifecycle_callback_mapping_object() {
    let class =
        Class("Doctrine\\Tests\\ODM\\PHPCR\\Mapping\\Model\\LifecycleCallbackMappingObject");
    class.method("preRemoveFunc", |_, _| Ok(Value::Null));
    class.method("postRemoveFunc", |_, _| Ok(Value::Null));
    class.method("prePersistFunc", |_, _| Ok(Value::Null));
    class.method("postPersistFunc", |_, _| Ok(Value::Null));
    class.method("preUpdateFunc", |_, _| Ok(Value::Null));
    class.method("postUpdateFunc", |_, _| Ok(Value::Null));
    class.method("postLoadFunc", |_, _| Ok(Value::Null));
}
