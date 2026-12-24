//! An object of a class declared in persistence's class registry
//! (`php_reflection::register_class`): a document.
//!
//! It stands in for the instances of the PHP classes that the ODM maps. Its
//! properties are those that the class and its parents declare, with their
//! defaults. Typed properties without a default stay uninitialized, as
//! `Instantiator::instantiate()` creates an object without a call of its
//! constructor. Reflection reads and writes them through
//! `php_reflection::ReflectionObject`.
//!
//! The bodies of the methods are Rust closures in a registry
//! ([`register_method`]).
//!
//! A class and a parent that both declare a private property of the same
//! name share one slot here (PHP keeps both).
//!
//! # Proxies
//!
//! PHP generates a proxy class that extends the document class
//! (`Doctrine\Common\Proxy\ProxyGenerator`). Here a proxy is a
//! [`DocumentObject`] of the proxy class, which [`crate::proxy`] declares,
//! with the state that the generated class adds: the public mapped
//! properties are unset until the initializer runs, and a use of one of
//! them or a call of a method runs it.
//!
//! Upstream: none

use std::sync::{Arc, RwLock, Weak};
use std::{fmt, iter, mem};

use php2rs_compatibility_tools::value::serialize::Classes;
use php2rs_compatibility_tools::value::{
    Key, Object, PhpArray, PhpObject, PhpString, Thrown, Value,
};
use php2rs_doctrine_collections::reflection::RawProperties;
use php2rs_doctrine_event_manager::EventArgs;
use php2rs_doctrine_persistence::php_reflection::{
    self, MethodInfo, ReflectionObject, ReflectionProperty, register_reflection_object,
};
use php2rs_doctrine_persistence::proxy::Proxy;
use php2rs_phpcr_phpcr::poison::IgnorePoison;

use crate::class_table;

/// `Doctrine\Common\Proxy\Proxy`.
pub const PROXY: &str = "Doctrine\\Common\\Proxy\\Proxy";

/// How deep the search through the parent classes goes.
const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Visibility {
    Public,
    Protected,
    Private,
}

/// A declared property.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "they do not depend on each other"
)]
struct Slot {
    name: String,
    /// The class that declares it.
    class: String,
    visibility: Visibility,
    typed: bool,
    readonly: bool,
    /// `None`: uninitialized or unset.
    value: Option<Value>,
}

/// What a proxy's `__initializer__` or `__cloner__` is.
pub type ProxyClosure = Arc<dyn Fn(&Arc<DocumentObject>) -> Result<(), Thrown> + Send + Sync>;

/// What the generated proxy class has more than its document class.
#[derive(Debug, Clone, Default)]
pub struct ProxyClass {
    /// `$lazyPropertiesNames`, with the values of
    /// `$lazyPropertiesDefaults` (`None`: no default).
    pub lazy_properties: Vec<(String, Option<Value>)>,
    /// The getter of the identifier, which does not load the document.
    pub identifier_getter: Option<String>,
}

static PROXY_CLASSES: RwLock<Vec<(String, Arc<ProxyClass>)>> = RwLock::new(Vec::new());

/// Declares what the proxy class `class` adds.
pub fn register_proxy_class(class: &str, definition: ProxyClass) {
    let mut classes = PROXY_CLASSES.write().ignore_poison();
    classes.retain(|(known, _)| !known.eq_ignore_ascii_case(class));
    classes.push((class.to_owned(), Arc::new(definition)));
}

fn proxy_class(class: &str) -> Arc<ProxyClass> {
    PROXY_CLASSES
        .read()
        .ignore_poison()
        .iter()
        .find(|(known, _)| known.eq_ignore_ascii_case(class))
        .map_or_default(|(_, definition)| Arc::clone(definition))
}

/// The properties that the generated proxy class declares.
struct ProxyState {
    class: Arc<ProxyClass>,
    initialized: bool,
    initializer: Option<ProxyClosure>,
    cloner: Option<ProxyClosure>,
}

/// An instance of a registered class.
pub struct DocumentObject {
    class: String,
    /// The object itself, for `$this` in the bodies of its methods.
    this: Weak<Self>,
    slots: RwLock<Vec<Slot>>,
    proxy: Option<RwLock<ProxyState>>,
}

