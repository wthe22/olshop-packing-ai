//! The question at start when dates of the data folder still hold a journal (start.md, *Dates with a
//! journal*): how many, the script that converts them, **Open read-only** and **Open**.

use std::path::{Path, PathBuf};

use packing_store::{DateFolder, JOURNAL, dates};
use tauri::State;

use crate::commands::start::open_data;
use crate::{AppState, Data, settings};

/// The dates of the data folder `dir` whose folder still holds `journal.jsonl`, oldest first.
pub(crate) fn journal_dates(dir: &Path) -> Result<Vec<String>, String> {
    let all = dates(dir).map_err(|error| error.to_string())?;
    Ok(all
        .into_iter()
        .filter(|date| DateFolder::new(dir, *date).dir().join(JOURNAL).is_file())
        .map(|date| date.to_string())
        .collect())
}

fn data_dir(state: &AppState) -> Result<PathBuf, String> {
    settings::data_dir(state.program())?.ok_or_else(|| "No data folder is set yet.".to_string())
}

/// **Open read-only**: the data folder opens without its lock, and nothing in it is written.
pub(crate) fn open_read_only(state: &AppState) -> Result<(), String> {
    let dir = data_dir(state)?;
    settings::workflows(state.program())?;
    state.index().rebuild(dir.clone());
    state.set_data(Data::read_only(dir));
    Ok(())
}

#[tauri::command]
pub fn read_only(state: State<'_, AppState>) -> Result<(), String> {
    open_read_only(&state)
}

/// **Open**: the data folder opens as at start; each date with a journal stays read-only.
#[tauri::command]
pub fn open_with_journals(state: State<'_, AppState>) -> Result<(), String> {
    let dir = data_dir(&state)?;
    open_data(&state, dir)
}

#[cfg(test)]
mod tests;
