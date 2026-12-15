//! The Order ID forms the owner adds (a read's Order ID question) written into `parser.toml`, after
//! the forms already there. The file is edited through `toml_edit`, so the owner's comments stay,
//! and the edit is loaded again before it is returned, so a file that fails a check is never
//! written.

use std::fmt;
use std::str::FromStr;

use regex::Regex;
use toml_edit::{Array, DocumentMut, Item, Table};

use super::couriers::plain_error;
use super::edit::literal;
use super::{Workflows, WorkflowsError, load_workflows};

/// The parser's text with the Order ID form `form` added, and the rules it now holds with `config`.
pub fn add_order_id_form(
    parser: &str,
    config: &str,
    form: &str,
) -> Result<(String, Workflows), FormError> {
    let form = form.trim();
    if form.is_empty() {
        return Err(FormError::Empty);
    }
    if let Err(error) = Regex::new(&format!("^(?:{form})$")) {
        return Err(FormError::NotRegex(plain_error(&error)));
    }
    let workflows = load_workflows(parser, config)?;
    if workflows
        .order_id_forms
        .iter()
        .any(|known| known.source == form)
    {
        return Err(FormError::Known);
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let table = doc
        .entry("order_id")
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_mut()
        .expect("the rules loaded it as a table");
    let forms = table
        .entry("forms")
        .or_insert_with(|| Item::Value(Array::new().into()))
        .as_array_mut()
        .expect("the rules loaded it as a list");
    forms.push(literal(form));
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// Why a form was not added; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    Empty,
    /// The form is not a regex, and why.
    NotRegex(String),
    /// The file already holds this form.
    Known,
}

impl From<WorkflowsError> for FormError {
    fn from(error: WorkflowsError) -> Self {
        FormError::Check(error)
    }
}

impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormError::Check(error) => error.fmt(f),
            FormError::Empty => f.write_str("Type the form."),
            FormError::NotRegex(why) => write!(f, "The form is not a regex: {why}."),
            FormError::Known => f.write_str("parser.toml already has this form."),
        }
    }
}

impl std::error::Error for FormError {}
