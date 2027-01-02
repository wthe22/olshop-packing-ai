//! A date whose files were changed outside the program or are missing: the Day screen names each
//! file. A changed file, or `summary.toml` or `checksum.toml` missing, is read and written as it is,
//! only warned about, and **Read only** is offered, which holds until the program closes.
//! `label-pages.csv`, `order-contents.csv` or `problems.toml` missing stops every write until it is back.

use serde::Serialize;
use tauri::State;

use super::date_of;
use crate::{AppState, OpenDay};

/// The date's files changed outside the program or missing.
#[derive(Debug, Default, Serialize)]
pub struct FilesNote {
    files: Vec<FileView>,
    /// The owner answered *Read only*: nothing of the date is written.
    read_only: bool,
    /// A change may be written: no record file is missing.
    writable: bool,
}

#[derive(Debug, Serialize)]
pub struct FileView {
    file: &'static str,
    /// Missing rather than changed: nothing of the date is written until it is there again.
    missing: bool,
}

pub(super) fn note(day: &OpenDay, read_only: bool) -> FilesNote {
    FilesNote {
        files: (day.files.changed().iter())
            .map(|changed| FileView {
                file: changed.file,
                missing: changed.missing,
            })
            .collect(),
        read_only,
        writable: day.files.writable(),
    }
}

/// **Read only**: the date shown as its files are; nothing of it written until the program closes.
pub(crate) fn read_only(state: &AppState, day: &str) -> Result<(), String> {
    let date = date_of(day)?;
    state.with_data(|data| {
        data.read_only_dates.insert(date);
        Ok(())
    })
}

#[tauri::command(async)]
pub fn files_read_only(state: State<'_, AppState>, day: String) -> Result<(), String> {
    read_only(&state, &day)
}

#[cfg(test)]
mod tests;
