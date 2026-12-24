//! The changes of one document.
//!
//! PHP keeps them as an array with the keys `fields` and `reorderings`,
//! and gives a reference to it to the listeners of `preUpdate`. Here the
//! clones of a [`ChangeSet`] share their content.
//!
//! Upstream: none

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Handle, Key, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::poison::IgnorePoison;

/// What `NodeHelper::calculateOrderBefore()` gives: a name, and the name
/// that it goes in front of (`None`: at the end).
pub type Reordering = Vec<(String, Option<String>)>;

#[derive(Debug, Default)]
struct Changes {
    fields: Option<Handle<PhpArray>>,
    reorderings: Option<Vec<Reordering>>,
}

/// `$documentChangesets[$oid]`.
#[derive(Debug, Clone, Default)]
pub struct ChangeSet(Arc<Mutex<Changes>>);

impl ChangeSet {
    /// `['fields' => $fields]`.
    pub fn with_fields(fields: PhpArray) -> Self {
        let change_set = Self::default();
        change_set.set_fields(fields);
        change_set
    }

    /// `$changeSet['fields'] ?? null`, shared.
    pub fn fields(&self) -> Option<Handle<PhpArray>> {
        self.0.lock().ignore_poison().fields.clone()
    }

    /// `$changeSet['fields'] ?? []`.
    pub fn field_values(&self) -> PhpArray {
        self.fields().map_or_default(|fields| fields.get())
    }

    /// `$changeSet['fields'] = $fields`.
    pub fn set_fields(&self, fields: PhpArray) {
        let mut changes = self.0.lock().ignore_poison();
        match &changes.fields {
            Some(old) => {
                let old = old.clone();
                drop(changes);
                old.replace(fields);
            }
            None => changes.fields = Some(Handle::new(fields)),
        }
    }

    /// `unset($changeSet['fields'][$name])`.
    pub fn unset_field(&self, name: &str) {
        if let Some(fields) = self.fields() {
            fields.with_mut(|fields| {
                fields.remove(&Key::from(name));
            });
        }
    }

    /// `$changeSet['reorderings'] ?? []`.
    pub fn reorderings(&self) -> Vec<Reordering> {
        self.0
            .lock()
            .ignore_poison()
            .reorderings
            .clone()
            .unwrap_or_default()
    }

    /// `$changeSet['reorderings'][] = $reordering`.
    pub fn add_reordering(&self, reordering: Reordering) {
        self.0
            .lock()
            .ignore_poison()
            .reorderings
            .get_or_insert_default()
            .push(reordering);
    }

    /// `$changeSet['reorderings'] = []`.
    pub fn clear_reorderings(&self) {
        self.0.lock().ignore_poison().reorderings = Some(Vec::new());
    }

    /// The array of PHP.
    pub fn to_array(&self) -> PhpArray {
        let mut array = PhpArray::new();
        if let Some(fields) = self.fields() {
            array.insert("fields", Value::Array(fields.get()));
        }
        let reorderings = self.0.lock().ignore_poison().reorderings.clone();
        if let Some(reorderings) = reorderings {
            let reorderings: Vec<Value> = reorderings
                .into_iter()
                .map(|reordering| {
                    Value::Array(
                        reordering
                            .into_iter()
                            .map(|(name, before)| (name, before.map_or(Value::Null, Value::from)))
                            .collect(),
                    )
                })
                .collect();
            array.insert("reorderings", Value::Array(PhpArray::list(reorderings)));
        }
        array
    }
}

/// The two values of a changed field: `[$old, $new]`.
pub fn change(old: Value, new: Value) -> Value {
    Value::Array(PhpArray::list(vec![old, new]))
}

/// `$data[$index]` of a changed field.
pub fn change_part(data: &Value, index: i64) -> Result<Value, Thrown> {
    data.as_array()
        .and_then(|data| data.get(&Key::Int(index)).cloned())
        .ok_or_else(|| Thrown::new("Error", format!("Undefined array key {index}"), 0))
}
