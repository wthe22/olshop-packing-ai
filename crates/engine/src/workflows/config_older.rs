//! A `config.toml` of format 1.x (rules-file/config.md): its sort rules named as 2.0 names them,
//! `label_sort_rules` → `sort_rules`, `label_groups` → `groups`, `label_order` → `order_by`, and a
//! rule with no label order given the legacy one, the order it printed in. Its accounts, comments
//! and the order of its lines are kept as written.

use std::str::FromStr;

use serde::Deserialize;
use toml_edit::{DocumentMut, Item, Value};

use super::load::File;
use super::{CONFIG_FILE, CONFIG_SCHEMA, Workflows, WorkflowsError, load_workflows};
use crate::label_order::LabelOrder;
use crate::schema::{Schema, SchemaFit};

#[derive(Deserialize)]
struct Version {
    schema: String,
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

/// A `config.toml` of format 1.x as a 2.0 text, not yet checked. The error is the old text's.
pub fn convert_config(text: &str) -> Result<String, WorkflowsError> {
    let file = File {
        name: CONFIG_FILE,
        text,
    };
    if older_config(text).is_none() {
        return Err(file.error_at(0, "it is not of format 1.x".to_string()));
    }
    let renamed = RENAMED
        .iter()
        .fold(text.to_string(), |text, (old, new)| text.replace(old, new));
    let mut doc = DocumentMut::from_str(&renamed)
        .map_err(|error| file.error_at(0, error.message().to_string()))?;
    doc["schema"] = toml_edit::value(CONFIG_SCHEMA.to_string());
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

/// [`convert_config`], checked: the 2.0 text loads with `parser`, the data folder's `parser.toml`
/// of this format. With the rules it holds.
pub fn migrate_config(text: &str, parser: &str) -> Result<(String, Workflows), WorkflowsError> {
    let written = convert_config(text)?;
    let rules = load_workflows(parser, &written)?;
    Ok((written, rules))
}
