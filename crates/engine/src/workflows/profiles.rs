//! The label profiles the owner adds, changes and deletes (the Parse rules page, the read's
//! tracking-ID question, the logo prompt's *New courier*) written into `parser.toml`: a profile's
//! name, its courier, its logos' descriptions, its tracking-ID rules, its keywords and whether it is
//! on. The file is edited through `toml_edit`, so the owner's comments and every entry the edit does
//! not touch stay as they were; every edit is loaded again before it is returned, so a file that
//! fails a check is never written.

use std::fmt;
use std::str::FromStr;

use toml_edit::{DocumentMut, InlineTable, Item, Table, Value};

use super::couriers::{DEFAULT_PROFILE, tables};
use super::edit::{literal, set_text};
use super::lists::set_list;
use super::parser_file::form_fault;
use super::{Workflows, WorkflowsError, load_workflows};
use crate::ids::CourierCode;

/// A label profile as the owner leaves it. Its logos are those it holds, each with its description;
/// one left out is forgotten, and none is added here (the logo prompt adds them).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileEdit {
    pub name: String,
    pub courier: CourierCode,
    pub logos: Vec<LogoEdit>,
    pub tracking_ids: Vec<TrackingEdit>,
    pub keywords: Vec<String>,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogoEdit {
    pub hash: String,
    pub description: String,
}

/// A tracking-ID rule as typed: an empty caption reads the ID anywhere on the label; a row left
/// empty is not written. `origin`: the rule of the profile as it was that the row shows, none for a
/// new row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackingEdit {
    pub origin: Option<usize>,
    pub caption: String,
    pub pattern: String,
    pub description: String,
}

/// The parser's text with the profile added after the others, and the rules it now holds with
/// `config`.
pub fn add_profile(
    parser: &str,
    config: &str,
    edit: &ProfileEdit,
) -> Result<(String, Workflows), ProfileError> {
    let written = add_profile_to(parser.to_string(), config, edit)?;
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// `parser` with the profile added after the others, checked.
pub(super) fn add_profile_to(
    parser: String,
    config: &str,
    edit: &ProfileEdit,
) -> Result<String, ProfileError> {
    let workflows = load_workflows(&parser, config)?;
    let edit = checked(edit, &workflows, None)?;
    let mut doc = DocumentMut::from_str(&parser).expect("a file the rules loaded from is TOML");
    let mut table = Table::new();
    write(&mut table, &edit);
    tables(&mut doc, "label_profile").push(table);
    Ok(doc.to_string())
}

/// The parser's text with the profile `name` as the owner left it, and the rules it now holds with
/// `config`. A value that does not change keeps its spelling.
pub fn change_profile(
    parser: &str,
    config: &str,
    courier: &CourierCode,
    name: &str,
    edit: &ProfileEdit,
) -> Result<(String, Workflows), ProfileError> {
    let workflows = load_workflows(parser, config)?;
    let Some(own) = workflows.profile(courier, name) else {
        return Err(ProfileError::NoProfile(name.to_string()));
    };
    let edit = checked(edit, &workflows, Some(own))?;
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    write(profile_table(&mut doc, courier, name), &edit);
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// The parser's text without the profile `name`, and the rules it now holds with `config`. Its
/// courier stays, so orders saved with it keep their name.
pub fn delete_profile(
    parser: &str,
    config: &str,
    courier: &CourierCode,
    name: &str,
) -> Result<(String, Workflows), ProfileError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.profile(courier, name).is_none() {
        return Err(ProfileError::NoProfile(name.to_string()));
    }
    let mut doc = DocumentMut::from_str(parser).expect("a file the rules loaded from is TOML");
    tables(&mut doc, "label_profile").retain(|table| !is_profile(table, courier, name));
    let written = doc.to_string();
    let workflows = load_workflows(&written, config)?;
    Ok((written, workflows))
}

/// A read's tracking-ID question: the courier's first profile that is on reads its tracking ID
/// anywhere on the label by `pattern`, in place of the first such rule it has (its captions, the
/// others and its words stay); a courier with no profile on gets one named `DEFAULT_PROFILE`, or
/// `Default 2`, … past the names its profiles that are off have.
pub fn set_tracking_form(
    parser: &str,
    config: &str,
    courier: &CourierCode,
    pattern: &str,
) -> Result<(String, Workflows), ProfileError> {
    let workflows = load_workflows(parser, config)?;
    if workflows.courier(courier).is_none() {
        return Err(ProfileError::NoCourier(courier.as_str().to_string()));
    };
    let rule = TrackingEdit {
        pattern: pattern.to_string(),
        ..TrackingEdit::default()
    };
    let Some(profile) = workflows.profiles_on().find(|p| &p.courier == courier) else {
        let edit = ProfileEdit {
            name: free_default(&workflows, courier),
            courier: courier.clone(),
            logos: Vec::new(),
            tracking_ids: vec![rule],
            keywords: Vec::new(),
            enabled: true,
        };
        return add_profile(parser, config, &edit);
    };
    let mut edit = as_edit(profile);
    match (edit.tracking_ids.iter_mut()).find(|rule| rule.caption.is_empty()) {
        Some(first) => first.pattern = pattern.to_string(),
        None => edit.tracking_ids.insert(0, rule),
    }
    change_profile(parser, config, courier, &profile.name.clone(), &edit)
}

/// `DEFAULT_PROFILE`, or `Default 2`, … : the first name none of the courier's profiles has.
fn free_default(workflows: &Workflows, courier: &CourierCode) -> String {
    let taken = |name: &str| {
        (workflows.profiles.iter())
            .any(|profile| &profile.courier == courier && profile.name.eq_ignore_ascii_case(name))
    };
    (1..)
        .map(|n| match n {
            1 => DEFAULT_PROFILE.to_string(),
            _ => format!("{DEFAULT_PROFILE} {n}"),
        })
        .find(|name| !taken(name))
        .expect("a courier has finitely many profiles")
}

/// A profile as its form shows it.
fn as_edit(profile: &super::Profile) -> ProfileEdit {
    ProfileEdit {
        name: profile.name.clone(),
        courier: profile.courier.clone(),
        logos: (profile.logos.iter())
            .map(|logo| LogoEdit {
                hash: logo.hash.clone(),
                description: logo.description.clone(),
            })
            .collect(),
        tracking_ids: (profile.tracking_ids.iter().enumerate())
            .map(|(at, rule)| TrackingEdit {
                origin: Some(at),
                caption: (rule.caption.as_ref()).map_or_else(String::new, |c| c.words.clone()),
                pattern: rule.form.source.clone(),
                description: rule.description.clone(),
            })
            .collect(),
        keywords: profile.keywords.clone(),
        enabled: profile.enabled,
    }
}

/// Whether the table is the profile `name` of the courier.
pub(super) fn is_profile(table: &Table, courier: &CourierCode, name: &str) -> bool {
    table.get("name").and_then(Item::as_str) == Some(name)
        && table.get("courier_code").and_then(Item::as_str) == Some(courier.as_str())
}

/// The table of the profile `name` of the courier, which the rules loaded from this file.
fn profile_table<'a>(doc: &'a mut DocumentMut, courier: &CourierCode, name: &str) -> &'a mut Table {
    (tables(doc, "label_profile").iter_mut())
        .find(|table| is_profile(table, courier, name))
        .expect("the rules loaded the profile from this file")
}

