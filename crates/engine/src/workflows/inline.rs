//! An entry of a list of inline tables (`{ hash = "…", description = "…" }`) written into the entry
//! it was read from, so the keys a newer copy wrote stay and a value that does not change keeps its
//! spelling.

use toml_edit::{InlineTable, Value};

/// `{ key = value, … }` spaced evenly, however a key added or taken out left it; an entry that did
/// not change is written as it was spelled (`set_list`).
pub(super) fn spaced(mut entry: InlineTable) -> Value {
    entry.fmt();
    Value::InlineTable(entry)
}

/// The old entry's table to write into, or a new one.
pub(super) fn inline_of(was: Option<&Value>) -> InlineTable {
    was.and_then(Value::as_inline_table)
        .cloned()
        .unwrap_or_default()
}

/// The text of the key `key` of an inline table.
pub(super) fn text_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.as_inline_table()?.get(key)?.as_str()
}

/// A description, none when empty.
pub(super) fn described(description: &str) -> Option<Value> {
    (!description.is_empty()).then(|| Value::from(description))
}

/// Set `key` to `value`, or take it out for none; a value that does not change keeps its spelling.
pub(super) fn put(table: &mut InlineTable, key: &str, value: Option<Value>) {
    match value {
        None => drop(table.remove(key)),
        Some(value) if table.get(key).and_then(Value::as_str) == value.as_str() => {}
        Some(value) => drop(table.insert(key, value)),
    }
}
