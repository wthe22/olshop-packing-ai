//! The logo prompt's answers written into `parser.toml` (courier.md): a logo the owner names goes
//! into that label profile's `logos`, an image answered *Not a courier* into `not_courier`. The
//! file is edited through `toml_edit`, so the owner's comments and every entry the answer does not
//! touch stay as they were.

use std::str::FromStr;

use toml_edit::{DocumentMut, InlineTable, Item, Table, Value};

use super::couriers::tables;
use super::lists::set_list;
use super::profiles::is_profile;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// What the owner said a header image is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogoIs {
    /// A logo of the label profile of this name of this courier.
    Profile {
        courier: CourierCode,
        name: String,
    },
    NotCourier,
}

/// The parser's text with the image's byte hash remembered, and the rules it now holds with
/// `config`. A hash already in the list changes nothing; a profile that does not exist is an error
/// of the file as loaded again.
pub fn remember_logo(
    text: &str,
    config: &str,
    hash: &str,
    logo: &LogoIs,
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(text, config)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    match logo {
        LogoIs::Profile { courier, name } => {
            let profile = (tables(&mut doc, "label_profile").iter_mut())
                .find(|table| is_profile(table, courier, name));
            match profile {
                Some(table) => push_logo(table, hash),
                None => return Err(no_profile(courier, name)),
            }
        }
        LogoIs::NotCourier => {
            let table = doc
                .entry("not_courier")
                .or_insert_with(|| Item::Table(Table::new()))
                .as_table_mut()
                .expect("the rules loaded it as a table");
            push_logo(table, hash);
        }
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text without the images answered *Not a courier*, so the next read asks about
/// them again, and the rules it now holds with `config`.
pub fn forget_not_couriers(
    text: &str,
    config: &str,
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(text, config)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    if let Some(table) = doc.get_mut("not_courier").and_then(Item::as_table_mut) {
        table.remove("logos");
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// Append `{ hash = "…" }` to the table's `logos`, unless it holds the hash.
fn push_logo(table: &mut Table, hash: &str) {
    let mut logos: Vec<Value> = (table.get("logos").and_then(Item::as_array))
        .map(|old| old.iter().cloned().collect())
        .unwrap_or_default();
    let held = |logo: &Value| {
        (logo.as_inline_table()).and_then(|logo| logo.get("hash")?.as_str()) == Some(hash)
    };
    if logos.iter().any(held) {
        return;
    }
    let mut logo = InlineTable::new();
    logo.insert("hash", hash.into());
    logos.push(Value::InlineTable(logo));
    set_list(table, "logos", logos);
}

/// A label profile the answer names that the file does not hold.
fn no_profile(courier: &CourierCode, name: &str) -> WorkflowsError {
    WorkflowsError {
        file: super::PARSER_FILE,
        line: 0,
        col: 0,
        message: format!(
            "there is no label profile {name:?} of courier {:?}",
            courier.as_str()
        ),
    }
}