impl fmt::Debug for DocumentObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Only the scalars: documents refer to each other in circles.
        let mut out = f.debug_struct(&self.class);
        for slot in self.slots.read().ignore_poison().iter() {
            match &slot.value {
                Some(value) if value.is_scalar() => out.field(&slot.name, value),
                Some(value) => out.field(&slot.name, &value.gettype()),
                None => out.field(&slot.name, &"uninitialized"),
            };
        }
        out.finish_non_exhaustive()
    }
}

impl DocumentObject {
    /// `(new Instantiator())->instantiate($class)`: `None` when the class
    /// is not declared.
    pub fn instantiate(class: &str) -> Option<Arc<Self>> {
        class_table::register();
        register_reflection_object::<Self>();
        let info = php_reflection::class_info(class)?;
        let mut slots: Vec<Slot> = Vec::new();
        let mut current = Some(Arc::clone(&info));
        let mut depth = 0;
        while let Some(class_info) = current {
            for property in class_info.properties() {
                let name = property.name();
                if slots.iter().any(|slot| slot.name == name) {
                    continue;
                }
                let Ok(reflection) = ReflectionProperty::new(class_info.name(), name) else {
                    continue;
                };
                if reflection.is_static() {
                    continue;
                }
                let visibility = if reflection.is_private() {
                    Visibility::Private
                } else if reflection.is_protected() {
                    Visibility::Protected
                } else {
                    Visibility::Public
                };
                slots.push(Slot {
                    name: name.to_owned(),
                    class: class_info.name().to_owned(),
                    visibility,
                    typed: reflection.has_type(),
                    readonly: reflection.is_readonly(),
                    value: reflection
                        .has_default_value()
                        .then(|| reflection.get_default_value())
                        .or_else(|| (!reflection.has_type()).then_some(Value::Null)),
                });
            }
            depth += 1;
            current = class_info
                .parent()
                .filter(|_| depth < MAX_DEPTH)
                .and_then(php_reflection::class_info);
        }
        let proxy = php_reflection::is_a(info.name(), PROXY).then(|| {
            let class = proxy_class(info.name());
            for slot in &mut slots {
                if class
                    .lazy_properties
                    .iter()
                    .any(|(name, _)| *name == slot.name)
                {
                    slot.value = None;
                }
            }
            RwLock::new(ProxyState {
                class,
                initialized: false,
                initializer: None,
                cloner: None,
            })
        });
        Some(Arc::new_cyclic(|this| Self {
            class: info.name().to_owned(),
            this: this.clone(),
            slots: RwLock::new(slots),
            proxy,
        }))
    }

    /// As a `php2rs_compatibility_tools::value::Object`.
    pub fn object(class: &str) -> Option<Object> {
        Self::instantiate(class).map(|object| object as Object)
    }

    /// The value of an initialized property, without a call of a proxy's
    /// initializer.
    pub fn get(&self, name: &str) -> Option<Value> {
        self.slots
            .read()
            .ignore_poison()
            .iter()
            .find(|slot| slot.name == name)
            .and_then(|slot| slot.value.clone())
    }

    /// `$object->name`: loads a proxy when the property is lazy. `null` for
    /// a property that the class does not declare.
    ///
    /// # Errors
    ///
    /// What the initializer throws, or PHP's `Error` for an uninitialized
    /// typed property.
    pub fn read(&self, name: &str) -> Result<Value, Thrown> {
        self.raw_property(name).unwrap_or(Ok(Value::Null))
    }

    /// `$object->name = $value`: loads a proxy when the property is lazy.
    ///
    /// # Errors
    ///
    /// What the initializer throws, or PHP's `Error` for a `readonly`
    /// property.
    pub fn assign(&self, name: &str, value: impl Into<Value>) -> Result<(), Thrown> {
        self.set_raw_property(name, value.into()).unwrap_or(Ok(()))
    }

    /// Writes a declared property without a call of a proxy's initializer:
    /// `false` when the class declares no such property.
    pub fn set(&self, name: &str, value: impl Into<Value>) -> bool {
        self.write(name, Some(value.into()))
    }

