//! The lists of `parser.toml` the Parse rules page writes whole (parse-rules.md): the Order ID
//! forms, anywhere on the page and after a caption, the ship-by captions and the packing-list
//! words. The file is edited through `toml_edit`: a list keeps its place and the comment after it,
//! an entry the list already held keeps its spelling, and a list written one entry a line stays so,
//! each entry with the note after it. The edit is loaded again before it is returned, so a file that
//! fails a check is never written.

use std::fmt;
use std::str::FromStr;

use regex::Regex;
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, Value};

use super::couriers::plain_error;
use super::edit::{literal, set_value};
use super::{Workflows, WorkflowsError, load_workflows};

/// A list as the owner leaves it; an entry left empty is not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListEdit {
    /// The Order ID forms a token fits anywhere on the page.
    OrderIdForms(Vec<String>),
    /// The Order ID forms read right after a caption.
    OrderIdCaptioned(Vec<CaptionedEdit>),
    /// The captions the ship-by date is printed after.
    ShipBy(Vec<String>),
    /// The words that make a page the shop's packing list.
    PackingList(Vec<String>),
}

/// A caption and the form of the ID printed after it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptionedEdit {
    pub caption: String,
    pub form: String,
}

/// The parser's text with the list written, and the rules it now holds with `config`.
pub fn write_list(
    parser: &str,
    config: &str,
    edit: &ListEdit,
) -> Result<(String, Workflows), ListError> {
    let workflows = load_workflows(parser, config)?;
    let (table, key, values) = match edit {
        ListEdit::OrderIdForms(forms) => {
            let forms = filled(forms);
            forms.iter().try_for_each(|form| regex(form))?;
            if forms.is_empty() && workflows.order_id_captioned.is_empty() {
                return Err(ListError::Empty);
            }
            (
                "order_id",
                "forms",
                forms.iter().map(|form| literal(form)).collect(),
            )
        }
        ListEdit::OrderIdCaptioned(pairs) => {
            let values = captioned(pairs)?;
            if values.is_empty() && workflows.order_id_forms.is_empty() {
                return Err(ListError::Empty);
            }
            ("order_id", "captioned", values)
        }
        ListEdit::ShipBy(captions) => ("ship_by", "captions", words(captions)?),
        ListEdit::PackingList(text) => ("packing_list", "text", words(text)?),
    };
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let table = doc
        .entry(table)
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_mut()
        .expect("the rules loaded it as a table");
    set_list(table, key, values);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The entries trimmed, the empty ones left out.
fn filled(entries: &[String]) -> Vec<&str> {
    entries
        .iter()
        .map(|entry| entry.trim())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn regex(form: &str) -> Result<(), ListError> {
    Regex::new(&format!("^(?:{form})$"))
        .map(|_| ())
        .map_err(|error| ListError::NotRegex(form.to_string(), plain_error(&error)))
}

/// Plain words as basic strings; at least one.
fn words(entries: &[String]) -> Result<Vec<Value>, ListError> {
    let entries = filled(entries);
    if entries.is_empty() {
        return Err(ListError::Empty);
    }
    Ok(entries.into_iter().map(Value::from).collect())
}

/// Each pair as `{ caption = "…", form = '…' }`; a row left empty is left out, a half-filled one
/// refused.
fn captioned(pairs: &[CaptionedEdit]) -> Result<Vec<Value>, ListError> {
    let mut values = Vec::new();
    for pair in pairs {
        let (caption, form) = (pair.caption.trim(), pair.form.trim());
        match (caption.is_empty(), form.is_empty()) {
            (true, true) => continue,
            (true, false) => return Err(ListError::NoCaption(form.to_string())),
            (false, true) => return Err(ListError::NoForm(caption.to_string())),
            (false, false) => regex(form)?,
        }
        let mut table = InlineTable::new();
        table.insert("caption", caption.into());
        table.insert("form", literal(form));
        values.push(Value::InlineTable(table));
    }
    Ok(values)
}

/// Write the list `key` of `table` as `values`. An entry the old list holds is that entry,
/// spelling and all; an unchanged list is left as it is.
pub(super) fn set_list(table: &mut Table, key: &str, values: Vec<Value>) {
    let Some(old) = table.get(key).and_then(Item::as_array) else {
        table.insert(key, Item::Value(Value::Array(values.into_iter().collect())));
        return;
    };
    let unchanged = old.len() == values.len()
        && old
            .iter()
            .zip(&values)
            .all(|(old, new)| same_entry(old, new));
    if unchanged {
        return;
    }
    let list = match prefix(old, 0).contains('\n') && !values.is_empty() {
        true => one_a_line(old, values),
        false => {
            let mut list: Array = values
                .into_iter()
                .map(|value| spelled(old, value))
                .collect();
            list.iter_mut().for_each(|value| value.decor_mut().clear());
            list
        }
    };
    set_value(table, key, Value::Array(list));
}

/// The list one entry a line, as `old` is: each entry keeps the note after it on its line.
fn one_a_line(old: &Array, values: Vec<Value>) -> Array {
    let first = prefix(old, 0).to_string();
    let indent = first.rsplit('\n').next().unwrap_or_default().to_string();
    let trailing = old.trailing().as_str().unwrap_or_default();
    let rest = trailing.split_once('\n').map_or("", |(_, rest)| rest);
    // The text after an old entry up to its line's end: in the next entry's prefix, or the list's
    // trailing text after the last.
    let note = |at: usize| {
        let after = match at + 1 < old.len() {
            true => prefix(old, at + 1),
            false => trailing,
        };
        after.split_once('\n').map_or("", |(note, _)| note)
    };
    let mut used = vec![false; old.len()];
    let mut list = Array::new();
    let mut last_note = "";
    for (at, value) in values.into_iter().enumerate() {
        let was = (0..old.len())
            .find(|&i| !used[i] && old.get(i).is_some_and(|was| same_entry(was, &value)));
        let mut value = match was {
            Some(i) => {
                used[i] = true;
                old.get(i).expect("found above").clone()
            }
            None => value,
        };
        let prefix = match at {
            0 => first.clone(),
            _ => format!("{last_note}\n{indent}"),
        };
        value.decor_mut().set_prefix(prefix);
        value.decor_mut().set_suffix("");
        last_note = was.map_or("", note);
        list.push_formatted(value);
    }
    list.set_trailing(format!("{last_note}\n{rest}"));
    list.set_trailing_comma(old.trailing_comma());
    list
}

/// The old entry with the same words, spelled as it was; else `value`.
fn spelled(old: &Array, value: Value) -> Value {
    old.iter()
        .find(|was| same_entry(was, &value))
        .cloned()
        .unwrap_or(value)
}

/// The text before the entry `at` of `list`.
fn prefix(list: &Array, at: usize) -> &str {
    list.get(at)
        .and_then(|value| value.decor().prefix())
        .and_then(|prefix| prefix.as_str())
        .unwrap_or_default()
}

/// Whether two entries hold the same words, however they are spelled.
fn same_entry(old: &Value, new: &Value) -> bool {
    match (old, new) {
        (Value::String(old), Value::String(new)) => old.value() == new.value(),
        (Value::InlineTable(old), Value::InlineTable(new)) => {
            old.len() == new.len()
                && old
                    .iter()
                    .all(|(key, value)| new.get(key).and_then(Value::as_str) == value.as_str())
        }
        _ => false,
    }
}

/// Why a list was not written; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    /// The list, or both Order ID lists, would be empty.
    Empty,
    /// The form, and why it is not a regex.
    NotRegex(String, String),
    /// A form with no caption before it.
    NoCaption(String),
    /// A caption with no form after it.
    NoForm(String),
}

impl From<WorkflowsError> for ListError {
    fn from(error: WorkflowsError) -> Self {
        ListError::Check(error)
    }
}

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ListError::Check(error) => error.fmt(f),
            ListError::Empty => f.write_str("Keep at least one."),
            ListError::NotRegex(form, why) => write!(f, "{form} is not a regex: {why}."),
            ListError::NoCaption(form) => write!(f, "Type the caption before {form}."),
            ListError::NoForm(caption) => write!(f, "Type the form after {caption}."),
        }
    }
}

impl std::error::Error for ListError {}
