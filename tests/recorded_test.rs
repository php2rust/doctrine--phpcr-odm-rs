//! The scenarios of `oracle/recorders/scenarios.json`: the port gives the
//! answers and the events that `oracle/recorders/odm.php` recorded from PHP
//! in `tests/data/odm.json`.
//!
//! Upstream: none

use std::any::Any;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{mem, thread};

use php2rs_compatibility_tools::value::Key;
use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_doctrine_event_manager::{EventArgs, EventListener, ListenerError};
use php2rs_doctrine_persistence::event::LifecycleEventArgs;
use php2rs_doctrine_phpcr_odm::Configuration;
use php2rs_doctrine_phpcr_odm::collection_object::CollectionRef;
use php2rs_doctrine_phpcr_odm::event::{MoveEventArgs, PreUpdateEventArgs};
use php2rs_doctrine_phpcr_odm::query::builder::{
    AbstractNode, ConstraintChild, ConstraintDescendant, ConstraintFieldIsset, ConstraintSame,
    Field, NodeKind, OperandDynamicField, OperandDynamicLocalName, OperandDynamicName,
    OperandStaticLiteral,
};
use php2rs_phpcr_phpcr::poison::IgnorePoison;
use php2rs_phpcr_phpcr::query::qom::query_object_model_constants_interface as qom;
use php2rs_phpcr_phpcr::{Filter, OneOrMany};
use serde_json::Value as Json;

use crate::support::models;
use crate::support::prelude::*;

const MODELS: &str = "Doctrine\\Tests\\Models\\";
const RECORDED: &str = include_str!("data/odm.json");
const EVENTS: [&str; 19] = [
    event::PRE_PERSIST,
    event::PRE_REMOVE,
    event::PRE_UPDATE,
    event::PRE_MOVE,
    event::POST_REMOVE,
    event::POST_PERSIST,
    event::POST_UPDATE,
    event::POST_MOVE,
    event::POST_LOAD,
    event::PRE_FLUSH,
    event::POST_FLUSH,
    event::END_FLUSH,
    event::ON_FLUSH,
    event::ON_CLEAR,
    event::POST_LOAD_TRANSLATION,
    event::PRE_CREATE_TRANSLATION,
    event::PRE_UPDATE_TRANSLATION,
    event::PRE_REMOVE_TRANSLATION,
    event::POST_REMOVE_TRANSLATION,
];

/// Writes down the events.
struct Events {
    unit_of_work: Arc<UnitOfWork>,
    log: Mutex<Vec<String>>,
}

impl EventListener for Events {
    fn call(&self, name: &str, args: &dyn EventArgs) -> Result<(), ListenerError> {
        let args: &dyn Any = args;
        let show = |object| show_object(&self.unit_of_work, object);
        let text = if let Some(args) = args.downcast_ref::<PreUpdateEventArgs>() {
            let changes = args.get_document_change_set();
            let changes = match changes.get(&Key::from("fields")) {
                Some(Value::Array(fields)) => fields.clone(),
                _ => changes,
            };
            let fields: Vec<String> = changes
                .keys()
                .map(|key| self::text(&Value::from(key.clone())))
                .collect();
            format!(" {} {}", show(args.get_object())?, fields.join(","))
        } else if let Some(args) = args.downcast_ref::<MoveEventArgs>() {
            let (source, target) = (args.get_source_path(), args.get_target_path());
            format!(" {} {source} => {target}", show(args.get_object())?)
        } else if let Some(args) = args.downcast_ref::<LifecycleEventArgs>() {
            format!(" {}", show(args.get_object())?)
        } else {
            String::new()
        };
        self.log
            .lock()
            .ignore_poison()
            .push(format!("{name}{text}"));
        Ok(())
    }
}

fn show_object(unit_of_work: &UnitOfWork, object: &Object) -> TestResult<String> {
    let id = if unit_of_work.contains(object) {
        unit_of_work.get_document_id(object)?
    } else {
        String::new()
    };
    Ok(format!("{}({id})", object.class().replace(MODELS, "")))
}

