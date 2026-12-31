//! The lists of `parser.toml` the Parse rules page writes whole (parse-rules.md): the Order ID
//! rules and the ship-by rules, each an entry of its array of tables tried in order, the
//! packing-list headings and the images that are not couriers. The file is edited through `toml_edit`: an entry the list already held
//! (its `origin`) keeps the keys a newer copy wrote that this one does not know, the comments before
//! it and the spelling of what did not change; the list's leading comment stays at its head, and a
//! list written one entry a line stays so, each entry with the note after it. The edit is loaded
//! again before it is returned, so a file that fails a check is never written.

use std::fmt;
use std::str::FromStr;

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, Value};

use super::edit::{literal, set_text, set_value};
use super::load::load_edited;
use super::logos::{LogoEdit, LogoFault, checked_logos, logo_values};
use super::parser_file::form_fault;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::label::DateFormat;

/// A list as the owner leaves it; a row left empty is not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListEdit {
    /// How the Order ID is read, in order.
    OrderId(Vec<IdRuleEdit>),
    /// The captions the ship-by date is printed after, each with the date's format, in order.
    ShipBy(Vec<ShipByEdit>),
    /// The headings that make a page the shop's packing list.
    PackingList(Vec<String>),
    /// The header images that are not couriers, by their hash; none is asked about. May be empty.
    NotCourier(Vec<LogoEdit>),
}

/// An Order ID rule as typed: an empty caption reads the ID anywhere on the label. `origin`: the
/// entry of the list as it was that the row shows, none for a new row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdRuleEdit {
    pub origin: Option<usize>,
    pub caption: String,
    pub pattern: String,
    pub description: String,
}

/// A ship-by rule as typed: the caption and the strptime format of the date after it. `origin`:
/// the entry of the list as it was that the row shows, none for a new row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShipByEdit {
    pub origin: Option<usize>,
    pub caption: String,
    pub format: String,
    pub description: String,
}

/// The parser's text with the list written, and the rules it now holds with `config`.
pub fn write_list(
    parser: &str,
    config: &str,
    edit: &ListEdit,
) -> Result<(String, Workflows), ListError> {
    load_workflows(parser, config)?;
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    match edit {
        ListEdit::OrderId(rules) => {
            let tables = order_id_tables(&old_tables(&doc, "order_id"), rules)?;
            set_tables(&mut doc, "order_id", tables);
        }
        ListEdit::ShipBy(rules) => {
            let tables = ship_by_tables(&old_tables(&doc, "ship_by"), rules)?;
            set_tables(&mut doc, "ship_by", tables);
        }
        ListEdit::PackingList(text) => {
            let table = doc
                .entry("packing_list")
                .or_insert_with(|| Item::Table(Table::new()))
                .as_table_mut()
                .expect("the rules loaded it as a table");
            set_list(table, "text", words(text)?);
        }
        ListEdit::NotCourier(logos) => {
            let logos = checked_logos(logos).map_err(ListError::Logo)?;
            let table = doc
                .entry("not_courier")
                .or_insert_with(|| Item::Table(Table::new()))
                .as_table_mut()
                .expect("the rules loaded it as a table");
            let old: Vec<Value> = (table.get("logos").and_then(Item::as_array))
                .map(|old| old.iter().cloned().collect())
                .unwrap_or_default();
            match logos.is_empty() {
                true => drop(table.remove("logos")),
                false => set_list(table, "logos", logo_values(&old, &logos)),
            }
        }
    }
    let written = doc.to_string();
    let workflows = load_edited(&written, config)?;
    Ok((written, workflows))
}

/// The entries of the array of tables `key` as the file holds them.
pub(super) fn old_tables(doc: &DocumentMut, key: &str) -> Vec<Table> {
    (doc.get(key).and_then(Item::as_array_of_tables))
        .map(|old| old.iter().cloned().collect())
        .unwrap_or_default()
}

/// The entry `origin` of `old` to write a row into, keys and comments and all; a new table for a
/// new row.
fn start(old: &[Table], origin: Option<usize>) -> (Option<usize>, Table) {
    match origin.and_then(|at| Some((at, old.get(at)?.clone()))) {
        Some((at, table)) => (Some(at), table),
        None => (None, Table::new()),
    }
}

/// Each Order ID rule as a table, the pattern checked; at least one.
fn order_id_tables(
    old: &[Table],
    rules: &[IdRuleEdit],
) -> Result<Vec<(Option<usize>, Table)>, ListError> {
    let mut tables = Vec::new();
    for rule in rules {
        let (caption, pattern) = (rule.caption.trim(), rule.pattern.trim());
        if pattern.is_empty() {
            match caption.is_empty() {
                true => continue,
                false => return Err(ListError::NoPattern(caption.to_string())),
            }
        }
        regex(pattern)?;
        let (origin, mut table) = start(old, rule.origin);
        match caption.is_empty() {
            true => drop(table.remove("caption")),
            false => set_text(&mut table, "caption", caption),
        }
        set_pattern(&mut table, pattern);
        described(&mut table, &rule.description);
        tables.push((origin, table));
    }
    match tables.is_empty() {
        true => Err(ListError::Empty),
        false => Ok(tables),
    }
}

