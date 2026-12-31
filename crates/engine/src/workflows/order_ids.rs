//! The Order ID patterns the owner adds (a read's Order ID question) written into `parser.toml`, as
//! an `[[order_id]]`: one without a caption after the last one already there, before those read
//! after a caption; one with a caption last. The file is edited through `toml_edit`, so the owner's comments stay, and the edit is
//! loaded again before it is returned, so a file that fails a check is never written.

use std::fmt;
use std::str::FromStr;

use toml_edit::{DocumentMut, Item, Table};

use super::edit::{literal, same_caption};
use super::lists::{old_tables, set_tables};
use super::parser_file::form_fault;
use super::{Workflows, WorkflowsError, load_workflows};

/// The parser's text with the Order ID pattern `form` added, read after `caption` (anywhere when it
/// is empty), and the rules it now holds with `config`.
pub fn add_order_id_form(
    parser: &str,
    config: &str,
    caption: &str,
    form: &str,
) -> Result<(String, Workflows), FormError> {
    let caption = caption.trim();
    let form = form.trim();
    if form.is_empty() {
        return Err(FormError::Empty);
    }
    if let Some(fault) = form_fault(form) {
        return Err(FormError::BadForm(form.to_string(), fault.to_string()));
    }
    let workflows = load_workflows(parser, config)?;
    let anywhere = |rule: &super::IdRule| rule.caption.is_none();
    let known = |rule: &super::IdRule| {
        let after = (rule.caption.as_ref()).map_or("", |c| c.words.as_str());
        same_caption(after, caption) && rule.form.source == form
    };
    if workflows.order_ids.iter().any(known) {
        return Err(FormError::Known);
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let mut tables: Vec<(Option<usize>, Table)> = (old_tables(&doc, "order_id").into_iter())
        .enumerate()
        .map(|(at, table)| (Some(at), table))
        .collect();
    let at = match caption.is_empty() {
        true => (workflows.order_ids.iter())
            .rposition(anywhere)
            .map_or(0, |last| last + 1),
        false => tables.len(),
    };
    let mut table = Table::new();
    if !caption.is_empty() {
        table.insert("caption", Item::Value(caption.into()));
    }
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
    /// The pattern, and why it cannot be one: not a regex, or it fits an empty text.
    BadForm(String, String),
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
            FormError::Empty => f.write_str("Type the pattern."),
            FormError::BadForm(form, why) => write!(f, "The pattern {form} {why}."),
            FormError::Known => f.write_str("Parse rules already have this pattern."),
        }
    }
}

impl std::error::Error for FormError {}
