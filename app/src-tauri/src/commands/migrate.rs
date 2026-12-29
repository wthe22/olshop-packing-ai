//! The migration of the data folder: at start, and when the data folder is changed, a
//! `parser.toml` or `config.toml` of an older format and the dates whose `day.toml` is of an older
//! schema than this copy writes are named, and the window asks: **Migrate**, or **Open
//! read-only**. Nothing is written before the answer; an old rules file is kept beside the new one.
//! The number of days *Delete output PDFs* waits, which a `config.toml` 1.x holds, goes into
//! `app.toml` first. Each date's stored inputs are read to fill what its old files never held.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use packing_batch::CheckRequest;
use packing_engine::schema::Schema;
use packing_engine::workflows::{
    CONFIG_FILE, CONFIG_SCHEMA, PARSER_FILE, PARSER_SCHEMA, migrate_config, migrate_parser,
    older_config, older_parser,
};
use packing_store::{
    DAY_TOML_SCHEMA, DataLock, StaleDate, StoreError, change_app_toml, stale_dates,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::day::after_save;
use crate::{AppState, settings};

/// The progress event of a migration: the date being written and how many there are.
const PROGRESS: &str = "migrate-progress";

/// A date the migration would write again, as the window lists it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MigrationFile {
    /// `2026-10-07`: its `day.toml` is written again.
    pub date: String,
    /// The schema its `day.toml` names now.
    pub schema: String,
    /// Why it was not migrated, after an attempt.
    pub reason: Option<String>,
}

/// A rules file of an older format a migration would write again: `parser.toml` or `config.toml`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RulesMigration {
    /// The schema the file names now.
    pub schema: String,
    /// The schema it is brought to.
    pub to: String,
    /// The file the old text is kept in, beside it.
    pub backup: String,
    /// Why it was not migrated, after an attempt.
    pub reason: Option<String>,
}

/// What a migration would do to the data folder, for the window to ask about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Migration {
    /// The schema the dates are brought to.
    pub to: String,
    /// `parser.toml`, when it is of an older format.
    pub parser: Option<RulesMigration>,
    /// `config.toml`, when it is of an older format.
    pub config: Option<RulesMigration>,
    pub files: Vec<MigrationFile>,
}

#[derive(Clone, Copy, Serialize)]
struct Progress {
    done: usize,
    all: usize,
}

fn file_of(stale: &StaleDate, reason: Option<String>) -> MigrationFile {
    MigrationFile {
        date: stale.date.to_string(),
        schema: stale.schema.clone(),
        reason,
    }
}

/// The migration the data folder in use needs; none when `parser.toml` and every date are of this
/// copy's schema, and none in read-only mode, which writes nothing.
pub(crate) fn pending(state: &AppState) -> Result<Option<Migration>, String> {
    let (dir, read_only) = location(state)?;
    if read_only {
        return Ok(None);
    }
    let stale = stale_dates(&dir).map_err(told)?;
    let parser =
        older_file(&dir, PARSER)?.map(|(schema, _)| rules_migration(&dir, PARSER, schema, None));
    let config =
        older_file(&dir, CONFIG)?.map(|(schema, _)| rules_migration(&dir, CONFIG, schema, None));
    Ok(
        (parser.is_some() || config.is_some() || !stale.is_empty()).then(|| Migration {
            to: DAY_TOML_SCHEMA.to_string(),
            parser,
            config,
            files: stale.iter().map(|stale| file_of(stale, None)).collect(),
        }),
    )
}

/// A rules file: its name, the stem of its backups, the schema this copy writes, and the schema of
/// a text of an older format.
#[derive(Clone, Copy)]
struct Rules {
    file: &'static str,
    stem: &'static str,
    schema: Schema,
    older: fn(&str) -> Option<String>,
}

const PARSER: Rules = Rules {
    file: PARSER_FILE,
    stem: "parser",
    schema: PARSER_SCHEMA,
    older: older_parser,
};

const CONFIG: Rules = Rules {
    file: CONFIG_FILE,
    stem: "config",
    schema: CONFIG_SCHEMA,
    older: older_config,
};

/// The schema and text of the rules file when it is of an older format.
fn older_file(dir: &Path, rules: Rules) -> Result<Option<(String, String)>, String> {
    let path = dir.join(rules.file);
    match fs::read_to_string(&path) {
        Ok(text) => Ok((rules.older)(&text).map(|schema| (schema, text))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}.", path.display())),
    }
}

/// The name of the first free backup of a rules file of `schema`: `parser 1.0.toml`, then
/// `parser 1.0 (2).toml`, `parser 1.0 (3).toml`, …
fn backup_name(stem: &str, schema: &str, nth: usize) -> String {
    match nth {
        1 => format!("{stem} {schema}.toml"),
        _ => format!("{stem} {schema} ({nth}).toml"),
    }
}

fn rules_migration(
    dir: &Path,
    rules: Rules,
    schema: String,
    reason: Option<String>,
) -> RulesMigration {
    let free = (1..)
        .map(|nth| backup_name(rules.stem, &schema, nth))
        .find(|name| !dir.join(name).exists())
        .expect("a free name");
    RulesMigration {
        schema,
        to: rules.schema.to_string(),
        backup: free,
        reason,
    }
}