/// The profile's keys as edited, in the order a new profile is written; a list left empty and
/// `enabled` when it is on are taken out. A logo or a rule the profile held is written into its old
/// entry, so the keys a newer copy wrote that this one does not know stay.
fn write(table: &mut Table, edit: &ProfileEdit) {
    set_text(table, "name", &edit.name);
    set_text(table, "courier_code", edit.courier.as_str());
    let old = |key: &str| -> Vec<Value> {
        (table.get(key).and_then(Item::as_array))
            .map(|old| old.iter().cloned().collect())
            .unwrap_or_default()
    };
    let (old_logos, old_rules) = (old("logos"), old("tracking_id"));
    let logos = (edit.logos.iter())
        .map(|logo| {
            let was = old_logos
                .iter()
                .find(|was| text_of(was, "hash") == Some(&logo.hash));
            let mut entry = inline_of(was);
            put(&mut entry, "hash", Some(Value::from(logo.hash.as_str())));
            put(&mut entry, "description", described(&logo.description));
            spaced(entry)
        })
        .collect();
    let rules = (edit.tracking_ids.iter())
        .map(|rule| {
            let mut entry = inline_of(rule.origin.and_then(|at| old_rules.get(at)));
            let caption = (!rule.caption.is_empty()).then(|| Value::from(rule.caption.as_str()));
            put(&mut entry, "caption", caption);
            put(&mut entry, "pattern", Some(literal(&rule.pattern)));
            put(&mut entry, "description", described(&rule.description));
            spaced(entry)
        })
        .collect();
    let words = (edit.keywords.iter())
        .map(|word| Value::from(word.as_str()))
        .collect();
    for (key, values) in [
        ("logos", logos),
        ("tracking_id", rules),
        ("keywords", words),
    ] {
        match values {
            values if Vec::is_empty(&values) => drop(table.remove(key)),
            values => set_list(table, key, values),
        }
    }
    match edit.enabled {
        true => drop(table.remove("enabled")),
        false => drop(table.insert("enabled", toml_edit::value(false))),
    }
}

