//! The Order ID patterns the owner adds (a read's Order ID question) written into `parser.toml`, as
//! an `[[order_id]]` without a caption after the last one already there, before those read after a
//! caption. The file is edited through `toml_edit`, so the owner's comments stay, and the edit is
//! loaded again before it is returned, so a file that fails a check is never written.

use std::fmt;
use std::str::FromStr;

use toml_edit::{DocumentMut, Item, Table};

use super::edit::literal;
use super::lists::{old_tables, set_tables};
use super::parser_file::form_fault;
use super::{Workflows, WorkflowsError, load_workflows};

/// The parser's text with the Order ID pattern `form` added, and the rules it now holds with
/// `config`.
pub fn add_order_id_form(
    parser: &str,
    config: &str,
    form: &str,
) -> Result<(String, Workflows), FormError> {
    let form = form.trim();
    if form.is_empty() {
        return Err(FormError::Empty);
    }
    if let Some(fault) = form_fault(form) {
        return Err(FormError::BadForm(fault));
    }
    let workflows = load_workflows(parser, config)?;
    let anywhere = |rule: &super::IdRule| rule.caption.is_none();
    if (workflows.order_ids.iter()).any(|known| anywhere(known) && known.form.source == form) {
        return Err(FormError::Known);
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let mut tables: Vec<(Option<usize>, Table)> = (old_tables(&doc, "order_id").into_iter())
        .enumerate()
        .map(|(at, table)| (Some(at), table))
        .collect();
    let at = (workflows.order_ids.iter())
        .rposition(anywhere)
        .map_or(0, |last| last + 1);
    let mut table = Table::new();
    table.insert("pattern", Item::Value(literal(form)));
    tables.insert(at, (None, table));
    set_tables(&mut doc, "order_id", tables);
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
    /// Why the form cannot be one: not a regex, or it fits an empty text.
    BadForm(String),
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
            FormError::BadForm(why) => write!(f, "The form {why}."),
            FormError::Known => f.write_str("parser.toml already has this form."),
        }
    }
}

impl std::error::Error for FormError {}
