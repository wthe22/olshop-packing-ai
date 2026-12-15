//! The logo prompt's answers written into `parser.toml` (courier.md): a logo the owner
//! names goes into that courier's classifier, an image answered *Not a courier* into
//! `not_courier`. The file is edited through `toml_edit`, so the owner's comments and every entry
//! the answer does not touch stay as they were.

use std::str::FromStr;

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table, Value};

use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// What the owner said a header image is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogoIs {
    Courier(CourierCode),
    NotCourier,
}

/// The parser's text with the image's byte hash remembered, and the rules it now holds with
/// `config`. A hash already remembered changes nothing; a courier without a classifier gets one.
pub fn remember_logo(
    text: &str,
    config: &str,
    hash: &str,
    logo: &LogoIs,
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(text, config)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    match logo {
        LogoIs::Courier(code) => push_word(classifier(&mut doc, code), "logos", hash),
        LogoIs::NotCourier => {
            let table = doc
                .entry("not_courier")
                .or_insert_with(|| Item::Table(Table::new()))
                .as_table_mut()
                .expect("the rules loaded it as a table");
            push_word(table, "logos", hash);
        }
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text with an instant label's service tag added to the courier's `instant_tags`,
/// and the rules it now holds with `config`. A tag already there changes nothing.
pub fn remember_tag(
    text: &str,
    config: &str,
    tag: &str,
    courier: &CourierCode,
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(text, config)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    push_word(classifier(&mut doc, courier), "instant_tags", tag);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The courier's classifier table, added when the courier has none.
pub(super) fn classifier<'a>(doc: &'a mut DocumentMut, code: &CourierCode) -> &'a mut Table {
    let classifiers = doc
        .entry("courier_classifier")
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .expect("the rules loaded it as an array of tables");
    let at = classifiers
        .iter()
        .position(|table| table.get("courier_code").and_then(Item::as_str) == Some(code.as_str()));
    let at = at.unwrap_or_else(|| {
        let mut table = Table::new();
        table.insert("courier_code", toml_edit::value(code.as_str()));
        classifiers.push(table);
        classifiers.len() - 1
    });
    classifiers.get_mut(at).expect("found or pushed above")
}

/// Append `word` to the table's list `key`, creating the list when it is absent.
fn push_word(table: &mut Table, key: &str, word: &str) {
    let list = table
        .entry(key)
        .or_insert_with(|| toml_edit::value(Array::new()))
        .as_array_mut()
        .expect("the rules loaded it as a list of strings");
    if !list.iter().any(|known| known.as_str() == Some(word)) {
        list.push(Value::from(word));
    }
}
