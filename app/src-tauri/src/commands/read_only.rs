//! **Open in Read-only** (start.md, *Read-only*): the window offers it when the data folder cannot be
//! opened as usual, and then nothing in the folder is written.

use std::path::PathBuf;

use tauri::State;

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

#[cfg(test)]
mod tests;
