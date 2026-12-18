//! The Sort rules screen's edits written into `config.toml` (rules-file/config.md): a
//! rule's groups replaced, a rule added, renamed, switched on or off, or deleted. The file is
//! edited through `toml_edit`, so the owner's comments stay with their tables and a filter that
//! was not changed keeps its text exactly; every edit is loaded again before it is returned, so a
//! file that fails a check is never written. A rule's label order is always written, `[]` for the
//! read order; a rule the file holds none for prints in the legacy order until Check data writes
//! it in ([`write_legacy_orders`]).

use std::fmt;
use std::str::FromStr;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value};

use super::{BUILT_IN_RULE, Workflows, WorkflowsError, load_workflows};
use crate::label_order::LabelOrder;
use crate::sorting::is_custom_rule_name;

/// A rule's card as the screen sends it back: its label order and its groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleEdit {
    pub label_order: LabelOrder,
    pub groups: Vec<GroupEdit>,
}

/// One label group as the screen sends it back. `origin` is its place in the rule as loaded, so
/// its comments and an unchanged filter's text are kept; none for a group added on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupEdit {
    pub code: String,
    pub name: String,
    pub filter: Option<String>,
    /// None: the rule's.
    pub label_order: Option<LabelOrder>,
    pub origin: Option<usize>,
}

/// What *+ New rule* starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewRule<'a> {
    /// One group `Z Lainnya` with no filter.
    Empty,
    CopyOf(&'a str),
}

/// The file with rule `rule`'s label order and groups replaced by `card`'s, the groups in their
/// order. Every function here takes `parser.toml`'s text too, since the file's courier filters are
/// checked against it.
pub fn write_rule(
    parser: &str,
    text: &str,
    rule: &str,
    card: &RuleEdit,
) -> Result<(String, Workflows), EditError> {
    edit(parser, text, |rules| {
        let table = rule_table(rules, rule)?;
        set_order(table, Some(&card.label_order));
        let old: Vec<Table> = table
            .get("label_groups")
            .and_then(Item::as_array_of_tables)
            .map(|groups| groups.iter().cloned().collect())
            .unwrap_or_default();
        let mut written = ArrayOfTables::new();
        for group in &card.groups {
            let mut table = group
                .origin
                .and_then(|at| old.get(at).cloned())
                .unwrap_or_default();
            set_text(&mut table, "code", &group.code);
            set_text(&mut table, "name", &group.name);
            match &group.filter {
                Some(filter) if table.get("filter").and_then(Item::as_str) != Some(filter) => {
                    table.insert("filter", filter_item(filter));
                }
                Some(_) => {}
                None => {
                    table.remove("filter");
                }
            }
            set_order(&mut table, group.label_order.as_ref());
            written.push(table);
        }
        table.insert("label_groups", Item::ArrayOfTables(written));
        Ok(())
    })
}

/// Write `label_order`, or take the key away for none; an order that reads the same as the one
/// written keeps its spelling.
fn set_order(table: &mut Table, order: Option<&LabelOrder>) {
    let written = table
        .get("label_order")
        .and_then(Item::as_array)
        .and_then(|texts| {
            let texts: Option<Vec<&str>> = texts.iter().map(|text| text.as_str()).collect();
            LabelOrder::parse(&texts?).ok()
        });
    match order {
        Some(order) if written.as_ref() != Some(order) => {
            set_value(
                table,
                "label_order",
                Value::Array(order.texts().iter().collect()),
            );
        }
        Some(_) => {}
        None => {
            table.remove("label_order");
        }
    }
}

/// The file with a rule `name` added after the others.
pub fn add_rule(
    parser: &str,
    text: &str,
    name: &str,
    from: NewRule<'_>,
) -> Result<(String, Workflows), EditError> {
    refuse_custom(name)?;
    edit(parser, text, |rules| {
        let mut table = match from {
            NewRule::CopyOf(rule) => {
                let mut copy = rule_table(rules, rule)?.clone();
                copy.decor_mut().clear();
                copy.remove("enabled");
                copy
            }
            NewRule::Empty => built_in_tables().get(0).expect("the built-in rule").clone(),
        };
        table.insert("name", toml_edit::value(name));
        rules.push(table);
        Ok(())
    })
}