/// Times of now, random identifiers and object identifiers have no fixed
/// text.
fn mask(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        let (mask, length) = if let Some(length) = date_length(rest) {
            ("NOW", length)
        } else if is_uuid(rest) && !rest.starts_with("00000000") {
            ("UUID", 36)
        } else if next == '@'
            && rest.len() > 32
            && rest.as_bytes()[1..33].iter().all(u8::is_ascii_hexdigit)
        {
            ("@HASH", 33)
        } else {
            out.push(next);
            rest = &rest[next.len_utf8()..];
            continue;
        };
        out.push_str(mask);
        rest = &rest[length..];
    }
    out
}

fn is_uuid(text: &str) -> bool {
    text.get(..36).is_some_and(UUIDHelper::is_uuid)
}

/// The length of a date and time from 2024 at the start of the text.
fn date_length(text: &str) -> Option<usize> {
    let year: u32 = text.get(..4)?.parse().ok()?;
    let is_date = year >= 2024 && text.get(4..5) == Some("-") && text.get(10..11) == Some("T");
    let end = 11 + text.get(11..)?.find(['+', 'Z'])?;
    is_date.then(|| end + if text[end..].starts_with('Z') { 1 } else { 6 })
}

struct Runner {
    dm: Dm,
    variables: HashMap<String, Value>,
    events: Arc<Events>,
}

impl Runner {
    fn new() -> TestResult<Self> {
        let config = Configuration::new();
        let number = AtomicU32::new(0);
        config.set_uuid_generator(Arc::new(move || {
            let number = number.fetch_add(1, Ordering::Relaxed) + 1;
            format!("00000000-0000-4000-8000-{number:012}")
        }));
        let dm = document_manager_with(config, models::driver("Doctrine/Tests/Models"))?;
        reset_functional_node(&dm)?;
        let events = Arc::new(Events {
            unit_of_work: dm.get_unit_of_work(),
            log: Mutex::default(),
        });
        dm.get_event_manager()
            .add_event_listener(&EVENTS, Arc::clone(&events) as _);
        Ok(Self {
            dm,
            variables: HashMap::new(),
            events,
        })
    }

    fn value(&self, json: &Json) -> TestResult<Value> {
        Ok(match json {
            Json::String(text) if text.starts_with('$') => self.variables[&text[1..]].clone(),
            Json::Array(values) => list(
                values
                    .iter()
                    .map(|value| self.value(value))
                    .collect::<TestResult<Vec<_>>>()?,
            ),
            Json::Object(entries) => {
                if let Some(date) = entries.get("@date") {
                    return date_time(date.as_str().unwrap());
                }
                if let Some(values) = entries.get("@collection") {
                    return Ok(array_collection(self.value(values)?));
                }
                let entry = |(key, value): (&String, &Json)| {
                    TestResult::Ok((Key::from(key.as_str()), self.value(value)?))
                };
                Value::Array(entries.iter().map(entry).collect::<TestResult<_>>()?)
            }
            other => models::value(other),
        })
    }

    fn show(&self, value: &Value) -> TestResult<String> {
        if CollectionRef::of(value).is_some() {
            return Ok(format!("Collection{}", self.show_items(value)?));
        }
        Ok(match value {
            Value::Null => "null".to_owned(),
            Value::Bool(value) => value.to_string(),
            Value::Int(value) => value.to_string(),
            Value::String(text) => serde_json::to_string(&text.to_string_lossy()).unwrap(),
            Value::Array(_) => self.show_items(value)?,
            Value::Object(object) => match object.downcast_ref::<DateTime>() {
                Some(date) => date.get().format("Y-m-d\\TH:i:s.vP"),
                None => show_object(&self.dm.get_unit_of_work(), object)?,
            },
            other => panic!("{other:?}"),
        })
    }

    fn show_items(&self, items: &Value) -> TestResult<String> {
        let items = entries(items)?
            .iter()
            .map(|(key, item)| Ok(format!("{}: {}", text(key), self.show(item)?)))
            .collect::<TestResult<Vec<_>>>()?;
        Ok(format!("[{}]", items.join(", ")))
    }

