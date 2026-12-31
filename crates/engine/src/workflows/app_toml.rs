//! `app.toml` in the data folder (data/README.md): what the app itself keeps about the data, apart
//! from the owner's rules: the days after which old output PDFs are deleted, and the reminders. A
//! change keeps everything else in the file, the owner's comments and unknown keys too.

use std::str::FromStr;

use jiff::civil::Date;
use serde::Deserialize;
use toml::Spanned;
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table};

use super::WorkflowsError;
use super::edit::{kept_tables, set_value};
use super::load::{File, newer_than};
use crate::ids::OrderId;
use crate::record::Datetime;
use crate::reminders::Reminder;
use crate::schema::{Schema, SchemaFit};
use crate::unknown::{UnknownKey, unknown_toml_keys};

pub const APP_TOML: &str = "app.toml";

/// The schema of `app.toml`: 1.0 since v0.11.0-alpha.10.
pub const APP_TOML_SCHEMA: Schema = Schema::new(1, 0);

const DAYS: &str = "delete_output_pdfs_after_days";
const REMINDERS: &str = "reminders";

/// What `app.toml` holds; the default is a file that is not there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppToml {
    /// The output PDFs of the dates older than this many days (at least 1) are deleted at each
    /// start; none: never.
    pub delete_output_pdfs_after_days: Option<u16>,
    /// In the order they were added.
    pub reminders: Vec<Reminder>,
}

#[derive(Deserialize)]
struct Version {
    schema: Spanned<String>,
}

#[derive(Deserialize)]
struct RawApp {
    #[serde(rename = "schema")]
    _schema: String,
    delete_output_pdfs_after_days: Option<Spanned<u16>>,
    #[serde(default)]
    reminders: Vec<RawReminder>,
}

#[derive(Deserialize)]
struct RawReminder {
    order_id: Spanned<String>,
    create_time: Option<Spanned<String>>,
    #[serde(default)]
    notes: String,
    found_date: Option<Spanned<String>>,
}

fn file(text: &str) -> File<'_> {
    File {
        name: APP_TOML,
        text,
    }
}

impl AppToml {
    /// What `text` holds; empty for a file that is not there.
    pub fn read(text: &str) -> Result<Self, WorkflowsError> {
        if text.is_empty() {
            return Ok(Self::default());
        }
        let file = file(text);
        file.check_schema(&file.parse::<Version>()?.schema, APP_TOML_SCHEMA, None)?;
        let raw: RawApp = file.parse()?;
        Ok(Self {
            delete_output_pdfs_after_days: file.days(raw.delete_output_pdfs_after_days.as_ref())?,
            reminders: file.reminders(raw.reminders)?,
        })
    }

    /// `text`, what the file holds now, with these values written into it.
    pub fn written(&self, text: &str) -> Result<String, WorkflowsError> {
        AppToml::read(text)?;
        let mut doc = DocumentMut::from_str(text).expect("a text that was read is TOML");
        if !doc.contains_key("schema") {
            doc["schema"] = toml_edit::value(APP_TOML_SCHEMA.to_string());
        }
        match self.delete_output_pdfs_after_days {
            Some(days) => set_value(&mut doc, DAYS, i64::from(days).into()),
            None => {
                doc.remove(DAYS);
            }
        }
        let old: Vec<Table> = (doc.remove(REMINDERS).as_ref())
            .and_then(Item::as_array_of_tables)
            .map(|tables| tables.iter().cloned().collect())
            .unwrap_or_default();
        if !self.reminders.is_empty() {
            let ids: Vec<&str> = (self.reminders.iter())
                .map(|one| one.order_id.as_str())
                .collect();
            let mut tables = ArrayOfTables::new();
            for (one, kept) in (self.reminders.iter()).zip(kept_tables(&old, "order_id", &ids)) {
                tables.push(reminder_table(one, kept.unwrap_or_default()));
            }
            doc.insert(REMINDERS, Item::ArrayOfTables(tables));
        }
        let written = doc.to_string();
        AppToml::read(&written)?;
        Ok(written)
    }
}

fn reminder_table(one: &Reminder, mut table: Table) -> Table {
    table.set_position(None);
    set_value(&mut table, "order_id", one.order_id.as_str().into());
    match &one.create_time {
        Some(made) => set_value(&mut table, "create_time", made.to_string().into()),
        None => {
            table.remove("create_time");
        }
    }
    set_value(&mut table, "notes", one.notes.as_str().into());
    match one.found_date {
        Some(date) => set_value(&mut table, "found_date", date.to_string().into()),
        None => {
            table.remove("found_date");
        }
    }
    table
}

impl File<'_> {
    /// The days after which old output PDFs are deleted: at least 1.
    pub(super) fn days(&self, raw: Option<&Spanned<u16>>) -> Result<Option<u16>, WorkflowsError> {
        match raw {
            Some(days) if *days.get_ref() == 0 => {
                Err(self.error(&days.span(), format!("{DAYS} must be at least 1")))
            }
            raw => Ok(raw.map(|days| *days.get_ref())),
        }
    }

    fn reminders(&self, raw: Vec<RawReminder>) -> Result<Vec<Reminder>, WorkflowsError> {
        let mut reminders: Vec<Reminder> = Vec::new();
        for entry in raw {
            let order_id = OrderId::new(entry.order_id.get_ref().trim());
            let at = entry.order_id.span();
            if order_id.as_str().is_empty() {
                return Err(self.error(&at, "this reminder has no order_id".to_string()));
            }
            if reminders.iter().any(|one| one.order_id.same_as(&order_id)) {
                return Err(self.error(&at, format!("reminder {order_id} is listed twice")));
            }
            let create_time = (entry.create_time.as_ref())
                .map(|time| {
                    Datetime::parse(time.get_ref()).map_err(|_| {
                        let text = time.get_ref();
                        let message = format!(
                            "create_time {text:?} is not a time: write it like 2026-10-07T14:26:00+07:00"
                        );
                        self.error(&time.span(), message)
                    })
                })
                .transpose()?;
            let found_date = (entry.found_date.as_ref())
                .map(|date| {
                    let text = date.get_ref();
                    text.parse::<Date>().map_err(|_| {
                        let message =
                            format!("found_date {text:?} is not a date: write it like 2026-10-07");
                        self.error(&date.span(), message)
                    })
                })
                .transpose()?;
            reminders.push(Reminder {
                order_id,
                create_time,
                notes: entry.notes,
                found_date,
            });
        }
        Ok(reminders)
    }
}

/// The keys of `app.toml` this version does not read; a file of a newer version names none.
pub fn unknown_app_toml_keys(text: &str) -> Vec<UnknownKey> {
    match newer_than(text, APP_TOML_SCHEMA) {
        true => Vec::new(),
        false => unknown_toml_keys::<RawApp>(text),
    }
}

/// Whether `text` is an `app.toml` of a newer format, which this copy does not read.
pub fn newer_app_toml(text: &str) -> bool {
    toml::from_str::<Version>(text)
        .ok()
        .and_then(|found| Schema::parse(found.schema.get_ref()))
        .is_some_and(|found| APP_TOML_SCHEMA.fit(found) == SchemaFit::Newer)
}
