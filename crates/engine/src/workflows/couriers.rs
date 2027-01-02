//! The couriers the owner adds, renames and deletes (the logo prompt's *New courier*, the Parse rules
//! page) written into `parser.toml`. A courier is its ID (`code`) and the name orders show; its label profiles
//! name it on a label (`profiles.rs`). The file is edited through `toml_edit`, so the owner's comments
//! and every entry the edit does not touch stay as they were; every edit is loaded again before it
//! is returned, so a file that fails a check is never written.

use std::fmt;
use std::str::FromStr;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table};

use super::config_file::couriers_compared;
use super::edit::set_text;
use super::profiles::{ProfileEdit, TrackingEdit, add_profile_to};
use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// The name of the label profile a new courier gets.
pub const DEFAULT_PROFILE: &str = "Default";

/// A courier as a *New courier* form makes it: its ID, which saved orders and sort rules name it by
/// and which never changes, its name, and the pattern its tracking ID fits. A read's question gives
/// the pattern, and a label profile named `DEFAULT_PROFILE` reading it comes with the courier; the
/// Parse rules page gives none, and the courier comes alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewCourier {
    pub code: CourierCode,
    pub name: String,
    pub tracking_id: Option<String>,
}

/// The parser's text with the courier added after the others, with a label profile named
/// `DEFAULT_PROFILE` when a tracking ID's pattern came with it, and the rules it now holds with
/// `config`.
pub fn add_courier(
    parser: &str,
    config: &str,
    edit: &NewCourier,
) -> Result<(String, Workflows), CourierError> {
    let workflows = load_workflows(parser, config)?;
    let name = free_name(&edit.name, &workflows, None)?;
    let code = free_code(&edit.code, &workflows)?;
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let mut table = Table::new();
    table.insert("code", toml_edit::value(code.as_str()));
    table.insert("name", toml_edit::value(name.as_str()));
    tables(&mut doc, "couriers").push(table);
    let mut written = doc.to_string();
    if let Some(pattern) = &edit.tracking_id {
        let profile = ProfileEdit {
            name: DEFAULT_PROFILE.to_string(),
            courier: code,
            logos: Vec::new(),
            tracking_ids: vec![TrackingEdit {
                pattern: pattern.clone(),
                ..TrackingEdit::default()
            }],
            keywords: Vec::new(),
            enabled: true,
        };
        written = add_profile_to(written, config, &profile)?;
    }
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text with the courier `code` named `name`, and the rules it now holds with
/// `config`; its code stays, so saved orders and sort rules keep it.
pub fn rename_courier(
    parser: &str,
    config: &str,
    code: &CourierCode,
    name: &str,
) -> Result<(String, Workflows), CourierError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.courier(code).is_none() {
        return Err(CourierError::NoCourier(code.as_str().to_string()));
    }
    let name = free_name(name, &workflows, Some(code))?;
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    let courier = (tables(&mut doc, "couriers").iter_mut())
        .find(|table| table.get("code").and_then(Item::as_str) == Some(code.as_str()))
        .expect("the rules loaded the courier from this file");
    set_text(courier, "name", &name);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text without the courier `code` and the label profiles that name it, and the rules
/// it now holds with `config`. Refused while a sort rule picks it; orders saved with it keep its
/// code.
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
    let other =
        |key| move |table: &Table| table.get(key).and_then(Item::as_str) != Some(code.as_str());
    tables(&mut doc, "couriers").retain(other("code"));
    tables(&mut doc, "label_profile").retain(other("courier_code"));
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The first sort rule with a filter that compares the courier's code (`courier ==`, `courier !=`).
pub fn rule_picking<'a>(workflows: &'a Workflows, code: &CourierCode) -> Option<&'a str> {
    workflows
        .sort_rules
        .iter()
        .find(|rule| {
            rule.groups
                .iter()
                .filter_map(|group| group.filter.as_ref())
                .any(|filter| {
                    couriers_compared(&filter.condition)
                        .iter()
                        .any(|value| value.eq_ignore_ascii_case(code.as_str()))
                })
        })
        .map(|rule| rule.name.as_str())
}