    /// Makes the nodes of the calls, as the methods of the builder do.
    fn query(&self, calls: &[Json]) -> TestResult<String> {
        let builder = self.dm.create_query_builder()?;
        let mut node: AbstractNode = (*builder).clone();
        for call in calls {
            let argument = |index: usize| {
                let text = call[index].as_str().unwrap();
                text.strip_prefix('%')
                    .map_or_else(|| text.to_owned(), |name| format!("{MODELS}{name}"))
            };
            let comparison = |operator: &str| NodeKind::ConstraintComparison(operator.to_owned());
            let is_select = matches!(node.kind(), NodeKind::Select);
            let kind = match call[0].as_str().unwrap() {
                "fromDocument" => {
                    builder.from_document(&argument(1), &argument(2))?;
                    continue;
                }
                "end" => {
                    node = node.end()?.expect("a parent");
                    continue;
                }
                "where" => NodeKind::Where,
                "andWhere" => NodeKind::WhereAnd,
                "orWhere" => NodeKind::WhereOr,
                "select" => NodeKind::Select,
                "orderBy" => NodeKind::OrderBy,
                "asc" => NodeKind::Ordering(qom::JCR_ORDER_ASCENDING.to_owned()),
                "desc" => NodeKind::Ordering(qom::JCR_ORDER_DESCENDING.to_owned()),
                "orX" => NodeKind::ConstraintOrx,
                "not" => NodeKind::ConstraintNot,
                "eq" => comparison(qom::JCR_OPERATOR_EQUAL_TO),
                "neq" => comparison(qom::JCR_OPERATOR_NOT_EQUAL_TO),
                "gt" => comparison(qom::JCR_OPERATOR_GREATER_THAN),
                "like" => comparison(qom::JCR_OPERATOR_LIKE),
                "field" if is_select => NodeKind::Field(Field::new(&argument(1))?),
                "field" => NodeKind::OperandDynamicField(OperandDynamicField::new(&argument(1))?),
                "literal" => NodeKind::OperandStaticLiteral(OperandStaticLiteral::new(argument(1))),
                "localName" => {
                    NodeKind::OperandDynamicLocalName(OperandDynamicLocalName::new(&argument(1)))
                }
                "name" => NodeKind::OperandDynamicName(OperandDynamicName::new(&argument(1))),
                "fieldIsset" => {
                    NodeKind::ConstraintFieldIsset(ConstraintFieldIsset::new(&argument(1))?)
                }
                // The factory methods have the alias last, the constructors
                // first.
                "child" => {
                    NodeKind::ConstraintChild(ConstraintChild::new(&argument(2), &argument(1)))
                }
                "descendant" => NodeKind::ConstraintDescendant(ConstraintDescendant::new(
                    &argument(2),
                    &argument(1),
                )),
                "same" => NodeKind::ConstraintSame(ConstraintSame::new(&argument(2), &argument(1))),
                other => panic!("{other}"),
            };
            node = node.add_child(&AbstractNode::new(Some(&node), kind))?;
        }
        let query = builder.get_query()?;
        let paths = texts(&keys(&documents(&query)?)?)?;
        Ok(format!("{}\n{}", query.get_statement()?, paths.join(", ")))
    }

    #[cfg(feature = "console")]
    fn command(&self, name: &str, input: &Json) -> TestResult<String> {
        use php2rs_doctrine_phpcr_odm::tools::console::application;
        use php2rs_doctrine_phpcr_odm::tools::console::helper::DocumentManagerHelper;
        use symfony_console::tester::application_tester::{ApplicationTester, RunOptions};

        let helper = DocumentManagerHelper::new(None, Arc::clone(&self.dm.0));
        let mut application = application(Arc::new(helper.helper_set()), []).unwrap();
        application.set_auto_exit(false);
        application.set_catch_exceptions(false);
        let mut arguments = PhpArray::from_iter([("command", Value::from(name))]);
        for (key, value) in input.as_object().into_iter().flatten() {
            let class = value.as_str().and_then(|text| text.strip_prefix('%'));
            let value = class.map_or_else(
                || models::value(value),
                |name| Value::from(format!("{MODELS}{name}")),
            );
            arguments.insert(key.as_str(), value);
        }
        let mut tester = ApplicationTester::new(application);
        let options = RunOptions {
            interactive: Some(false),
            ..RunOptions::default()
        };
        let code = tester
            .run(arguments, options)
            .map_err(symfony_console::ConsoleError::into_thrown)?;
        let display = tester.get_display(true).unwrap().replace("\r\n", "\n");
        let mut lines: Vec<&str> = display.split('\n').collect();
        if name == "doctrine:phpcr:mapping:info" {
            lines.sort_unstable();
        }
        Ok(format!("{code} {}", lines.join("\n")))
    }