/// `{ key = value, … }` spaced evenly, however a key added or taken out left it; an entry that did
/// not change is written as it was spelled (`set_list`).
fn spaced(mut entry: InlineTable) -> Value {
    entry.fmt();
    Value::InlineTable(entry)
}

/// The old entry's table to write into, or a new one.
fn inline_of(was: Option<&Value>) -> InlineTable {
    was.and_then(Value::as_inline_table)
        .cloned()
        .unwrap_or_default()
}

/// The text of the key `key` of an inline table.
fn text_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.as_inline_table()?.get(key)?.as_str()
}

/// A description, none when empty.
fn described(description: &str) -> Option<Value> {
    (!description.is_empty()).then(|| Value::from(description))
}

/// Set `key` to `value`, or take it out for none; a value that does not change keeps its spelling.
fn put(table: &mut InlineTable, key: &str, value: Option<Value>) {
    match value {
        None => drop(table.remove(key)),
        Some(value) if table.get(key).and_then(Value::as_str) == value.as_str() => {}
        Some(value) => drop(table.insert(key, value)),
    }
}

/// The edit trimmed, empty rows and words left out, once its name is free, its courier is one, its
/// patterns are regexes, each caption has a pattern and each logo is one the profile holds. `own`
/// is the profile being changed, whose own name is free.
fn checked(
    edit: &ProfileEdit,
    workflows: &Workflows,
    own: Option<&super::Profile>,
) -> Result<ProfileEdit, ProfileError> {
    let name = edit.name.trim();
    if name.is_empty() {
        return Err(ProfileError::NoName);
    }
    let taken = (workflows.profiles.iter()).any(|profile| {
        profile.courier == edit.courier
            && own.is_none_or(|own| !(own.courier == profile.courier && own.name == profile.name))
            && profile.name.eq_ignore_ascii_case(name)
    });
    if taken {
        return Err(ProfileError::NameTaken(name.to_string()));
    }
    if workflows.courier(&edit.courier).is_none() {
        return Err(ProfileError::NoCourier(edit.courier.as_str().to_string()));
    }
    let mut tracking_ids = Vec::new();
    for rule in &edit.tracking_ids {
        let (caption, pattern) = (rule.caption.trim(), rule.pattern.trim());
        if pattern.is_empty() {
            match caption.is_empty() {
                true => continue,
                false => return Err(ProfileError::NoPattern(caption.to_string())),
            }
        }
        if let Some(fault) = form_fault(pattern) {
            return Err(ProfileError::BadForm(pattern.to_string(), fault));
        }
        tracking_ids.push(TrackingEdit {
            origin: rule.origin,
            caption: caption.to_string(),
            pattern: pattern.to_string(),
            description: rule.description.trim().to_string(),
        });
    }
    let held = |hash: &str| own.is_some_and(|own| own.logos.iter().any(|logo| logo.hash == hash));
    let mut logos = Vec::new();
    for logo in &edit.logos {
        if !held(&logo.hash) {
            return Err(ProfileError::NoLogo(logo.hash.clone()));
        }
        logos.push(LogoEdit {
            hash: logo.hash.clone(),
            description: logo.description.trim().to_string(),
        });
    }
    Ok(ProfileEdit {
        name: name.to_string(),
        courier: edit.courier.clone(),
        logos,
        tracking_ids,
        keywords: (edit.keywords.iter())
            .map(|word| word.trim())
            .filter(|word| !word.is_empty())
            .map(str::to_string)
            .collect(),
        enabled: edit.enabled,
    })
}

/// Why a profile was not added, changed or deleted; the file is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// The file, as edited, fails a check.
    Check(WorkflowsError),
    NoName,
    NameTaken(String),
    NoProfile(String),
    NoCourier(String),
    /// The pattern, and why it cannot be one: not a regex, or it fits an empty text.
    BadForm(String, String),
    /// A caption to read after, with no pattern.
    NoPattern(String),
    /// A logo the profile does not hold.
    NoLogo(String),
}

impl From<WorkflowsError> for ProfileError {
    fn from(error: WorkflowsError) -> Self {
        ProfileError::Check(error)
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::Check(error) => error.fmt(f),
            ProfileError::NoName => f.write_str("Type the profile's name."),
            ProfileError::NameTaken(name) => write!(f, "There is already a profile {name:?}."),
            ProfileError::NoProfile(name) => write!(f, "There is no profile {name:?}."),
            ProfileError::NoCourier(code) => write!(f, "There is no courier {code:?}."),
            ProfileError::BadForm(pattern, why) => write!(f, "The tracking ID {pattern} {why}."),
            ProfileError::NoPattern(caption) => {
                write!(f, "Type the tracking ID's pattern after {caption}.")
            }
            ProfileError::NoLogo(hash) => write!(f, "The profile has no logo {hash}."),
        }
    }
}

impl std::error::Error for ProfileError {}
