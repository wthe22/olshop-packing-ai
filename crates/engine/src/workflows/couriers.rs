//! The couriers the owner makes and changes (the logo prompt's *New courier*, the Couriers group of
//! Settings) written into `parser.toml`: a courier's name and its tracking-ID form. The file is
//! edited through `toml_edit`, so the owner's comments and every entry the edit does not touch stay
//! as they were; every edit is loaded again before it is returned, so a file that fails a check is
//! never written.

use std::fmt;
use std::str::FromStr;

use regex::Regex;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table};

use super::edit::{literal, set_text, set_value};
use super::remember::classifier;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// A courier as the owner writes it: its name, and its tracking-ID form, a regex a label's token
/// must match fully; none for a courier only an instant label's tag names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CourierEdit {
    pub name: String,
    pub tracking_id: Option<String>,
}

/// The parser's text with the courier added after the others, the rules it now holds with
/// `config`, and the code it was given: made from its name, unique in the file.
pub fn add_courier(
    parser: &str,
    config: &str,
    edit: &CourierEdit,
) -> Result<(String, Workflows, CourierCode), CourierError> {
    let workflows = load_workflows(parser, config)?;
    let edit = checked(edit, &workflows, None)?;
    let code = new_code(&edit.name, &workflows);
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let mut table = Table::new();
    table.insert("code", toml_edit::value(code.as_str()));
    table.insert("name", toml_edit::value(edit.name.as_str()));
    doc.entry("couriers")
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .expect("the rules loaded it as an array of tables")
        .push(table);
    if let Some(form) = &edit.tracking_id {
        set_value(classifier(&mut doc, &code), "tracking_id", literal(form));
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows, code))
}

/// The parser's text with the courier `code` renamed and its tracking-ID form set (none: taken
/// out), and the rules it now holds with `config`. A value that does not change keeps its spelling.
pub fn change_courier(
    parser: &str,
    config: &str,
    code: &CourierCode,
    edit: &CourierEdit,
) -> Result<(String, Workflows), CourierError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.courier(code).is_none() {
        return Err(CourierError::NoCourier(code.as_str().to_string()));
    }
    let edit = checked(edit, &workflows, Some(code))?;
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let courier = doc
        .get_mut("couriers")
        .and_then(Item::as_array_of_tables_mut)
        .and_then(|couriers| {
            couriers
                .iter_mut()
                .find(|table| table.get("code").and_then(Item::as_str) == Some(code.as_str()))
        })
        .expect("the rules loaded the courier from this file");
    set_text(courier, "name", &edit.name);
    set_form(&mut doc, code, edit.tracking_id.as_deref());
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// A classifier is made only for a form; with none, an existing classifier loses its form.
fn set_form(doc: &mut DocumentMut, code: &CourierCode, form: Option<&str>) {
    match form {
        Some(form) => {
            let table = classifier(doc, code);
            if table.get("tracking_id").and_then(Item::as_str) != Some(form) {
                set_value(table, "tracking_id", literal(form));
            }
        }
        None => {
            let table = doc
                .get_mut("courier_classifier")
                .and_then(Item::as_array_of_tables_mut)
                .and_then(|classifiers| {
                    classifiers.iter_mut().find(|table| {
                        table.get("courier_code").and_then(Item::as_str) == Some(code.as_str())
                    })
                });
            if let Some(table) = table {
                table.remove("tracking_id");
            }
        }
    }
}

/// The edit trimmed, an empty form as none, once its name is free and its form is a regex.
/// `own` is the courier being changed, whose own name is free.
fn checked(
    edit: &CourierEdit,
    workflows: &Workflows,
    own: Option<&CourierCode>,
) -> Result<CourierEdit, CourierError> {
    let name = edit.name.trim();
    if name.is_empty() {
        return Err(CourierError::NoName);
    }
    let taken = workflows.couriers.iter().any(|courier| {
        Some(&courier.code) != own && courier.name.trim().eq_ignore_ascii_case(name)
    });
    if taken {
        return Err(CourierError::NameTaken(name.to_string()));
    }
    let form = edit
        .tracking_id
        .as_deref()
        .map(str::trim)
        .filter(|form| !form.is_empty());
    if let Some(form) = form
        && let Err(error) = Regex::new(&format!("^(?:{form})$"))
    {
        return Err(CourierError::NotRegex(plain_error(&error)));
    }
    Ok(CourierEdit {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    })
}

/// The regex crate's message without the pattern and caret lines it draws above it.
pub(super) fn plain_error(error: &regex::Error) -> String {
    let text = error.to_string();
    text.lines()
        .find_map(|line| line.strip_prefix("error: "))
        .unwrap_or(&text)
        .to_string()
}

/// The name in lower-case letters and digits, any other run of characters a `-`; `-2`, `-3`, …
/// added when another courier has it.
fn new_code(name: &str, workflows: &Workflows) -> CourierCode {
    let mut base = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            base.push(c.to_ascii_lowercase());
        } else if !base.is_empty() && !base.ends_with('-') {
            base.push('-');
        }
    }
    let base = match base.trim_end_matches('-') {
        "" => "courier",
        base => base,
    };
    let taken = |code: &str| {
        workflows
            .couriers
            .iter()
            .any(|courier| courier.code.as_str() == code)
    };
    if !taken(base) {
        return CourierCode::new(base);
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|code| !taken(code))
        .map(|code| CourierCode::new(&code))
        .expect("a free number is found")
}

/// Why a courier was not added or changed; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CourierError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    NoName,
    NameTaken(String),
    NoCourier(String),
    /// The tracking-ID form is not a regex, and why.
    NotRegex(String),
}

impl From<WorkflowsError> for CourierError {
    fn from(error: WorkflowsError) -> Self {
        CourierError::Check(error)
    }
}

impl fmt::Display for CourierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CourierError::Check(error) => error.fmt(f),
            CourierError::NoName => f.write_str("Type the courier's name."),
            CourierError::NameTaken(name) => write!(f, "There is already a courier {name:?}."),
            CourierError::NoCourier(code) => write!(f, "There is no courier {code:?}."),
            CourierError::NotRegex(why) => write!(f, "The tracking ID is not a regex: {why}."),
        }
    }
}

impl std::error::Error for CourierError {}
