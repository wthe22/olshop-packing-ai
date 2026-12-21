//! The separators of item names (rules-file/config.md, Item names) as the Parse rules page writes
//! them into the file.

use std::fmt;
use std::str::FromStr;

use toml_edit::{Array, DocumentMut, Value};

use super::edit::set_value;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::names::NameSeparators;

const KEY: &str = "item_name_separators";

/// Why the separators typed are not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeparatorsError {
    /// One is empty or only spaces.
    Blank,
    File(WorkflowsError),
}

impl fmt::Display for SeparatorsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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

/// The config's text with these separators, and the rules it now holds with `parser`. The rest of the file stays as it is.
pub fn write_separators(
    parser: &str,
    text: &str,
    separators: Vec<String>,
) -> Result<(String, Workflows), SeparatorsError> {
    let separators = NameSeparators::new(separators).ok_or(SeparatorsError::Blank)?;
    load_workflows(parser, text)?;
    let mut doc = DocumentMut::from_str(text).expect("a file the rules loaded from is TOML");
    let list: Array = separators.texts().iter().map(String::as_str).collect();
    set_value(doc.as_table_mut(), KEY, Value::Array(list));
    let written = doc.to_string();
    let workflows = load_workflows(parser, &written)?;
    Ok((written, workflows))
}