/// Each ship-by rule as a table, the format checked; at least one.
fn ship_by_tables(
    old: &[Table],
    rules: &[ShipByEdit],
) -> Result<Vec<(Option<usize>, Table)>, ListError> {
    let mut tables = Vec::new();
    for rule in rules {
        let (caption, format) = (rule.caption.trim(), rule.format.trim());
        match (caption.is_empty(), format.is_empty()) {
            (true, true) => continue,
            (true, false) => return Err(ListError::NoCaption(format.to_string())),
            (false, true) => return Err(ListError::NoFormat(caption.to_string())),
            (false, false) => {}
        }
        if DateFormat::new(format).is_none() {
            return Err(ListError::NotDateForm(format.to_string()));
        }
        let (origin, mut table) = start(old, rule.origin);
        set_text(&mut table, "caption", caption);
        set_text(&mut table, "format", format);
        described(&mut table, &rule.description);
        tables.push((origin, table));
    }
    match tables.is_empty() {
        true => Err(ListError::Empty),
        false => Ok(tables),
    }
}

/// A pattern as a literal string, so a regex's backslashes stay as typed; unchanged, as spelled.
pub(super) fn set_pattern(table: &mut Table, pattern: &str) {
    if table.get("pattern").and_then(Item::as_str) != Some(pattern) {
        set_value(table, "pattern", literal(pattern));
    }
}

/// The description, taken out when empty.
fn described(table: &mut Table, description: &str) {
    match description.trim() {
        "" => drop(table.remove("description")),
        description => set_text(table, "description", description),
    }
}

/// Write the array of tables `key` as `tables`, in their order, each with the entry of the old list
/// it was written into. An old entry keeps the comments before it, but for the comment before the
/// old list's first entry, which stays before the first.
pub(super) fn set_tables(doc: &mut DocumentMut, key: &str, tables: Vec<(Option<usize>, Table)>) {
    let old = old_tables(doc, key);
    let lead = old
        .first()
        .and_then(|first| first.decor().prefix())
        .cloned();
    let position = old.first().and_then(Table::position);
    let mut written = ArrayOfTables::new();
    for (at, (origin, mut table)) in tables.into_iter().enumerate() {
        match (at, &lead) {
            (0, Some(lead)) => table.decor_mut().set_prefix(lead.clone()),
            (0, None) => {}
            _ if origin.is_none_or(|was| was == 0) => table.decor_mut().set_prefix("\n"),
            _ => {}
        }
        // One place for all, so they are written in the list's order.
        table.set_position(position);
        written.push(table);
    }
    doc.insert(key, Item::ArrayOfTables(written));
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
    match form_fault(form) {
        Some(fault) => Err(ListError::BadForm(form.to_string(), fault.to_string())),
        None => Ok(()),
    }
}

/// Plain words as basic strings; at least one.
fn words(entries: &[String]) -> Result<Vec<Value>, ListError> {
    let entries = filled(entries);
    if entries.is_empty() {
        return Err(ListError::Empty);
    }
    Ok(entries.into_iter().map(Value::from).collect())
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
    /// The list would be empty.
    Empty,
    /// The pattern, and why it cannot be one: not a regex, or it fits an empty text.
    BadForm(String, String),
    /// A date format that does not read a whole date.
    NotDateForm(String),
    /// A date format with no caption before it.
    NoCaption(String),
    /// A caption to read an Order ID after, with no pattern.
    NoPattern(String),
    /// A caption to read a date after, with no format.
    NoFormat(String),
    /// A logo that cannot be written.
    Logo(LogoFault),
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
            ListError::Empty => f.write_str("Keep at least one row."),
            ListError::BadForm(form, why) => write!(f, "The pattern {form} {why}."),
            ListError::NotDateForm(format) => {
                write!(
                    f,
                    "The format {format} does not give a whole date. Use day, month and year, like %d-%m-%Y."
                )
            }
            ListError::NoCaption(format) => {
                write!(f, "Fill in Text before in the row with {format}.")
            }
            ListError::NoPattern(caption) => write!(f, "Fill in Pattern for \"{caption}\"."),
            ListError::NoFormat(caption) => write!(f, "Fill in Format for \"{caption}\"."),
            ListError::Logo(fault) => fault.fmt(f),
        }
    }
}

impl std::error::Error for ListError {}
