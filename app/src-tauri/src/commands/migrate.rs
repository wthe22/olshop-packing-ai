//! The migration of the data folder: at start, and when the data folder is changed, a
//! `parser.toml` of an older format and the dates whose `day.toml` is of an older schema than this
//! copy writes are named, and the window asks: **Migrate**, or **Open read-only**. Nothing is
//! written before the answer; the old `parser.toml` is kept beside the new one.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use packing_engine::workflows::{PARSER_FILE, PARSER_SCHEMA, migrate_parser, older_parser};
use packing_store::{DAY_TOML_SCHEMA, StaleDate, StoreError, migrate_date, stale_dates};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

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

/// The `parser.toml` of an older format a migration would write again.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ParserMigration {
    /// The schema `parser.toml` names now.
    pub schema: String,
    /// The schema it is brought to.
    pub to: String,
    /// The file the old text is kept in, beside `parser.toml`.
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
    pub parser: Option<ParserMigration>,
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
    let parser = older_parser_file(&dir)?.map(|(schema, _)| parser_migration(&dir, schema, None));
    Ok((parser.is_some() || !stale.is_empty()).then(|| Migration {
        to: DAY_TOML_SCHEMA.to_string(),
        parser,
        files: stale.iter().map(|stale| file_of(stale, None)).collect(),
    }))
}

/// The schema and text of `parser.toml` when it is of an older format.
fn older_parser_file(dir: &Path) -> Result<Option<(String, String)>, String> {
    let path = dir.join(PARSER_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(older_parser(&text).map(|schema| (schema, text))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}.", path.display())),
    }
}

/// The name of the first free backup of `parser.toml` of `schema`: `parser 1.0.toml`, then
/// `parser 1.0 (2).toml`, `parser 1.0 (3).toml`, …
fn backup_name(schema: &str, nth: usize) -> String {
    match nth {
        1 => format!("parser {schema}.toml"),
        _ => format!("parser {schema} ({nth}).toml"),
    }
}

fn parser_migration(dir: &Path, schema: String, reason: Option<String>) -> ParserMigration {
    let free = (1..)
        .map(|nth| backup_name(&schema, nth))
        .find(|name| !dir.join(name).exists())
        .expect("a free name");
    ParserMigration {
        schema,
        to: PARSER_SCHEMA.to_string(),
        backup: free,
        reason,
    }
}

/// Keep `text` in the first free backup file, never over another file; its name.
fn keep_backup(dir: &Path, schema: &str, text: &str) -> Result<String, String> {
    for nth in 1.. {
        let name = backup_name(schema, nth);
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

/// Bring `parser.toml` to this copy's format, the old file kept as a backup beside it. The file
/// is left as it is when it cannot be converted; what is left is the reason.
fn migrate_parser_file(dir: &Path) -> Result<Option<ParserMigration>, String> {
    let Some((schema, text)) = older_parser_file(dir)? else {
        return Ok(None);
    };
    let attempt = || -> Result<(), String> {
        let converted = migrate_parser(&text).map_err(|error| error.to_string())?;
        let backup = keep_backup(dir, &schema, &text)?;
        settings::replace(&dir.join(PARSER_FILE), &converted).inspect_err(|_| {
            let _ = fs::remove_file(dir.join(&backup));
        })
    };
    Ok(attempt()
        .err()
        .map(|reason| parser_migration(dir, schema, Some(reason))))
}

/// A store's error as the window is told it.
fn told(error: StoreError) -> String {
    error.to_string()
}

fn location(state: &AppState) -> Result<(PathBuf, bool), String> {
    state.with_data(|data| Ok((data.dir.clone(), data.read_only)))
}

/// Migrate `parser.toml` first, then every date that needs it, one after the other, each told to
/// `progress` as it starts. A file that cannot be migrated stays as it is: what comes back is the
/// files left, each with its reason, and none when all are done.
pub(crate) fn migrate(
    state: &AppState,
    progress: &dyn Fn(usize, usize),
) -> Result<Migration, String> {
    let (dir, read_only) = location(state)?;
    if read_only {
        return Err("Read-only: nothing in the data folder is written.".to_string());
    }
    let parser = migrate_parser_file(&dir)?;
    let stale = stale_dates(&dir).map_err(told)?;
    let mut left = Vec::new();
    for (done, one) in stale.iter().enumerate() {
        progress(done, stale.len());
        if let Err(error) = migrate_date(&dir, one.date) {
            left.push(file_of(one, Some(error.to_string())));
        }
    }
    Ok(Migration {
        to: DAY_TOML_SCHEMA.to_string(),
        parser,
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