    fn set(&mut self, name: &Json, value: Value) -> TestResult<String> {
        let text = self.show(&value)?;
        self.variables
            .insert(name.as_str().unwrap().to_owned(), value);
        Ok(text)
    }

    #[expect(clippy::too_many_lines, reason = "one arm for each operation")]
    fn run(&mut self, step: &[Json]) -> TestResult<String> {
        let operation = step[0].as_str().unwrap();
        let class = |json: &Json| json.as_str().map(|name| format!("{MODELS}{name}"));
        let string = |index: usize| step[index].as_str().unwrap();
        let dm = self.dm.clone();
        match operation {
            "new" => {
                let document = new(&class(&step[2]).unwrap(), &[])?;
                for (name, value) in step.get(3).and_then(Json::as_object).into_iter().flatten() {
                    document.assign(name, self.value(value)?)?;
                }
                self.variables.insert(string(1).to_owned(), document);
                return Ok("ok".to_owned());
            }
            "find" => {
                let found = dm.find(class(&step[2]).as_deref(), string(3))?;
                return self.set(&step[1], found);
            }
            "findTranslation" => {
                let fallback = step.get(5).and_then(Json::as_bool).unwrap_or(true);
                let class = class(&step[2]);
                let found =
                    dm.find_translation(class.as_deref(), string(3), string(4), fallback)?;
                return self.set(&step[1], found);
            }
            "reference" => {
                let found = dm.get_reference(&class(&step[2]).unwrap(), string(3))?;
                return self.set(&step[1], found);
            }
            "query" => return self.query(step[1].as_array().unwrap()),
            #[cfg(feature = "console")]
            "command" => return self.command(string(1), &step[2]),
            "dump" => return dump(&session()?.get_node("/functional", -1)?),
            _ => {}
        }

        let a = step[1..]
            .iter()
            .map(|argument| self.value(argument))
            .collect::<TestResult<Vec<_>>>()?;
        let optional = |index: usize| a.get(index).filter(|value| !value.is_null()).map(text);
        let answer = match operation {
            "get" => return self.show(&a[0].read(&text(&a[1]))?),
            "let" => {
                let value = a[1].read(&text(&a[2]))?;
                return self.set(&step[1], value);
            }
            "call" => return self.show(&a[0].invoke(&text(&a[1]), &a[2..])?),
            "contains" => return Ok(dm.contains(&a[0])?.to_string()),
            "isDocumentTranslatable" => {
                return Ok(dm.is_document_translatable(&object(&a[0]))?.to_string());
            }
            "locales" => {
                let fallbacks = a.get(1).is_some_and(Value::is_truthy);
                return self.show(&dm.get_locales_for(&a[0], fallbacks)?);
            }
            "state" => {
                let state = dm.get_unit_of_work().get_document_state(&object(&a[0]))?;
                return Ok((state as i64).to_string());
            }
            "children" => {
                let filter = match a.get(1) {
                    Some(names @ Value::Array(_)) => Some(Filter::Names(texts(names)?)),
                    _ => optional(1).map(Filter::Pattern),
                };
                let depth = a.get(2).map_or(-1, |depth| {
                    if let Value::Int(depth) = depth {
                        *depth
                    } else {
                        -1
                    }
                });
                return self.show(&Value::Object(dm.0.get_children(
                    &object(&a[0]),
                    filter,
                    depth,
                    None,
                )? as _));
            }
            "referrers" => {
                let (kind, name) = (optional(1), optional(2));
                return self.show(&dm.get_referrers(&a[0], kind.as_deref(), name.as_deref())?);
            }
            "repository" => {
                return self.repository(&class(&step[1]).unwrap(), &text(&a[1]), &a[2..]);
            }
            "escape" => return self.show(&Value::from(dm.escape_full_text(&text(&a[0])))),
            "quote" => {
                let Value::Int(r#type) = a[1] else { panic!() };
                return self.show(&Value::from(dm.quote(&a[0], r#type)?));
            }
            "set" => a[0].assign(&text(&a[1]), a[2].clone()),
            "persist" => dm.persist(&a[0]),
            "remove" => dm.remove(&a[0]),
            "refresh" => dm.refresh(&a[0]),
            "detach" => dm.detach(&a[0]),
            "initializeObject" => dm.initialize_object(&object(&a[0])),
            "move" => dm.move_to(&a[0], &text(&a[1])),
            "reorder" => dm.reorder(&a[0], &text(&a[1]), &text(&a[2]), a[3].is_truthy()),
            "bindTranslation" => dm.bind_translation(&a[0], &text(&a[1])),
            "removeTranslation" => dm.remove_translation(&a[0], &text(&a[1])),
            "chooser" => {
                dm.set_locale_chooser_strategy(locale_chooser(&a[0], &text(&a[1])));
                Ok(())
            }
            "flush" => dm.flush(),
            "clear" => dm.clear(),
            "close" => dm.close(),
            other => panic!("{other}"),
        };
        answer.map(|()| "ok".to_owned())
    }

    fn repository(&self, class: &str, method: &str, a: &[Value]) -> TestResult<String> {
        let repository = self.dm.get_repository(class)?;
        let int = |index: usize| match a.get(index) {
            Some(Value::Int(value)) => Some(*value),
            _ => None,
        };
        let found = match method {
            // `find_all()` of persistence gives a list, without the paths.
            "findAll" => repository.find_by(&map::<&str, 0>([]), None, None, None)?,
            "findBy" => repository.find_by(&a[0], a.get(1), int(2), int(3))?,
            "findOneBy" => repository.find_one_by(&a[0])?,
            "findMany" => repository.find_many(&texts(&a[0])?)?,
            "getClassName" => Value::from(repository.0.get_class_name()),
            other => panic!("{other}"),
        };
        self.show(&found)
    }
}

/// The nodes below a path, as another session reads them.
fn dump(node: &Arc<dyn NodeInterface>) -> TestResult<String> {
    let mut lines = vec![node.get_path()?];
    let mut properties = node.get_properties(None)?.collect::<TestResult<Vec<_>>>()?;
    properties.sort_by(|(a, _), (b, _)| a.cmp(b));
    for (name, property) in properties {
        let (mark, value) = match property.get_string()? {
            OneOrMany::One(value) => ("", value.to_string_lossy().into_owned()),
            OneOrMany::Many(values) => {
                let values: Vec<_> = values.iter().map(|value| value.to_string_lossy()).collect();
                ("[]", values.join(" | "))
            }
        };
        let r#type = PropertyType::name_from_value(property.get_type()?)?;
        lines.push(format!("  {name}{mark} {type} {value}"));
    }
    for child in node.get_nodes(None, None)? {
        lines.push(dump(&child?.1)?);
    }
    Ok(lines.join("\n"))
}

#[test]
fn the_port_answers_as_php() {
    let scenarios: Json = serde_json::from_str(RECORDED).unwrap();
    let mut different = Vec::new();
    for (name, records) in scenarios.as_object().unwrap() {
        // Each thread has a database of its own.
        let records = records.as_array().unwrap().clone();
        let scenario = thread::spawn(move || {
            let mut runner = Runner::new().unwrap();
            let mut different = Vec::new();
            for record in &records {
                let step = record["step"].as_array().unwrap();
                if cfg!(not(feature = "console")) && step[0] == "command" {
                    break;
                }
                let answer = runner.run(step).unwrap_or_else(|error| {
                    format!("!{}: {}", error.class, error.message.to_string_lossy())
                });
                let events: Vec<String> = mem::take(&mut *runner.events.log.lock().ignore_poison());
                let events: Vec<String> = events.iter().map(|event| mask(event)).collect();
                let expected: Vec<&str> = record["events"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Json::as_str)
                    .collect();
                let answer = mask(&answer);
                if answer != record["answer"] || events != expected {
                    let step = Json::from(step.clone());
                    different.push(format!(
                        "{step}\n  PHP:  {} {expected:?}\n  Rust: {answer} {events:?}",
                        record["answer"].as_str().unwrap()
                    ));
                }
            }
            different
        });
        match scenario.join() {
            Ok(steps) => different.extend(steps.into_iter().map(|step| format!("{name}: {step}"))),
            Err(_) => different.push(format!("{name}: panic")),
        }
    }
    assert!(
        different.is_empty(),
        "{}\n{}",
        different.len(),
        different.join("\n")
    );
}
