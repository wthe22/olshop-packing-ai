//! The migration of the data folder's dates: at start, and when the data folder is
//! changed, the dates whose `day.toml` is of an older schema than this copy writes are named, and
//! the window asks: **Migrate**, or **Open read-only**. Nothing is written before the answer.

use std::path::PathBuf;

use packing_store::{DAY_TOML_SCHEMA, StaleDate, StoreError, migrate_date, stale_dates};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::AppState;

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

/// What a migration would do to the data folder, for the window to ask about.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Migration {
    /// The schema the files are brought to.
    pub to: String,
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

/// The migration the data folder in use needs; none when every date is of this copy's schema, and
/// none in read-only mode, which writes nothing.
pub(crate) fn pending(state: &AppState) -> Result<Option<Migration>, String> {
    let (dir, read_only) = location(state)?;
    if read_only {
        return Ok(None);
    }
    let stale = stale_dates(&dir).map_err(told)?;
    Ok((!stale.is_empty()).then(|| Migration {
        to: DAY_TOML_SCHEMA.to_string(),
        files: stale.iter().map(|stale| file_of(stale, None)).collect(),
    }))
}

/// A store's error as the window is told it.
fn told(error: StoreError) -> String {
    error.to_string()
}

fn location(state: &AppState) -> Result<(PathBuf, bool), String> {
    state.with_data(|data| Ok((data.dir.clone(), data.read_only)))
}

/// Migrate every date that needs it, one after the other, each told to `progress` as it starts. A
/// date that cannot be migrated stays as it is: what comes back is the files left, each with its
/// reason, and none when all are done.
pub(crate) fn migrate(
    state: &AppState,
    progress: &dyn Fn(usize, usize),
) -> Result<Migration, String> {
    let (dir, read_only) = location(state)?;
    if read_only {
        return Err("Read-only: nothing in the data folder is written.".to_string());
    }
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