/// The file with rule `rule` named `name`. Saved batches keep the name they recorded.
pub fn rename_rule(
    parser: &str,
    text: &str,
    rule: &str,
    name: &str,
) -> Result<(String, Workflows), EditError> {
    refuse_custom(name)?;
    edit(parser, text, |rules| {
        set_text(rule_table(rules, rule)?, "name", name);
        Ok(())
    })
}

/// A name that starts with *Custom -* is kept for a plan changed for one batch.
fn refuse_custom(name: &str) -> Result<(), EditError> {
    match is_custom_rule_name(name) {
        true => Err(EditError::CustomName),
        false => Ok(()),
    }
}

/// The file with rule `rule` offered on New batch or not. On is the default, so it is written as
/// no key; off as `enabled = false`. The only rule that is on stays on.
pub fn set_rule_enabled(
    parser: &str,
    text: &str,
    rule: &str,
    enabled: bool,
) -> Result<(String, Workflows), EditError> {
    edit(parser, text, |rules| {
        if !enabled && only_one_on(rules, rule) {
            return Err(EditError::LastOn);
        }
        let table = rule_table(rules, rule)?;
        if enabled {
            table.remove("enabled");
        } else {
            table.insert("enabled", toml_edit::value(false));
        }
        Ok(())
    })
}

/// The file without rule `rule`; the last rule, and the only one that is on, cannot go.
pub fn delete_rule(parser: &str, text: &str, rule: &str) -> Result<(String, Workflows), EditError> {
    edit(parser, text, |rules| {
        let at = rules
            .iter()
            .position(|table| table.get("name").and_then(Item::as_str) == Some(rule))
            .ok_or_else(|| EditError::NoRule(rule.to_string()))?;
        if rules.len() == 1 {
            return Err(EditError::LastRule);
        }
        if only_one_on(rules, rule) {
            return Err(EditError::LastOn);
        }
        rules.remove(at);
        Ok(())
    })
}

/// Whether `rule` is the one rule that is on.
fn only_one_on(rules: &ArrayOfTables, rule: &str) -> bool {
    let on = |table: &Table| table.get("enabled").and_then(Item::as_bool) != Some(false);
    let mut on_names = rules
        .iter()
        .filter(|table| on(table))
        .map(|table| table.get("name").and_then(Item::as_str));
    on_names.next() == Some(Some(rule)) && on_names.next().is_none()
}

/// Load, change the sort rules, write, and load again: the edit is kept only when the whole file
/// still passes every check.
fn edit(
    parser: &str,
    text: &str,
    change: impl FnOnce(&mut ArrayOfTables) -> Result<(), EditError>,
) -> Result<(String, Workflows), EditError> {
    load_workflows(parser, text)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    if doc.get("label_sort_rules").is_none() {
        doc.insert("label_sort_rules", Item::ArrayOfTables(built_in_tables()));
    }
    let rules = doc
        .get_mut("label_sort_rules")
        .and_then(Item::as_array_of_tables_mut)
        .expect("the rules loaded it as an array of tables");
    change(rules)?;
    free_positions(&mut doc);
    let written = doc.to_string();
    let workflows = load_workflows(parser, &written)?;
    Ok((written, workflows))
}