    fn write(&self, name: &str, value: Option<Value>) -> bool {
        let mut slots = self.slots.write().ignore_poison();
        let Some(slot) = slots.iter_mut().find(|slot| slot.name == name) else {
            return false;
        };
        let old = mem::replace(&mut slot.value, value);
        drop(slots);
        // The old value can be the last handle of an object that uses this
        // one when it goes.
        drop(old);
        true
    }

    /// Whether the class declares the property.
    pub fn has_property(&self, name: &str) -> bool {
        self.slots
            .read()
            .ignore_poison()
            .iter()
            .any(|slot| slot.name == name)
    }

    fn check_readonly(&self, name: &str, action: &str) -> Result<(), Thrown> {
        let slots = self.slots.read().ignore_poison();
        match slots.iter().find(|slot| slot.name == name) {
            Some(slot) if slot.readonly && slot.value.is_some() => Err(Thrown::new(
                "Error",
                format!("Cannot {action} readonly property {}::${name}", slot.class),
                0,
            )),
            _ => Ok(()),
        }
    }

    /// Whether the object is a proxy.
    pub const fn is_proxy(&self) -> bool {
        self.proxy.is_some()
    }

    /// `__isInitialized()`: `true` for an object that is not a proxy.
    pub fn is_loaded(&self) -> bool {
        self.proxy
            .as_ref()
            .is_none_or(|proxy| proxy.read().ignore_poison().initialized)
    }

    /// `__setInitializer()`.
    pub fn set_initializer(&self, initializer: Option<ProxyClosure>) {
        if let Some(proxy) = &self.proxy {
            proxy.write().ignore_poison().initializer = initializer;
        }
    }

    /// `__getInitializer()`.
    pub fn get_initializer(&self) -> Option<ProxyClosure> {
        self.proxy
            .as_ref()?
            .read()
            .ignore_poison()
            .initializer
            .clone()
    }

    /// `__setCloner()`.
    pub fn set_cloner(&self, cloner: Option<ProxyClosure>) {
        if let Some(proxy) = &self.proxy {
            proxy.write().ignore_poison().cloner = cloner;
        }
    }

    /// `__getCloner()`.
    pub fn get_cloner(&self) -> Option<ProxyClosure> {
        self.proxy.as_ref()?.read().ignore_poison().cloner.clone()
    }

    /// `__getLazyProperties()`: the defaults of the lazy properties.
    pub fn get_lazy_properties(&self) -> Vec<(String, Value)> {
        self.proxy.as_ref().map_or_else(Vec::new, |proxy| {
            let class = Arc::clone(&proxy.read().ignore_poison().class);
            class
                .lazy_properties
                .iter()
                .filter_map(|(name, value)| Some((name.clone(), value.clone()?)))
                .collect()
        })
    }

    /// `$this->__initializer__ && $this->__initializer__->__invoke($this, …)`.
    fn initialize(&self) -> Result<(), Thrown> {
        match (self.get_initializer(), self.this.upgrade()) {
            (Some(initializer), Some(this)) => initializer(&this),
            _ => Ok(()),
        }
    }

    /// Runs the initializer when `name` is a lazy property that is unset.
    fn initialize_for(&self, name: &str) -> Result<(), Thrown> {
        let Some(proxy) = &self.proxy else {
            return Ok(());
        };
        let is_lazy = proxy
            .read()
            .ignore_poison()
            .class
            .lazy_properties
            .iter()
            .any(|(known, _)| known == name);
        if is_lazy && self.get(name).is_none() {
            self.initialize()?;
        }
        Ok(())
    }

    /// Runs the initializer before the call of a method, but not for the
    /// getter of the identifier.
    fn initialize_for_call(&self, method: &str) -> Result<(), Thrown> {
        const SKIPPED: [&str; 7] = [
            "__construct",
            "__sleep",
            "__clone",
            "__wakeup",
            "__get",
            "__set",
            "__isset",
        ];
        let Some(proxy) = &self.proxy else {
            return Ok(());
        };
        if SKIPPED.iter().any(|name| name.eq_ignore_ascii_case(method)) {
            return Ok(());
        }
        let is_identifier_getter = {
            let state = proxy.read().ignore_poison();
            !state.initialized
                && state
                    .class
                    .identifier_getter
                    .as_ref()
                    .is_some_and(|getter| getter.eq_ignore_ascii_case(method))
        };
        if is_identifier_getter {
            return Ok(());
        }
        self.initialize()
    }

