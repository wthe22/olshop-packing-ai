//! The couriers the owner makes, changes and deletes (the logo prompt's *New courier*, the Parse
//! rules page) written into `parser.toml`: a courier's name, its tracking-ID form, the caption it
//! is read after, the words it prints, and its logos forgotten. The file is
//! edited through `toml_edit`, so the owner's comments and every entry the edit does not touch stay
//! as they were; every edit is loaded again before it is returned, so a file that fails a check is
//! never written.

use std::fmt;
use std::str::FromStr;

use regex::Regex;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, Value};

use super::config_file::courier_equals;
use super::edit::{literal, set_text, set_value};
use super::lists::set_list;
use super::remember::classifier;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// A courier as the owner writes it: its name; its tracking-ID form, a regex a label's token must
/// match fully, none for a courier no label names by an ID; the caption that form is read after,
/// none for anywhere on the label; and the words the label prints that name it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CourierEdit {
    pub name: String,
    pub tracking_id: Option<String>,
    pub tracking_caption: Option<String>,
    pub text: Vec<String>,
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
    set_clues(&mut doc, &code, &edit);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows, code))
}

/// The parser's text with the courier `code` renamed and its form, caption and words set (none:
/// taken out), and the rules it now holds with `config`. A value that does not change keeps its
/// spelling; its code and logos stay.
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
    set_clues(&mut doc, code, &edit);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text with the logos and shapes of the courier `code` taken out, so the next read
/// asks about them again, and the rules it now holds with `config`.
pub fn forget_logos(
    parser: &str,
    config: &str,
    code: &CourierCode,
) -> Result<(String, Workflows), CourierError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.courier(code).is_none() {
        return Err(CourierError::NoCourier(code.as_str().to_string()));
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    if let Some(table) = own_classifier(&mut doc, code) {
        table.remove("logos");
        table.remove("shapes");
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text without the courier `code` and its classifier, and the rules it now holds
/// with `config`. Refused while a sort rule picks it; orders saved with it keep its code.
pub fn delete_courier(
    parser: &str,
    config: &str,
    code: &CourierCode,
) -> Result<(String, Workflows), CourierError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.courier(code).is_none() {
        return Err(CourierError::NoCourier(code.as_str().to_string()));
    }
    if let Some(rule) = rule_picking(&workflows, code) {
        return Err(CourierError::Picked(rule.to_string()));
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    for (key, field) in [("couriers", "code"), ("courier_classifier", "courier_code")] {
        if let Some(tables) = doc.get_mut(key).and_then(Item::as_array_of_tables_mut) {
            tables.retain(|table| table.get(field).and_then(Item::as_str) != Some(code.as_str()));
        }
    }
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The first sort rule with a filter that picks the courier by its code (`courier equals`).
pub fn rule_picking<'a>(workflows: &'a Workflows, code: &CourierCode) -> Option<&'a str> {
    workflows
        .sort_rules
        .iter()
        .find(|rule| {
            rule.groups
                .iter()
                .filter_map(|group| group.filter.as_ref())
                .any(|filter| {
                    courier_equals(&filter.condition)
                        .iter()
                        .any(|value| value.trim().eq_ignore_ascii_case(code.as_str()))
                })
        })
        .map(|rule| rule.name.as_str())
}

/// The courier's clues as edited. A classifier is made only for a clue; an existing one loses the
/// clues the edit leaves out, and keeps its logos.
fn set_clues(doc: &mut DocumentMut, code: &CourierCode, edit: &CourierEdit) {
    let any =
        edit.tracking_id.is_some() || edit.tracking_caption.is_some() || !edit.text.is_empty();
    let table = match any {
        true => classifier(doc, code),
        false => match own_classifier(doc, code) {
            Some(table) => table,
            None => return,
        },
    };
    match &edit.tracking_caption {
        Some(caption) => set_text(table, "tracking_caption", caption),
        None => drop(table.remove("tracking_caption")),
    }
    match &edit.tracking_id {
        Some(form) if table.get("tracking_id").and_then(Item::as_str) != Some(form) => {
            set_value(table, "tracking_id", literal(form));
        }
        Some(_) => {}
        None => drop(table.remove("tracking_id")),
    }
    match edit.text.is_empty() {
        true => drop(table.remove("text")),
        false => {
            let words = edit
                .text
                .iter()
                .map(|word| Value::from(word.as_str()))
                .collect();
            set_list(table, "text", words);
        }
    }
}

/// The courier's classifier, when it has one.
fn own_classifier<'a>(doc: &'a mut DocumentMut, code: &CourierCode) -> Option<&'a mut Table> {
    doc.get_mut("courier_classifier")
        .and_then(Item::as_array_of_tables_mut)
        .and_then(|classifiers| {
            classifiers.iter_mut().find(|table| {
                table.get("courier_code").and_then(Item::as_str) == Some(code.as_str())
            })
        })
}

/// The edit trimmed, an empty form or caption as none and empty words left out, once its name is
/// free, its form is a regex and a caption has a form. `own` is the courier being changed, whose
/// own name is free.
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
    let caption = edit
        .tracking_caption
        .as_deref()
        .map(str::trim)
        .filter(|caption| !caption.is_empty());
    if caption.is_some() && form.is_none() {
        return Err(CourierError::CaptionWithoutForm);
    }
    Ok(CourierEdit {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
        tracking_caption: caption.map(str::to_string),
        text: edit
            .text
            .iter()
            .map(|word| word.trim())
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect(),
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
    /// A caption to read after, with no tracking-ID form.
    CaptionWithoutForm,
    /// The sort rule that picks the courier, so it cannot be deleted.
    Picked(String),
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
            CourierError::CaptionWithoutForm => f.write_str("Read after needs a tracking ID."),
            CourierError::Picked(rule) => write!(f, "Sort rule {rule} picks it."),
        }
    }
}

impl std::error::Error for CourierError {}