/// The rules the file holds no label order for, by name, in file order; a file without rules
/// holds none of them.
pub fn rules_without_order(text: &str) -> Vec<String> {
    let Ok(doc) = DocumentMut::from_str(text) else {
        return Vec::new();
    };
    doc.get("label_sort_rules")
        .and_then(Item::as_array_of_tables)
        .map(|rules| {
            rules
                .iter()
                .filter(|table| !table.contains_key("label_order"))
                .filter_map(|table| table.get("name").and_then(Item::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The file with the legacy order written into every rule that holds no label order, so each
/// prints as before.
pub fn write_legacy_orders(parser: &str, text: &str) -> Result<(String, Workflows), EditError> {
    edit(parser, text, |rules| {
        for table in rules.iter_mut() {
            if !table.contains_key("label_order") {
                set_order(table, Some(&LabelOrder::legacy()));
            }
        }
        Ok(())
    })
}

/// The built-in rule as tables, written into a file that had no rule when an edit touches the
/// rules, and as a new empty rule: one group `Z Lainnya`, in the read order.
fn built_in_tables() -> ArrayOfTables {
    let mut group = Table::new();
    group.insert("code", toml_edit::value("Z"));
    group.insert("name", toml_edit::value("Lainnya"));
    let mut groups = ArrayOfTables::new();
    groups.push(group);
    let mut rule = Table::new();
    rule.insert("name", toml_edit::value(BUILT_IN_RULE));
    rule.insert(
        "label_order",
        Item::Value(Value::Array(toml_edit::Array::new())),
    );
    rule.insert("label_groups", Item::ArrayOfTables(groups));
    let mut rules = ArrayOfTables::new();
    rules.push(rule);
    rules
}

/// The sort rules lose their place in the file, so they are written in the order of the list,
/// after the table before them.
pub(super) fn free_positions(doc: &mut DocumentMut) {
    let Some(rules) = doc
        .get_mut("label_sort_rules")
        .and_then(Item::as_array_of_tables_mut)
    else {
        return;
    };
    for rule in rules.iter_mut() {
        rule.set_position(None);
        if let Some(groups) = rule
            .get_mut("label_groups")
            .and_then(Item::as_array_of_tables_mut)
        {
            for group in groups.iter_mut() {
                group.set_position(None);
            }
        }
    }
}

fn rule_table<'a>(rules: &'a mut ArrayOfTables, rule: &str) -> Result<&'a mut Table, EditError> {
    rules
        .iter_mut()
        .find(|table| table.get("name").and_then(Item::as_str) == Some(rule))
        .ok_or_else(|| EditError::NoRule(rule.to_string()))
}

/// Set a text key only when it changes, so an unchanged value keeps its spelling.
/// Whether two captions are the same words as the label is read: whatever their spacing and case.
pub(super) fn same_caption(one: &str, other: &str) -> bool {
    let letters = |text: &str| -> String {
        (text.chars().filter(|c| !c.is_whitespace()))
            .flat_map(char::to_lowercase)
            .collect()
    };
    letters(one) == letters(other)
}

pub(super) fn set_text(table: &mut Table, key: &str, value: &str) {
    if table.get(key).and_then(Item::as_str) != Some(value) {
        set_value(table, key, value.into());
    }
}

/// Set `key` to `value`; a key already there keeps its place, its comments and the comment after
/// its value.
pub(super) fn set_value(table: &mut Table, key: &str, mut value: Value) {
    match table.get_mut(key) {
        Some(item) => {
            if let Some(old) = item.as_value() {
                *value.decor_mut() = old.decor().clone();
            }
            *item = Item::Value(value);
        }
        None => {
            table.insert(key, Item::Value(value));
        }
    }
}

/// A filter as a literal string, so its double quotes need no escaping.
fn filter_item(text: &str) -> Item {
    Item::Value(literal(text))
}

/// Text as a literal string (`'…'`), so its double quotes and backslashes need no escaping; a
/// basic string when it holds a `'` or a line break.
pub(super) fn literal(text: &str) -> Value {
    if !text.contains(['\'', '\n'])
        && let Ok(value) = format!("'{text}'").parse::<Value>()
    {
        return value;
    }
    text.into()
}

/// Why an edit was not made; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    NoRule(String),
    LastRule,
    /// The rule is the only one that is on: New batch would have none to offer.
    LastOn,
    /// A name that starts with *Custom*.
    CustomName,
}

impl From<WorkflowsError> for EditError {
    fn from(error: WorkflowsError) -> Self {
        EditError::Check(error)
    }
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EditError::Check(error) => error.fmt(f),
            EditError::NoRule(rule) => write!(f, "There is no sort rule {rule:?}."),
            EditError::LastRule => f.write_str("The last sort rule cannot be deleted."),
            EditError::LastOn => f.write_str(
                "A new batch needs a sort rule that is on: switch another one on first.",
            ),
            EditError::CustomName => f.write_str(
                "A name that starts with Custom - is kept for a plan changed for one batch.",
            ),
        }
    }
}

impl std::error::Error for EditError {}
