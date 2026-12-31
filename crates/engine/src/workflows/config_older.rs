//! A `config.toml` of format 1.x (rules-file/config.md): its sort rules named as 2.0 names them,
//! `label_sort_rules` → `sort_rules`, `label_groups` → `groups`, `label_order` → `order_by`, and a
//! rule with no label order given the legacy one, the order it printed in. The days after which old
//! output PDFs are deleted leave it for `app.toml`. Its accounts, comments and the order of its
//! lines are kept as written.

use std::str::FromStr;

use serde::Deserialize;
use toml::Spanned;
use toml_edit::{DocumentMut, Item, Value};

use super::load::File;
use super::{CONFIG_FILE, CONFIG_SCHEMA, WorkflowsError, load_workflows};
use crate::label_order::LabelOrder;
use crate::schema::{Schema, SchemaFit};

#[derive(Deserialize)]
struct Version {
    schema: String,
}

/// What a 1.x file holds that 2.0 does not.
#[derive(Deserialize)]
struct Moved {
    delete_output_pdfs_after_days: Option<Spanned<u16>>,
}

/// The names 1.x gave what 2.0 names otherwise, each the old and the new.
const RENAMED: [(&str, &str); 3] = [
    ("label_sort_rules", "sort_rules"),
    ("label_groups", "groups"),
    ("label_order", "order_by"),
];

/// The `schema` of a `config.toml` of format 1.x (`1.0`), none for any other text.
pub fn older_config(text: &str) -> Option<String> {
    let found = toml::from_str::<Version>(text).ok()?.schema;
    (Schema::new(1, 0).fit(Schema::parse(&found)?) == SchemaFit::Reads).then_some(found)
}

/// The days after which old output PDFs are deleted, which a `config.toml` of format 1.x holds and
/// 2.0 does not; none in any other text.
pub fn older_delete_days(text: &str) -> Result<Option<u16>, WorkflowsError> {
    if older_config(text).is_none() {
        return Ok(None);
    }
    let file = File {
        name: CONFIG_FILE,
        text,
    };
    let moved: Moved = file.parse()?;
    file.days(moved.delete_output_pdfs_after_days.as_ref())
}

/// A `config.toml` of format 1.x as a 2.0 text, not yet checked. The error is the old text's.
pub fn convert_config(text: &str) -> Result<String, WorkflowsError> {
    let file = File {
        name: CONFIG_FILE,
        text,
    };
    if older_config(text).is_none() {
        return Err(file.error_at(0, "the file is not in format 1.x".to_string()));
    }
    older_delete_days(text)?;
    let renamed = RENAMED
        .iter()
        .fold(text.to_string(), |text, (old, new)| text.replace(old, new));
    let mut doc = DocumentMut::from_str(&renamed)
        .map_err(|error| file.error_at(0, error.message().to_string()))?;
    doc["schema"] = toml_edit::value(CONFIG_SCHEMA.to_string());
    doc.remove("delete_output_pdfs_after_days");
    if let Some(rules) = doc
        .get_mut("sort_rules")
        .and_then(Item::as_array_of_tables_mut)
    {
        for rule in rules
            .iter_mut()
            .filter(|rule| !rule.contains_key("order_by"))
        {
            let legacy = LabelOrder::legacy();
            rule.insert(
                "order_by",
                Item::Value(Value::Array(legacy.texts().iter().collect())),
            );
        }
    }
    Ok(doc.to_string())
}

/// A `config.toml` of format 1.x as the owner's migration writes it.
#[derive(Debug)]
pub struct MigratedConfig {
    pub text: String,
    /// Written into `app.toml` before `text` is.
    pub delete_output_pdfs_after_days: Option<u16>,
}

/// [`convert_config`], checked: the 2.0 text loads with `parser`, the data folder's `parser.toml`
/// of this format.
pub fn migrate_config(text: &str, parser: &str) -> Result<MigratedConfig, WorkflowsError> {
    let written = convert_config(text)?;
    load_workflows(parser, &written)?;
    Ok(MigratedConfig {
        text: written,
        delete_output_pdfs_after_days: older_delete_days(text)?,
    })
}