    /// `(array) $this`: the initialized properties under their mangled
    /// names (`"\0Class\0name"` for a private one, `"\0*\0name"` for a
    /// protected one), a parent's first.
    fn mangled_properties(&self) -> PhpArray {
        let mut classes = vec![self.class.clone()];
        classes.extend(php_reflection::class_parents(&self.class).unwrap_or_default());
        let slots = self.slots.read().ignore_poison();
        let mut array = PhpArray::new();
        for class in classes.iter().rev() {
            for slot in slots.iter().filter(|slot| slot.class == *class) {
                let Some(value) = &slot.value else {
                    continue;
                };
                let name = &slot.name;
                let key = match slot.visibility {
                    Visibility::Private => format!("\0{class}\0{name}"),
                    Visibility::Protected => format!("\0*\0{name}"),
                    Visibility::Public => name.clone(),
                };
                array.insert(key, value.clone());
            }
        }
        array
    }

    /// `$this->$method(...)` with a registered body.
    fn call(&self, method: &str, call: Call<'_>) -> Option<Result<Value, Thrown>> {
        if self.is_proxy() && method.eq_ignore_ascii_case("__isInitialized") {
            return Some(Ok(Value::Bool(self.is_loaded())));
        }
        let body = find_method(&self.class, method)?;
        let this: Object = self.this.upgrade()?;
        Some(
            self.initialize_for_call(method)
                .and_then(|()| body(&this, call)),
        )
    }
}

impl PhpObject for DocumentObject {
    fn class(&self) -> &str {
        &self.class
    }

    /// All initialized properties, also the private ones, which PHP's
    /// Reflection reads.
    fn properties(&self) -> PhpArray {
        let mut array = PhpArray::new();
        for slot in self.slots.read().ignore_poison().iter() {
            if let Some(value) = &slot.value {
                array.insert(slot.name.as_str(), value.clone());
            }
        }
        array
    }

    /// Loads a proxy, as PHP does before a property is read or written.
    fn initialize_lazy(&self) -> Result<(), Thrown> {
        self.initialize()
    }

    /// `$document->$name` from outside the class: only a public property,
    /// and a proxy loads first.
    fn try_property(&self, name: &[u8]) -> Result<Option<Value>, Thrown> {
        let is_public = |slot: &Slot| {
            slot.name.as_bytes() == name && matches!(slot.visibility, Visibility::Public)
        };
        let Some(slot) = self
            .slots
            .read()
            .ignore_poison()
            .iter()
            .find(|s| is_public(s))
            .cloned()
        else {
            return Ok(None);
        };
        self.initialize_for(&slot.name)?;
        Ok(self.get(&slot.name))
    }

    /// `serialize($document)`. A class with a `__sleep()` body chooses the
    /// properties. A proxy writes `__isInitialized__` first and is not
    /// loaded.
    fn magic_serialize(&self) -> Option<PhpArray> {
        let all = self.mangled_properties();
        let chosen = self
            .call("__sleep", Call::default())
            .and_then(Result::ok)
            .and_then(|names| names.as_array().cloned());
        let mut result = PhpArray::new();
        if let Some(proxy) = &self.proxy {
            result.insert(
                "__isInitialized__",
                Value::Bool(proxy.read().ignore_poison().initialized),
            );
        }
        for (key, value) in all.iter() {
            let text = key_text(key);
            let name = text.rsplit('\0').next().unwrap_or_default();
            let is_chosen = chosen.as_ref().is_none_or(|names| {
                names
                    .values()
                    .any(|chosen| chosen.as_string().is_some_and(|c| c == name))
            });
            if is_chosen {
                result.insert(key.clone(), value.clone());
            }
        }
        Some(result)
    }

