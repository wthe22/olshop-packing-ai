//! `.partial/` of a date folder (save.md, *A commit*): a change writes its outputs and the three
//! files there, files it replaces wait in `.partial/replaced/`, and the rename of
//! `.partial/day.toml` commits it. `.partial/day.toml` is written first, so a change that stops
//! before the commit settles back, and one that stops after it settles forward.

use std::fs;
use std::path::{Path, PathBuf};

use crate::StoreError;
use crate::day::DAY_TOML;
use crate::files::{files_in, move_file};

pub fn partial_dir(date_dir: &Path) -> PathBuf {
    date_dir.join(".partial")
}

pub fn replaced_dir(date_dir: &Path) -> PathBuf {
    partial_dir(date_dir).join("replaced")
}

/// Move these outputs from the date folder into `.partial/replaced/`. When Windows refuses one, the
/// files moved so far go back and the refused file is named.
pub fn move_aside(date_dir: &Path, files: &[String]) -> Result<(), StoreError> {
    let replaced = replaced_dir(date_dir);
    fs::create_dir_all(&replaced).map_err(|e| StoreError::io(&replaced, e))?;
    let mut moved: Vec<&String> = Vec::new();
    for file in files {
        let from = date_dir.join(file);
        if !from.is_file() {
            continue;
        }
        if let Err(error) = move_file(&from, &replaced.join(file)) {
            for back in moved {
                let _ = move_file(&replaced.join(back), &date_dir.join(back));
            }
            return Err(error);
        }
        moved.push(file);
    }
    Ok(())
}

/// After the commit: every file of `.partial/` into the date folder, replacing one of the same name;
/// then `.partial/` goes with `replaced/`.
pub fn move_forward(date_dir: &Path) -> Result<usize, StoreError> {
    let partial = partial_dir(date_dir);
    let files = files_in(&partial)?;
    for file in &files {
        move_file(&partial.join(file), &date_dir.join(file))?;
    }
    remove_partial(&partial)?;
    Ok(files.len())
}

/// The files of `.partial/replaced/` back into the date folder; the rest of `.partial/` is deleted.
pub(crate) fn move_back(date_dir: &Path) -> Result<usize, StoreError> {
    let replaced = replaced_dir(date_dir);
    let files = files_in(&replaced)?;
    for file in &files {
        move_file(&replaced.join(file), &date_dir.join(file))?;
    }
    remove_partial(&partial_dir(date_dir))?;
    Ok(files.len())
}

fn remove_partial(partial: &Path) -> Result<(), StoreError> {
    match fs::remove_dir_all(partial) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StoreError::io(partial, error)),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// No `.partial/` was left.
    Nothing,
    /// The change had committed: its files moved into the date folder.
    Forward { moved: usize },
    /// The change had not committed: the replaced files went back.
    Back { restored: usize },
}

/// Settle what a stopped change left in `.partial/`: back while it still holds `day.toml`, else
/// forward.
pub fn settle_partial(date_dir: &Path) -> Result<Settled, StoreError> {
    let partial = partial_dir(date_dir);
    if !partial.is_dir() {
        return Ok(Settled::Nothing);
    }
    if partial.join(DAY_TOML).is_file() {
        let restored = move_back(date_dir)?;
        Ok(Settled::Back { restored })
    } else {
        let moved = move_forward(date_dir)?;
        Ok(Settled::Forward { moved })
    }
}
