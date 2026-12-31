//! **Open in Read-only** (start.md, *Read-only*): the window offers it when the data folder cannot be
//! opened as usual, and then nothing in the folder is written.

use std::path::PathBuf;

use tauri::State;

use crate::commands::start::{FolderChoice, open_data};
use crate::commands::{migrate, unfinished};
use crate::{AppState, Data, settings};

fn data_dir(state: &AppState) -> Result<PathBuf, String> {
    settings::data_dir(state.program())?.ok_or_else(|| "No data folder is set yet.".to_string())
}

/// The data folder opens without its lock, and nothing in it is written; a rules file that does not
/// load is named by the screens that need it.
pub(crate) fn open_read_only(state: &AppState) -> Result<(), String> {
    let dir = data_dir(state)?;
    state.summaries().reset(dir.clone());
    state.set_data(Data::read_only(dir));
    Ok(())
}

#[tauri::command(async)]
pub fn read_only(state: State<'_, AppState>) -> Result<(), String> {
    open_read_only(&state)
}

/// **View** of an interrupted change, or its **Discard** on Check data, while read-only: the folder
/// opened again as at start, to be written. One that cannot be stays open read-only.
pub(crate) fn leave(state: &AppState) -> Result<FolderChoice, String> {
    let dir = data_dir(state)?;
    open_data(state, dir.clone())?;
    Ok(FolderChoice {
        data_folder: dir.display().to_string(),
        problem: None,
        folder_missing: false,
        read_only: false,
        unfinished: unfinished::pending(state)?,
        migration: migrate::pending(state)?,
    })
}

#[tauri::command(async)]
pub fn leave_read_only(state: State<'_, AppState>) -> Result<FolderChoice, String> {
    leave(&state)
}

#[cfg(test)]
mod tests;
