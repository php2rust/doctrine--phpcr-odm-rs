//! Converts stored documents to another translation strategy.
//!
//! Upstream: doctrine/phpcr-odm lib/Doctrine/ODM/PHPCR/Tools/Helper/TranslationConverter.php

use std::sync::Arc;
use std::{fmt, mem};

use indexmap::IndexMap;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_phpcr_phpcr::ExceptionClass;

use crate::class_utils::get_class;
use crate::document_manager_interface::DocumentManagerInterface;
use crate::exception::InvalidArgumentException;
use crate::mapping::ClassMetadataInfo;
use crate::query::builder::ConstraintMethods;
use crate::translation::LOCALE_NAMESPACE;
use crate::translation::translation_strategy::{
    ChildTranslationStrategy, NonTranslatedStrategy, TranslationStrategyInterface,
};

/// The strategy of a document without translations.
const NONE: &str = NonTranslatedStrategy::NAME;

/// `Doctrine\ODM\PHPCR\Tools\Helper\TranslationConverter`.
pub struct TranslationConverter {
    dm: Arc<dyn DocumentManagerInterface>,
    batch_size: usize,
    notices: IndexMap<String, String>,
}

impl fmt::Debug for TranslationConverter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TranslationConverter")
            .field("batch_size", &self.batch_size)
            .field("notices", &self.notices)
            .finish_non_exhaustive()
    }
}

/// A strategy with the metadata that it works with.
struct Side {
    strategy: Arc<dyn TranslationStrategyInterface>,
    name: String,
    metadata: Arc<ClassMetadataInfo>,
}

fn translator(name: &str) -> Option<String> {
    (name != NONE).then(|| name.to_owned())
}

impl TranslationConverter {
    /// `new TranslationConverter($dm)`: 200 documents at a time.
    pub fn new(dm: Arc<dyn DocumentManagerInterface>) -> Self {
        Self::with_batch_size(dm, 200)
    }

    /// `new TranslationConverter($dm, $batchSize)`.
    pub fn with_batch_size(dm: Arc<dyn DocumentManagerInterface>, batch_size: usize) -> Self {
        Self {
            dm,
            batch_size,
            notices: IndexMap::new(),
        }
    }

    /// `convert()`: converts one batch of documents. The caller saves the
    /// session, and calls this again while the result is `true`.
    ///
    /// The fields are by default those that are translated. The previous
    /// strategy is by default `none`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` for arguments that do not fit the mapping.
    pub fn convert(
        &mut self,
        document_class: &str,
        locales: &[String],
        fields: &[String],
        previous_strategy_name: Option<&str>,
    ) -> Result<bool, Thrown> {
        let mut previous_name = previous_strategy_name.unwrap_or(NONE).to_owned();
        let current_meta = self.dm.get_document_metadata(document_class)?;
        let mut current_name = current_meta
            .info()
            .translator
            .clone()
            .filter(|name| !name.is_empty() && name != "0")
            .unwrap_or_else(|| NONE.to_owned());

        if current_name == previous_name {
            let hint = if current_name == NONE {
                " To untranslate a document, you need to specify the previous translation strategy"
                    .to_owned()
            } else {
                format!(" Document is currently at {current_name}")
            };
            return Err(InvalidArgumentException::thrown(format!(
                "Previous and current strategy are the same.{hint}"
            )));
        }
        if locales.is_empty() && current_name != NONE {
            return Err(InvalidArgumentException::thrown(
                "When converting to translated content, the locales must be specified.",
            ));
        }
        self.notices.clear();

        let mut partial_untranslate = false;
        if are_translated(&current_meta.info(), fields)? == Some(false) && current_name != NONE {
            // Some fields go back to untranslated.
            partial_untranslate = true;
            previous_name = mem::replace(&mut current_name, NONE.to_owned());
            current_meta.update(|metadata| metadata.translator = None);
        }

        let current_strategy = self.strategy(&current_name)?;
        let previous_strategy = self.strategy(&previous_name)?;
        let fields = if !fields.is_empty() {
            fields.to_vec()
        } else if current_name == NONE {
            return Err(InvalidArgumentException::thrown(
                "To untranslate a document, you need to specify the fields that where previously translated",
            ));
        } else {
            current_meta.info().translatable_fields.clone()
        };

        // The query is for the previous strategy.
        current_meta.update(|metadata| {
            metadata.translator = translator(&previous_name);
            if current_name == NONE {
                metadata.translatable_fields.clone_from(&fields);
                for field in &fields {
                    if let Some(mapping) = metadata.mappings.get_mut(field) {
                        mapping.set("translated", true);
                    }
                }
            }
        });
        let documents = self.find_documents(document_class, &fields)?;
        current_meta.update(|metadata| {
            metadata.translator = translator(&current_name);
            if current_name == NONE {
                metadata.translatable_fields.clear();
                for field in &fields {
                    if let Some(mapping) = metadata.mappings.get_mut(field) {
                        mapping.unset("translated");
                    }
                }
            }
        });

        let current = Side {
            strategy: current_strategy,
            name: current_name,
            metadata: current_meta.info(),
        };
        let mut previous_meta = current.metadata.as_ref().clone();
        previous_meta.translator = translator(&previous_name);
        // Also for the `NonTranslatedStrategy`.
        previous_meta.translatable_fields.clone_from(&fields);
        let previous = Side {
            strategy: previous_strategy,
            name: previous_name,
            metadata: Arc::new(previous_meta),
        };

        let count = documents.len();
        for document in documents {
            let class = get_class(&document);
            if class != document_class {
                let path = self.dm.get_unit_of_work().get_document_id(&document)?;
                self.notices.insert(path, class);
                continue;
            }
            self.convert_document(
                &document,
                (&previous, &current),
                &fields,
                locales,
                partial_untranslate,
            )?;
        }
        Ok(count == self.batch_size)
    }