    fn instance_of(&self, class: &str) -> bool {
        php_reflection::is_a(&self.class, class)
            || (class.eq_ignore_ascii_case("Stringable") && self.is_stringable())
    }

    /// `(string) $document`: the body of its `__toString()`. A failing
    /// `__toString()` gives `None`.
    fn to_php_string(&self) -> Option<PhpString> {
        match self.call("__toString", Call::default())? {
            Ok(Value::String(string)) => Some(string),
            _ => None,
        }
    }

    fn is_stringable(&self) -> bool {
        find_method(&self.class, "__toString").is_some()
    }

    /// `$document->$name(...$arguments)`: the registered body of the
    /// method, `None` when the class has none.
    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        self.call(name, Call::with(arguments))
    }

    fn methods(&self) -> Vec<String> {
        public_methods(&self.class)
    }

    fn json_serialize(&self) -> Option<Result<Value, Thrown>> {
        if !php_reflection::is_a(&self.class, "JsonSerializable") {
            return None;
        }
        Some(
            self.call_method("jsonSerialize", &[])
                .unwrap_or_else(|| Err(undefined_method(&self.class, "jsonSerialize"))),
        )
    }
}

impl RawProperties for DocumentObject {
    fn raw_property(&self, name: &str) -> Option<Result<Value, Thrown>> {
        if self.is_proxy() && name == "__isInitialized__" {
            return Some(Ok(Value::Bool(self.is_loaded())));
        }
        if let Err(error) = self.initialize_for(name) {
            return Some(Err(error));
        }
        let slots = self.slots.read().ignore_poison();
        let slot = slots.iter().find(|slot| slot.name == name)?.clone();
        drop(slots);
        match slot.value {
            Some(value) => Some(Ok(value)),
            None if slot.typed => Some(Err(Thrown::new(
                "Error",
                format!(
                    "Typed property {}::${name} must not be accessed before initialization",
                    slot.class
                ),
                0,
            ))),
            None => None,
        }
    }
}

impl ReflectionObject for DocumentObject {
    fn set_raw_property(&self, name: &str, value: Value) -> Option<Result<(), Thrown>> {
        if let Err(error) = self
            .check_readonly(name, "modify")
            .and_then(|()| self.initialize_for(name))
        {
            return Some(Err(error));
        }
        self.write(name, Some(value)).then_some(Ok(()))
    }

    fn unset_raw_property(&self, name: &str) -> Option<Result<(), Thrown>> {
        if let Err(error) = self.check_readonly(name, "unset") {
            return Some(Err(error));
        }
        self.write(name, None).then_some(Ok(()))
    }

    fn as_proxy(&self) -> Option<&dyn Proxy> {
        self.proxy.as_ref().map(|_| self as &dyn Proxy)
    }
}

impl Proxy for DocumentObject {
    /// `__load()`.
    fn load(&self) -> Result<(), Thrown> {
        self.initialize()
    }

    fn is_initialized(&self) -> bool {
        self.proxy
            .as_ref()
            .is_some_and(|state| state.read().ignore_poison().initialized)
    }

    fn set_initialized(&self, initialized: bool) -> Option<()> {
        self.proxy.as_ref()?.write().ignore_poison().initialized = initialized;
        Some(())
    }
}

/// The document behind an object, when it is one.
pub fn document(object: &Object) -> Option<&DocumentObject> {
    object.downcast_ref::<DocumentObject>()
}

/// `$object instanceof Proxy`: the object as a proxy.
pub fn as_proxy(object: &Object) -> Option<&DocumentObject> {
    document(object).filter(|document| document.is_proxy())
}

/// Lets `unserialize()` make objects of the registered class `class`.
///
/// Their properties start with their defaults and take the unserialized
/// values, under mangled names too; a name that the class does not declare
/// is dropped. The body of `__wakeup()` runs. An object that contains
/// itself cannot be read back.
pub fn allow_unserialize(classes: &mut Classes, class: &str) {
    let name = class.to_owned();
    classes.allow_with_try(
        class,
        Arc::new(move |properties: PhpArray| {
            let object = DocumentObject::instantiate(&name)
                .ok_or_else(|| php_reflection::class_does_not_exist(&name))?;
            for (key, value) in properties.iter() {
                let key = key_text(key);
                let property = key.rsplit('\0').next().unwrap_or_default();
                if property == "__isInitialized__" {
                    Proxy::set_initialized(&*object, value.is_truthy());
                } else {
                    object.set(property, value.clone());
                }
            }
            wake_up(&object)?;
            Ok(object as Object)
        }),
    );
}

