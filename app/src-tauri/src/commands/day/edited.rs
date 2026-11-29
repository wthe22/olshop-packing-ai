//! A date whose `orders.csv` or `order-contents.toml` was changed outside the program or is missing:
//! the Day screen names each file, and the owner's answer — **Accept** or **Read only** — holds until
//! the program closes; **Read labels again** writes both files again.

use packing_store::DateFolder;
use serde::Serialize;
use tauri::State;

use super::date_of;
use crate::{AppState, FileChoice, OpenDay};

/// The date's files changed outside the program, unless the owner accepted them.
#[derive(Debug, Default, Serialize)]
pub struct FilesNote {
    files: Vec<FileView>,
    /// The owner answered *Read only*: nothing of the date is written.
    read_only: bool,
}

#[derive(Debug, Serialize)]
pub struct FileView {
    file: &'static str,
    /// Missing rather than changed: it cannot be accepted.
    missing: bool,
}

pub(super) fn note(day: &OpenDay, choice: Option<&FileChoice>) -> FilesNote {
    let accepted = matches!(choice, Some(FileChoice::Accept(_)));
    FilesNote {
        files: day
            .files
            .changed()
            .iter()
            .filter(|changed| changed.missing || !accepted)
            .map(|changed| FileView {
                file: changed.file,
                missing: changed.missing,
            })
            .collect(),
        read_only: choice == Some(&FileChoice::ReadOnly),
    }
}

/// **Accept**: the changed files taken as they are, when they read and agree with `day.toml`;
/// otherwise the choice is not kept and what disagrees is named.
pub(crate) fn accept(state: &AppState, day: &str) -> Result<(), String> {
    let date = date_of(day)?;
    state.with_data(|data| {
        let folder = DateFolder::new(&data.dir, date);
        let files = packing_store::DateFiles::read(&folder, true).map_err(|e| e.to_string())?;
        if let Some(missing) = files.changed().iter().find(|changed| changed.missing) {
            return Err(format!(
                "{} is missing: it cannot be accepted. Read labels again writes it.",
                missing.file
            ));
        }
        if let Some(damage) = files.damage() {
            return Err(format!(
                "The changed file does not agree with day.toml: {damage}. Read labels again writes it."
            ));
        }
        data.file_choices
            .insert(date, FileChoice::Accept(files.seen().clone()));
        data.day = None;
        Ok(())
    })
}

/// **Read only**: the date shown as its files are; nothing of it written until the program closes.
pub(crate) fn read_only(state: &AppState, day: &str) -> Result<(), String> {
    let date = date_of(day)?;
    state.with_data(|data| {
        data.file_choices.insert(date, FileChoice::ReadOnly);
        Ok(())
    })
}

#[tauri::command]
pub fn accept_files(state: State<'_, AppState>, day: String) -> Result<(), String> {
    accept(&state, &day)
}

#[tauri::command]
pub fn files_read_only(state: State<'_, AppState>, day: String) -> Result<(), String> {
    read_only(&state, &day)
}

#[cfg(test)]
mod tests;
