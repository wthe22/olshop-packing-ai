//! The Accounts screen's and the shop prompt's changes written into `config.toml`
//! (rules-file/config.md): the file's accounts replaced, everything else in it kept as it is. An
//! account keeps its table, so a key this version does not know and the owner's comments stay.

use std::str::FromStr;

use toml_edit::{Array, ArrayOfTables, DocumentMut, Item, Table};

use super::edit::{free_positions, kept_tables, set_value};
use super::{Workflows, WorkflowsError, load_workflows};
use crate::accounts::Account;

/// The config's text with its accounts replaced by `accounts`, written before the sort rules, and
/// the rules it now holds with `parser`. The owner's comments on the sort rules stay.
pub fn write_accounts(
    parser: &str,
    text: &str,
    accounts: &[Account],
) -> Result<(String, Workflows), WorkflowsError> {
    load_workflows(parser, text)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    let rules = doc.remove("sort_rules");
    let old: Vec<Table> = doc
        .remove("accounts")
        .as_ref()
        .and_then(Item::as_array_of_tables)
        .map(|tables| tables.iter().cloned().collect())
        .unwrap_or_default();
    if !accounts.is_empty() {
        let names: Vec<&str> = accounts.iter().map(|one| one.name.as_str()).collect();
        let mut written = ArrayOfTables::new();
        for (account, kept) in accounts.iter().zip(kept_tables(&old, "name", &names)) {
            let mut table = kept.unwrap_or_default();
            set_value(&mut table, "name", account.name.as_str().into());
            let shops: Array = account.shops.iter().map(String::as_str).collect();
            set_value(&mut table, "shops", shops.into());
            written.push(table);
        }
        doc.insert("accounts", Item::ArrayOfTables(written));
    }
    if let Some(rules) = rules {
        doc.insert("sort_rules", rules);
    }
    free_positions(&mut doc);
    let written = doc.to_string();
    let workflows = load_workflows(parser, &written)?;
    Ok((written, workflows))
}
