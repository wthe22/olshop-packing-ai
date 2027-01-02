//! A `config.toml` of format 1.x or 2.x (rules-file/config.md) as a 3.0 text: each filter and label
//! order in the words of today, and the line that says so. One of 1.x first takes the names 2.0 gave
//! its sort rules, `label_sort_rules` → `sort_rules`, `label_groups` → `groups`, `label_order` →
//! `order_by`, and a rule with no label order the legacy one, the order it printed in; its days after
//! which old output PDFs are deleted leave it for `app.toml`. The accounts, comments and the order of
//! the lines are kept as written.

use std::str::FromStr;

use serde::Deserialize;
use toml::Spanned;
use toml_edit::{DocumentMut, Item, Table, Value};

use super::edit::{literal, set_value};
use super::load::File;
use super::{CONFIG_FILE, CONFIG_SCHEMA, WorkflowsError, load_workflows};
use crate::label_order::LabelOrder;
use crate::rules::{SORT_RULE_SYNTAX, convert_filter, convert_sort_key};
use crate::schema::{Schema, SchemaFit};

#[derive(Deserialize)]
struct Version {
    schema: String,
}

/// What a 1.x file holds that a newer one does not.
#[derive(Deserialize)]
struct Moved {
    delete_output_pdfs_after_days: Option<Spanned<u16>>,
}

/// What of a 2.x file is written anew, where it stands.
#[derive(Deserialize)]
struct Older {
    schema: Spanned<String>,
    #[serde(default)]
    sort_rules: Vec<OlderRule>,
}

#[derive(Deserialize)]
struct OlderRule {
    groups: Vec<OlderGroup>,
}

#[derive(Deserialize)]
struct OlderGroup {
    code: String,
    filter: Option<Spanned<String>>,
}

/// The names 1.x gave what 2.0 names otherwise, each the old and the new.
const RENAMED: [(&str, &str); 3] = [
    ("label_sort_rules", "sort_rules"),
    ("label_groups", "groups"),
    ("label_order", "order_by"),
];

const FORMAT_1: Schema = Schema::new(1, 0);
const FORMAT_2: Schema = Schema::new(2, 0);

/// The `schema` of a `config.toml` of format 1.x or 2.x (`2.0`), none for any other text.
pub fn older_config(text: &str) -> Option<String> {
    let found = toml::from_str::<Version>(text).ok()?.schema;
    let version = Schema::parse(&found)?;
    [FORMAT_1, FORMAT_2]
        .iter()
        .any(|older| older.fit(version) == SchemaFit::Reads)
        .then_some(found)
}

fn is_format_1(text: &str) -> bool {
    (older_config(text).as_deref())
        .and_then(Schema::parse)
        .is_some_and(|found| FORMAT_1.fit(found) == SchemaFit::Reads)
}

/// The days after which old output PDFs are deleted, which a `config.toml` of format 1.x holds and
/// a newer one does not; none in any other text.
pub fn older_delete_days(text: &str) -> Result<Option<u16>, WorkflowsError> {
    if !is_format_1(text) {
        return Ok(None);
    }
    let file = File {
        name: CONFIG_FILE,
        text,
    };
    let moved: Moved = file.parse()?;
    file.days(moved.delete_output_pdfs_after_days.as_ref())
}

/// A `config.toml` of format 1.x or 2.x as a 3.0 text, not yet checked. The error is the old text's.
pub fn convert_config(text: &str) -> Result<String, WorkflowsError> {
    let older = File {
        name: CONFIG_FILE,
        text,
    };
    if older_config(text).is_none() {
        return Err(older.error_at(0, "the file is not in format 1.x or 2.x".to_string()));
    }
    older_delete_days(text)?;
    let from_1 = is_format_1(text);
    let named = match from_1 {
        true => (RENAMED.iter()).fold(text.to_string(), |text, (old, new)| text.replace(old, new)),
        false => text.to_string(),
    };
    let file = File {
        name: CONFIG_FILE,
        text: &named,
    };
    let rules: Older = file.parse()?;
    let filters = converted_filters(&file, &rules)?;
    let mut doc = DocumentMut::from_str(&with_syntax(&named, &rules.schema))
        .map_err(|error| file.error_at(0, error.message().to_string()))?;
    if from_1 {
        doc.remove("delete_output_pdfs_after_days");
    }
    let rules = (doc.get_mut("sort_rules")).and_then(Item::as_array_of_tables_mut);
    for (rule, filters) in rules
        .into_iter()
        .flat_map(|rules| rules.iter_mut())
        .zip(filters)
    {
        if from_1 && !rule.contains_key("order_by") {
            let legacy = LabelOrder::legacy();
            rule.insert(
                "order_by",
                Item::Value(Value::Array(legacy.texts().iter().collect())),
            );
        }
        convert_order(rule);
        let groups = (rule.get_mut("groups")).and_then(Item::as_array_of_tables_mut);
        let groups = groups.into_iter().flat_map(|groups| groups.iter_mut());
        for (group, filter) in groups.zip(filters) {
            convert_order(group);
            if let Some(filter) = filter {
                set_value(group, "filter", literal(&filter));
            }
        }
    }
    Ok(doc.to_string())
}

/// Each group's filter in the words of today, rule by rule.
fn converted_filters(
    file: &File<'_>,
    older: &Older,
) -> Result<Vec<Vec<Option<String>>>, WorkflowsError> {
    let converted = |group: &OlderGroup| {
        let Some(filter) = &group.filter else {
            return Ok(None);
        };
        convert_filter(filter.get_ref())
            .map(Some)
            .map_err(|error| file.filter_error(&group.code, filter.span(), error))
    };
    (older.sort_rules.iter())
        .map(|rule| rule.groups.iter().map(converted).collect())
        .collect()
}

/// The text with the schema of today, and right under it the line that says how its rules are written.
fn with_syntax(text: &str, schema: &Spanned<String>) -> String {
    let (before, after) = (&text[..schema.span().start], &text[schema.span().end..]);
    let line_end = after.find(['\r', '\n']).unwrap_or(after.len());
    let (rest_of_line, rest) = after.split_at(line_end);
    format!(
        "{before}\"{CONFIG_SCHEMA}\"{rest_of_line}\nsort_rule_syntax = {SORT_RULE_SYNTAX}{rest}"
    )
}

/// The keys of a table's `order_by`, each in the words of today.
fn convert_order(table: &mut Table) {
    let Some(keys) = table.get_mut("order_by").and_then(Item::as_array_mut) else {
        return;
    };
    for key in keys.iter_mut() {
        let Some(old) = key.as_str() else { continue };
        let now = convert_sort_key(old);
        if now != old {
            let decor = key.decor().clone();
            *key = Value::from(now);
            *key.decor_mut() = decor;
        }
    }
}

/// A `config.toml` of format 1.x or 2.x as the owner's migration writes it.
#[derive(Debug)]
pub struct MigratedConfig {
    pub text: String,
    /// Written into `app.toml` before `text` is.
    pub delete_output_pdfs_after_days: Option<u16>,
}

/// [`convert_config`], checked: the 3.0 text loads with `parser`, the data folder's `parser.toml`
/// of this format.
pub fn migrate_config(text: &str, parser: &str) -> Result<MigratedConfig, WorkflowsError> {
    let written = convert_config(text)?;
    load_workflows(parser, &written)?;
    Ok(MigratedConfig {
        text: written,
        delete_output_pdfs_after_days: older_delete_days(text)?,
    })
}