/// The `__wakeup()` of a proxy class, and the body of the class's own.
fn wake_up(object: &Arc<DocumentObject>) -> Result<(), Thrown> {
    if object.is_proxy() && !Proxy::is_initialized(&**object) {
        object.set_initializer(Some(Arc::new(|proxy: &Arc<DocumentObject>| {
            proxy.set_initializer(None);
            proxy.set_cloner(None);
            for (name, default) in proxy.get_lazy_properties() {
                if proxy.get(&name).is_none() {
                    proxy.set(&name, default);
                }
            }
            Ok(())
        })));
    }
    object
        .call("__wakeup", Call::default())
        .map_or(Ok(()), |result| result.map(drop))
}

/// The arguments of a call to a document's method.
///
/// They are the PHP arguments, and the event arguments when the ODM calls
/// a lifecycle callback (`$document->$callback($eventArgs)`; event
/// arguments are not PHP values here).
#[derive(Clone, Copy, Default)]
pub struct Call<'a> {
    /// The arguments, in order.
    pub arguments: &'a [Value],
    /// The event arguments of a lifecycle callback.
    pub event: Option<&'a dyn EventArgs>,
}

impl fmt::Debug for Call<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Call")
            .field("arguments", &self.arguments)
            .field("event", &self.event.is_some())
            .finish()
    }
}

impl<'a> Call<'a> {
    /// A call with these arguments.
    pub const fn with(arguments: &'a [Value]) -> Self {
        Self {
            arguments,
            event: None,
        }
    }

    /// The argument at `index`, or `null` when the call passed fewer (an
    /// optional parameter's default).
    pub fn argument(&self, index: usize) -> Value {
        self.arguments.get(index).cloned().unwrap_or(Value::Null)
    }
}