/// The array of tables `key`, added when the file has none.
pub(super) fn tables<'a>(doc: &'a mut DocumentMut, key: &str) -> &'a mut ArrayOfTables {
    doc.entry(key)
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .expect("the rules loaded it as an array of tables")
}

/// The name trimmed, once no other courier has it. `own` is the courier being renamed, whose own
/// name is free.
fn free_name(
    name: &str,
    workflows: &Workflows,
    own: Option<&CourierCode>,
) -> Result<String, CourierError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CourierError::NoName);
    }
    let taken = workflows.couriers.iter().any(|courier| {
        Some(&courier.code) != own && courier.name.trim().eq_ignore_ascii_case(name)
    });
    if taken {
        return Err(CourierError::NameTaken(name.to_string()));
    }
    Ok(name.to_string())
}

/// The ID trimmed, once it is one the file can hold and no other courier has it.
fn free_code(code: &CourierCode, workflows: &Workflows) -> Result<CourierCode, CourierError> {
    let code = code.as_str().trim();
    if code.is_empty() {
        return Err(CourierError::NoCode);
    }
    if !code_fits(code) {
        return Err(CourierError::BadCode(code.to_string()));
    }
    if workflows.courier(&CourierCode::new(code)).is_some() {
        return Err(CourierError::CodeTaken(code.to_string()));
    }
    Ok(CourierCode::new(code))
}

/// Whether `code` is a courier ID the file can hold: lower-case letters, digits and `-`.
pub(super) fn code_fits(code: &str) -> bool {
    !code.is_empty()
        && code
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The regex crate's message without the pattern and caret lines it draws above it, and without a full
/// stop at its end.
pub(super) fn plain_error(error: &regex::Error) -> String {
    let text = error.to_string();
    text.lines()
        .find_map(|line| line.strip_prefix("error: "))
        .unwrap_or(&text)
        .trim_end_matches('.')
        .to_string()
}

/// Why a courier was not added, renamed or deleted; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CourierError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    NoName,
    /// A courier already has the name.
    NameTaken(String),
    NoCode,
    /// An ID with a character the file does not take.
    BadCode(String),
    /// A courier already has the ID.
    CodeTaken(String),
    NoCourier(String),
    /// Why the tracking ID's pattern cannot be one.
    Profile(String),
    /// The sort rule that picks the courier, so it cannot be deleted.
    Picked(String),
}

impl From<WorkflowsError> for CourierError {
    fn from(error: WorkflowsError) -> Self {
        CourierError::Check(error)
    }
}

impl From<super::profiles::ProfileError> for CourierError {
    fn from(error: super::profiles::ProfileError) -> Self {
        match error {
            super::profiles::ProfileError::Check(error) => CourierError::Check(error),
            error => CourierError::Profile(error.to_string()),
        }
    }
}

impl fmt::Display for CourierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CourierError::Check(error) => error.fmt(f),
            CourierError::NoName => f.write_str("Type the courier's name."),
            CourierError::NameTaken(name) => write!(f, "There is already a courier {name:?}."),
            CourierError::NoCode => f.write_str("Type the courier's ID."),
            CourierError::BadCode(code) => write!(
                f,
                "The Courier ID {code:?} may have only small letters, numbers and -."
            ),
            CourierError::CodeTaken(code) => {
                write!(f, "Another courier has the ID {code:?}.")
            }
            CourierError::NoCourier(code) => {
                write!(f, "The courier {code:?} is no longer in Parse rules.")
            }
            CourierError::Profile(why) => f.write_str(why),
            CourierError::Picked(rule) => write!(
                f,
                "The sort rule {rule} uses this courier. Remove the courier from that rule first."
            ),
        }
    }
}

impl std::error::Error for CourierError {}