    /// `getLastNotices()`: the paths of the documents that the last batch
    /// left out, with their classes.
    pub const fn get_last_notices(&self) -> &IndexMap<String, String> {
        &self.notices
    }

    fn strategy(&self, name: &str) -> Result<Arc<dyn TranslationStrategyInterface>, Thrown> {
        if name == NONE {
            Ok(Arc::new(NonTranslatedStrategy::new(Arc::downgrade(
                &self.dm,
            ))))
        } else {
            self.dm.get_translation_strategy(name)
        }
    }

    fn find_documents(
        &self,
        document_class: &str,
        fields: &[String],
    ) -> Result<Vec<Object>, Thrown> {
        let builder = self.dm.create_query_builder()?;
        let any = builder
            .from_document(document_class, "d")?
            .r#where()?
            .or_x()?;
        for field in fields {
            any.field_isset(&format!("d.{field}"))?;
        }
        builder.set_max_results(i64::try_from(self.batch_size).ok());
        let documents = builder
            .get_query()?
            .execute(None, None)?
            .into_documents()
            .map_or_default(|documents| documents.to_array());
        Ok(documents
            .values()
            .filter_map(Value::as_object)
            .cloned()
            .collect())
    }

    fn convert_document(
        &self,
        document: &Object,
        (previous, current): (&Side, &Side),
        fields: &[String],
        locales: &[String],
        partial_untranslate: bool,
    ) -> Result<(), Thrown> {
        let node = self.dm.get_node_for_document(document)?;
        let mut data = PhpArray::new();
        for field in fields {
            data.insert(
                field.as_str(),
                current.metadata.get_field_value(document, field)?,
            );
        }
        if current.name == NONE {
            current
                .strategy
                .save_translation(&data, &node, &current.metadata, None)?;
        } else {
            for locale in locales {
                current
                    .strategy
                    .save_translation(&data, &node, &current.metadata, Some(locale))?;
            }
        }

        if partial_untranslate && previous.name == ChildTranslationStrategy::NAME {
            // The strategy would remove the whole child node.
            let locales = previous
                .strategy
                .get_locales_for(document, &node, &previous.metadata)?;
            for locale in locales {
                let translation = node.get_node(&format!("{LOCALE_NAMESPACE}:{locale}"))?;
                for field in fields {
                    let property = previous.metadata.get_field_mapping(field)?.property();
                    translation.set_property(&property, &Value::Null, None)?;
                }
            }
            return Ok(());
        }
        previous
            .strategy
            .remove_all_translations(document, &node, &previous.metadata)
    }
}

/// Whether the fields are translated: `None` without a field.
fn are_translated(metadata: &ClassMetadataInfo, fields: &[String]) -> Result<Option<bool>, Thrown> {
    let mut translated = None;
    for field in fields {
        let current = metadata
            .mappings
            .get(field)
            .is_some_and(|mapping| mapping.is_truthy("translated"));
        if translated.is_some_and(|translated| translated != current) {
            return Err(InvalidArgumentException::thrown(format!(
                "The list of specified fields {} contained both translated and untranslated fields. If you want to move back to untranslated, specify only the untranslated fields.",
                fields.join(", ")
            )));
        }
        translated = Some(current);
    }
    Ok(translated)
}
