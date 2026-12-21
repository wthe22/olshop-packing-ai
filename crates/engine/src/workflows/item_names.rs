//! The separators of item names (rules-file/config.md, Item names) as Settings shows them, in the
//! words of the file, and as it writes them there.

use std::fmt;
use std::str::FromStr;

use serde::Deserialize;
use toml_edit::{Array, DocumentMut, Value};

use super::edit::set_value;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::names::NameSeparators;

const KEY: &str = "item_name_separators";

/// Why the text typed on Settings is not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeparatorsError {
    /// Not texts in quotes with commas between them.
    NotAList,
    /// One is empty or only spaces.
    Blank,
    File(WorkflowsError),
}

impl fmt::Display for SeparatorsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeparatorsError::NotAList => f.write_str(
                "Not saved: write each separator in quotes, with a comma between them, as \" | \", \" / \".",
            ),
            SeparatorsError::Blank => {
                f.write_str("Not saved: a separator cannot be empty or only spaces.")
            }
            SeparatorsError::File(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for SeparatorsError {}

impl From<WorkflowsError> for SeparatorsError {
    fn from(error: WorkflowsError) -> Self {
        SeparatorsError::File(error)
    }
}

/// The separators as the file lists them, without its brackets: `" | ", " / "`.
pub fn separators_text(separators: &NameSeparators) -> String {
    (separators.texts().iter())
        .map(|text| Value::from(text.as_str()).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The list of a typed text, which is read as TOML between brackets.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Typed {
    list: Vec<String>,
}

/// The config's text with the separators `typed` in the words of [`separators_text`], and the rules
/// it now holds with `parser`. The rest of the file stays as it is.
pub fn write_separators(
    parser: &str,
    text: &str,
    typed: &str,
) -> Result<(String, Workflows), SeparatorsError> {
    let typed: Typed =
        toml::from_str(&format!("list = [{typed}]")).map_err(|_| SeparatorsError::NotAList)?;
    let separators = NameSeparators::new(typed.list).ok_or(SeparatorsError::Blank)?;
    load_workflows(parser, text)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    let list: Array = separators.texts().iter().map(String::as_str).collect();
    set_value(doc.as_table_mut(), KEY, Value::Array(list));
    let written = doc.to_string();
    let workflows = load_workflows(parser, &written)?;
    Ok((written, workflows))
}
