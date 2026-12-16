//! A converted `parser.toml` written as text, in the layout of the bundled file: the bundled file's
//! leading comment, then the couriers, the label profiles, the strips that are not couriers and the
//! lists, each short list on one line and each long one an entry a line.

use toml_edit::{Array, ArrayOfTables, DocumentMut, InlineTable, Item, Table, Value};

use super::edit::literal;
use super::parser_older::{Converted, ProfileRules, Rule, ShipRule};
use super::{BUNDLED_PARSER, Logo, PARSER_SCHEMA};

/// The bundled file's text before its `schema` line: how labels are read, and each key.
fn leading_comment() -> &'static str {
    BUNDLED_PARSER
        .find("schema =")
        .map_or("", |at| &BUNDLED_PARSER[..at])
}

pub(super) fn render(converted: &Converted) -> String {
    let notes: DocumentMut = BUNDLED_PARSER.parse().expect("the bundled parser is TOML");
    let mut doc = DocumentMut::new();
    doc["schema"] = toml_edit::value(PARSER_SCHEMA.to_string());
    let mut couriers = ArrayOfTables::new();
    for courier in &converted.couriers {
        let mut table = Table::new();
        table["code"] = toml_edit::value(courier.code.as_str());
        table["name"] = toml_edit::value(courier.name.as_str());
        couriers.push(spaced(table));
    }
    doc["couriers"] = Item::ArrayOfTables(couriers);
    let profiles = converted.profiles.iter().map(profile_table);
    doc["label_profile"] = Item::ArrayOfTables(profiles.collect());
    if !converted.not_courier.is_empty() {
        let mut table = Table::new();
        table["logos"] = Item::Value(logo_list(&converted.not_courier));
        doc["not_courier"] = Item::Table(noted(table, notes.get("not_courier")));
    }
    doc["order_id"] = Item::ArrayOfTables(rule_tables(&converted.order_ids, notes.get("order_id")));
    doc["ship_by"] = Item::ArrayOfTables(ship_by_tables(&converted.ship_by, notes.get("ship_by")));
    let mut packing = Table::new();
    packing["text"] = Item::Value(strings(&converted.packing_list));
    doc["packing_list"] = Item::Table(noted(packing, notes.get("packing_list")));
    format!("{}{doc}", leading_comment())
}

/// A table set off from the one before by a blank line.
fn spaced(mut table: Table) -> Table {
    table.decor_mut().set_prefix("\n");
    table
}

/// The table set off by a blank line and the comment the bundled table has, if any.
fn noted(mut table: Table, bundled: Option<&Item>) -> Table {
    let note = (bundled.and_then(first_table))
        .and_then(|bundled| bundled.decor().prefix()?.as_str().map(str::to_string));
    table
        .decor_mut()
        .set_prefix(note.unwrap_or_else(|| "\n".to_string()));
    table
}

/// The table, or the first of an array of tables.
fn first_table(item: &Item) -> Option<&Table> {
    match item {
        Item::Table(table) => Some(table),
        Item::ArrayOfTables(tables) => tables.get(0),
        _ => None,
    }
}

fn profile_table(profile: &ProfileRules) -> Table {
    let mut table = Table::new();
    table["name"] = toml_edit::value(profile.name.as_str());
    table["courier_code"] = toml_edit::value(profile.courier.as_str());
    if !profile.logos.is_empty() {
        table["logos"] = Item::Value(logo_list(&profile.logos));
    }
    if !profile.tracking_ids.is_empty() {
        let rules = profile.tracking_ids.iter().map(rule_entry);
        table["tracking_id"] = Item::Value(list(rules.collect()));
    }
    if !profile.keywords.is_empty() {
        table["keywords"] = Item::Value(strings(&profile.keywords));
    }
    spaced(table)
}

fn logo_list(logos: &[Logo]) -> Value {
    let entries = logos.iter().map(|logo| {
        let mut entry = InlineTable::new();
        entry.insert("hash", logo.hash.as_str().into());
        if !logo.description.is_empty() {
            entry.insert("description", logo.description.as_str().into());
        }
        entry.fmt();
        Value::InlineTable(entry)
    });
    list(entries.collect())
}

/// A tracking-ID rule as an inline table.
fn rule_entry(rule: &Rule) -> Value {
    let mut entry = InlineTable::new();
    if let Some(caption) = &rule.caption {
        entry.insert("caption", caption.as_str().into());
    }
    entry.insert("pattern", literal(&rule.pattern));
    if !rule.description.is_empty() {
        entry.insert("description", rule.description.as_str().into());
    }
    entry.fmt();
    Value::InlineTable(entry)
}

/// The Order ID rules, each a table of the array.
fn rule_tables(rules: &[Rule], bundled: Option<&Item>) -> ArrayOfTables {
    let mut tables = ArrayOfTables::new();
    for (at, rule) in rules.iter().enumerate() {
        let mut table = Table::new();
        if let Some(caption) = &rule.caption {
            table["caption"] = toml_edit::value(caption.as_str());
        }
        table["pattern"] = Item::Value(literal(&rule.pattern));
        if !rule.description.is_empty() {
            table["description"] = toml_edit::value(rule.description.as_str());
        }
        tables.push(if at == 0 {
            noted(table, bundled)
        } else {
            spaced(table)
        });
    }
    tables
}

fn ship_by_tables(rules: &[ShipRule], bundled: Option<&Item>) -> ArrayOfTables {
    let mut tables = ArrayOfTables::new();
    for (at, rule) in rules.iter().enumerate() {
        let mut table = Table::new();
        table["caption"] = toml_edit::value(rule.caption.as_str());
        table["format"] = toml_edit::value(rule.format.as_str());
        if !rule.description.is_empty() {
            table["description"] = toml_edit::value(rule.description.as_str());
        }
        tables.push(if at == 0 {
            noted(table, bundled)
        } else {
            spaced(table)
        });
    }
    tables
}

fn strings(words: &[String]) -> Value {
    Value::Array(
        words
            .iter()
            .map(|word| Value::from(word.as_str()))
            .collect(),
    )
}

/// A list of inline tables: on one line when it holds one, else an entry a line.
fn list(entries: Vec<Value>) -> Value {
    if entries.len() <= 1 {
        return Value::Array(entries.into_iter().collect());
    }
    let mut array = Array::new();
    for mut entry in entries {
        entry.decor_mut().set_prefix("\n  ");
        entry.decor_mut().set_suffix("");
        array.push_formatted(entry);
    }
    array.set_trailing("\n");
    array.set_trailing_comma(true);
    Value::Array(array)
}