/// The body of a document's method: it gets `$this` and the call's
/// arguments and returns the method's return value (`null` for `void`).
pub type MethodBody = Arc<dyn Fn(&Object, Call<'_>) -> Result<Value, Thrown> + Send + Sync>;

/// A [`MethodBody`] from a closure.
pub fn method(
    body: impl Fn(&Object, Call<'_>) -> Result<Value, Thrown> + Send + Sync + 'static,
) -> MethodBody {
    Arc::new(body)
}

/// A [`MethodBody`] for a `void` method.
pub fn void_method(
    body: impl Fn(&Object, Call<'_>) -> Result<(), Thrown> + Send + Sync + 'static,
) -> MethodBody {
    Arc::new(move |this, call| body(this, call).map(|()| Value::Null))
}

static METHODS: RwLock<Vec<(String, String, MethodBody)>> = RwLock::new(Vec::new());

/// Declares the body of `$class::$method()`.
pub fn register_method(class: &str, method: &str, body: MethodBody) {
    let mut methods = METHODS.write().ignore_poison();
    methods.retain(|(c, m, _)| !(c == class && m.eq_ignore_ascii_case(method)));
    methods.push((class.to_owned(), method.to_owned(), body));
}

/// The class and its parents, nearest first.
fn lineage(class: &str) -> impl Iterator<Item = String> {
    iter::once(class.to_owned()).chain(php_reflection::class_parents(class).unwrap_or_default())
}

/// The body of `$class::$method()`, looked up through the parent classes
/// (class and method names are case-insensitive).
pub fn find_method(class: &str, method: &str) -> Option<MethodBody> {
    let methods = METHODS.read().ignore_poison();
    lineage(class).find_map(|name| {
        methods
            .iter()
            .find(|(c, m, _)| c.eq_ignore_ascii_case(&name) && m.eq_ignore_ascii_case(method))
            .map(|(_, _, body)| Arc::clone(body))
    })
}

/// The public methods of `$class` and its parents that have a registered
/// body. A method that the class table declares as protected or private is
/// left out; one that it does not declare counts as public.
fn public_methods(class: &str) -> Vec<String> {
    let methods = METHODS.read().ignore_poison();
    let mut names: Vec<String> = Vec::new();
    // Includes the hidden names, so that a parent's method cannot show
    // through an override.
    let mut seen: Vec<String> = Vec::new();
    for name in lineage(class) {
        let info = php_reflection::class_info(&name);
        for (_, method, _) in methods
            .iter()
            .filter(|(c, ..)| c.eq_ignore_ascii_case(&name))
        {
            if seen.iter().any(|s| s.eq_ignore_ascii_case(method)) {
                continue;
            }
            seen.push(method.clone());
            let is_public = info.as_ref().is_none_or(|info| {
                info.methods()
                    .iter()
                    .find(|m| m.name().eq_ignore_ascii_case(method))
                    .is_none_or(MethodInfo::is_public)
            });
            if is_public {
                names.push(method.clone());
            }
        }
    }
    names
}

fn undefined_method(class: &str, method: &str) -> Thrown {
    Thrown::new(
        "Error",
        format!("Call to undefined method {class}::{method}()"),
        0,
    )
}

/// `$object->$method(...$arguments)`.
///
/// # Errors
///
/// What the method throws, or PHP's `Error` for an undefined method.
pub fn invoke(object: &Object, method: &str, call: Call<'_>) -> Result<Value, Thrown> {
    if let Some(document) = document(object) {
        if let Some(result) = document.call(method, call) {
            return result;
        }
    } else if let Some(result) = object.call_method(method, call.arguments) {
        return result;
    }
    Err(undefined_method(object.class(), method))
}

/// `$object->$method($eventArgs)`: a lifecycle callback.
///
/// # Errors
///
/// What the callback throws, or PHP's `Error` for an undefined method.
pub fn call_method(object: &Object, method: &str, args: &dyn EventArgs) -> Result<(), Thrown> {
    let call = Call {
        arguments: &[],
        event: Some(args),
    };
    invoke(object, method, call).map(drop)
}

/// `new $class(...$arguments)`: an instance of a registered class, with
/// its constructor's body run when the class (or a parent) declares one.
///
/// # Errors
///
/// PHP's `Error` for a class that is not declared, or what the
/// constructor throws.
pub fn construct(class: &str, arguments: &[Value]) -> Result<Arc<DocumentObject>, Thrown> {
    let object = DocumentObject::instantiate(class)
        .ok_or_else(|| Thrown::new("Error", format!("Class \"{class}\" not found"), 0))?;
    if let Some(body) = find_method(class, "__construct") {
        body(&(Arc::clone(&object) as Object), Call::with(arguments))?;
    }
    Ok(object)
}

/// `clone $document`.
///
/// The clone has a copy of every property (objects stay shared handles).
/// The cloner of a proxy loads the clone; then the body of `__clone()` runs
/// when one is registered.
///
/// # Errors
///
/// What the cloner or `__clone()` throws.
pub fn clone_document(document: &DocumentObject) -> Result<Arc<DocumentObject>, Thrown> {
    let slots = document.slots.read().ignore_poison().clone();
    let proxy = document.proxy.as_ref().map(|state| {
        let state = state.read().ignore_poison();
        RwLock::new(ProxyState {
            class: Arc::clone(&state.class),
            initialized: state.initialized,
            initializer: state.initializer.clone(),
            cloner: state.cloner.clone(),
        })
    });
    let clone = Arc::new_cyclic(|this| DocumentObject {
        class: document.class.clone(),
        this: this.clone(),
        slots: RwLock::new(slots),
        proxy,
    });
    if let Some(cloner) = clone.get_cloner() {
        cloner(&clone)?;
    }
    if let Some(body) = find_method(&clone.class, "__clone") {
        body(&(Arc::clone(&clone) as Object), Call::default())?;
    }
    Ok(clone)
}

/// The key of a PHP array as text.
pub(crate) fn key_text(key: &Key) -> String {
    match key {
        Key::Int(int) => int.to_string(),
        Key::Str(text) => text.to_string_lossy().into_owned(),
    }
}