/// Keep `text` in the first free backup file, never over another file; its name.
fn keep_backup(dir: &Path, stem: &str, schema: &str, text: &str) -> Result<String, String> {
    for nth in 1.. {
        let name = backup_name(stem, schema, nth);
        let path = dir.join(&name);
        let created = OpenOptions::new().write(true).create_new(true).open(&path);
        match created {
            Ok(mut file) => {
                return file
                    .write_all(text.as_bytes())
                    .map(|()| name)
                    .map_err(|error| format!("Cannot write {}: {error}.", path.display()));
            }
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(format!("Cannot write {}: {error}.", path.display())),
        }
    }
    unreachable!("an endless range")
}

/// Bring a rules file to this copy's format with `convert`, the old file kept as a backup beside
/// it. The file is left as it is when it cannot be converted; what is left is the reason.
fn migrate_rules_file(
    dir: &Path,
    rules: Rules,
    convert: impl FnOnce(&str) -> Result<String, String>,
) -> Result<Option<RulesMigration>, String> {
    let Some((schema, text)) = older_file(dir, rules)? else {
        return Ok(None);
    };
    let attempt = || -> Result<(), String> {
        let converted = convert(&text)?;
        let backup = keep_backup(dir, rules.stem, &schema, &text)?;
        settings::replace(&dir.join(rules.file), &converted).inspect_err(|_| {
            let _ = fs::remove_file(dir.join(&backup));
        })
    };
    Ok(attempt()
        .err()
        .map(|reason| rules_migration(dir, rules, schema, Some(reason))))
}

/// The number of days a `config.toml` 1.x holds, written into `app.toml`.
fn keep_days(dir: &Path, days: u16) -> Result<(), StoreError> {
    let _lock = DataLock::acquire(dir)?;
    change_app_toml(dir, |app| app.delete_output_pdfs_after_days = Some(days))
}

/// A store's error as the window is told it.
fn told(error: StoreError) -> String {
    error.to_string()
}

fn location(state: &AppState) -> Result<(PathBuf, bool), String> {
    state.with_data(|data| Ok((data.dir.clone(), data.read_only)))
}

/// Migrate `parser.toml` first, then `config.toml`, whose filters name the parser's couriers, then
/// every date that needs it, one after the other, each told to
/// `progress` as it starts, its stored inputs read; with no rules or no PDF library to read them,
/// from its files alone. A file that cannot be migrated stays as it is: what comes back is the
/// files left, each with its reason, and none when all are done.
pub(crate) fn migrate(
    state: &AppState,
    progress: &dyn Fn(usize, usize),
) -> Result<Migration, String> {
    let (dir, read_only) = location(state)?;
    if read_only {
        return Err("Read-only: nothing in the data folder is written.".to_string());
    }
    let parser = migrate_rules_file(&dir, PARSER, |text| {
        migrate_parser(text).map_err(|error| error.to_string())
    })?;
    let config = migrate_rules_file(&dir, CONFIG, |text| {
        let parser = settings::parser_text(state.program())?;
        let migrated = migrate_config(text, &parser).map_err(|error| error.to_string())?;
        if let Some(days) = migrated.delete_output_pdfs_after_days {
            keep_days(&dir, days).map_err(told)?;
        }
        Ok(migrated.text)
    })?;
    let stale = stale_dates(&dir).map_err(told)?;
    let mut left = Vec::new();
    let rules = match stale.is_empty() {
        true => None,
        false => settings::workflows(state.program())
            .ok()
            .zip(settings::accounts(state.program()).ok()),
    };
    if rules.is_some() {
        state.ensure_worker();
    }
    state.with_any_worker(|worker| {
        let (steps, _) = mpsc::channel();
        let request = worker
            .zip(rules.as_ref())
            .map(|(worker, ((_, workflows), accounts))| CheckRequest {
                worker,
                workflows,
                accounts,
                progress: steps,
                cancel: Default::default(),
            });
        for (done, one) in stale.iter().enumerate() {
            progress(done, stale.len());
            let migrated = match &request {
                Some(request) => packing_batch::migrate_date(request, &dir, one.date)
                    .map_err(|error| error.to_string()),
                None => packing_store::migrate_date(&dir, one.date).map_err(told),
            };
            let reason = match migrated {
                Ok(after) if after.is_empty() => continue,
                Ok(after) => after_save(&after).join(" "),
                Err(reason) => reason,
            };
            left.push(file_of(one, Some(reason)));
        }
    });
    Ok(Migration {
        to: DAY_TOML_SCHEMA.to_string(),
        parser,
        config,
        files: left,
    })
}

/// **Migrate**, on its own thread; each date is told as a `migrate-progress` event as it starts.
#[tauri::command]
pub async fn migrate_data(app: AppHandle) -> Result<Migration, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app.clone();
        migrate(&app.state::<AppState>(), &|done, all| {
            let _ = window.emit(PROGRESS, Progress { done, all });
        })
    })
    .await
    .map_err(|error| format!("the migration stopped: {error}"))?
}

#[cfg(test)]
mod tests;
