//! The steps around the switch: the date's files kept in `replaced/`, the files the change
//! takes away set aside there, the rename of the working `day.toml` over the date's, and the rest
//! moved in. Before the switch a change gives up by putting the set-aside files back.

use std::fs;
use std::path::Path;

use crate::StoreError;
use crate::day::{DAY_TOML, RECORD_FILES};
use crate::files::{TEMPORARY, check_replaceable, files_in, move_file, sha256_of, write_replacing};
use crate::inputs::is_input_name;

use super::{OPERATION_TOML, PROGRESS_TXT, REPLACED, remove_work};

/// Copy the date's files into `replaced/`, so the change can be taken back after the switch.
/// A `day.toml` the date does not have is kept as an empty file: the date had none.
pub(crate) fn keep_records(work_dir: &Path, date_dir: &Path) -> Result<(), StoreError> {
    let kept = work_dir.join(REPLACED);
    fs::create_dir_all(&kept).map_err(|e| StoreError::io(&kept, e))?;
    for name in RECORD_FILES {
        let bytes = match fs::read(date_dir.join(name)) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => return Err(StoreError::io(&date_dir.join(name), error)),
        };
        match (bytes, name == DAY_TOML) {
            (Some(bytes), _) => write_replacing(&kept.join(name), &bytes)?,
            (None, true) => write_replacing(&kept.join(name), b"")?,
            (None, false) => {}
        }
    }
    Ok(())
}

/// Move `files` of the date into `replaced/`. When Windows refuses one, the files moved so far go
/// back and the refused file is named.
pub(crate) fn set_aside(
    work_dir: &Path,
    date_dir: &Path,
    files: &[String],
) -> Result<(), StoreError> {
    let kept = work_dir.join(REPLACED);
    fs::create_dir_all(&kept).map_err(|e| StoreError::io(&kept, e))?;
    let mut moved: Vec<&String> = Vec::new();
    for file in files {
        let from = date_dir.join(file);
        if !from.is_file() {
            continue;
        }
        if let Err(error) = move_file(&from, &kept.join(file)) {
            for back in moved {
                let _ = move_file(&kept.join(back), &date_dir.join(back));
            }
            return Err(error);
        }
        moved.push(file);
    }
    Ok(())
}

/// Whether the files of the date the change writes again can be replaced now: one open in Excel is
/// named before the switch, when the date is still as it was.
pub(crate) fn check_free(work_dir: &Path, date_dir: &Path) -> Result<(), StoreError> {
    for name in RECORD_FILES {
        let (from, to) = (work_dir.join(name), date_dir.join(name));
        if from.is_file() && to.is_file() && sha256_of(&to)? != sha256_of(&from)? {
            check_replaceable(&to)?;
        }
    }
    Ok(())
}

/// The switch: the working `day.toml` renamed over the date's. Before it nothing of the change is
/// saved, after it the change is.
pub(crate) fn switch_in(work_dir: &Path, date_dir: &Path) -> Result<(), StoreError> {
    fs::create_dir_all(date_dir).map_err(|e| StoreError::io(date_dir, e))?;
    move_file(&work_dir.join(DAY_TOML), &date_dir.join(DAY_TOML))
}

/// After the switch: every other file the change wrote into the date folder, replacing one of the
/// same name; a file the same as the date's is not moved, so a file open in Excel that the change
/// does not alter stays as it is. Then the working folder goes, `replaced/` with it.
pub(crate) fn move_in(work_dir: &Path, date_dir: &Path) -> Result<usize, StoreError> {
    let files: Vec<String> = files_in(work_dir)?
        .into_iter()
        .filter(|name| ![OPERATION_TOML, PROGRESS_TXT].contains(&name.as_str()))
        .collect();
    for file in &files {
        let (from, to) = (work_dir.join(file), date_dir.join(file));
        if to.is_file() && sha256_of(&to)? == sha256_of(&from)? {
            continue;
        }
        move_file(&from, &to)?;
    }
    remove_work(work_dir)?;
    Ok(files.len())
}

/// An undo's copies taken away again: the input PDFs among `remove` deleted from `folder`, then the
/// folder itself when nothing else is in it.
pub(crate) fn remove_copies(folder: &Path, remove: &[String]) -> Result<(), StoreError> {
    for file in remove.iter().filter(|file| is_input_name(file)) {
        let path = folder.join(file);
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(StoreError::io(&path, error)),
        }
    }
    let _ = fs::remove_dir(folder);
    Ok(())
}

/// Before the switch: the files set aside back into the date folder. A kept copy of a file the date
/// still has is not moved, as the date's own is there; nor is the empty `day.toml` that says the date
/// had none, nor a file a stop cut short.
pub(crate) fn return_set_aside(work_dir: &Path, date_dir: &Path) -> Result<(), StoreError> {
    let kept = work_dir.join(REPLACED);
    for file in files_in(&kept)? {
        let from = kept.join(&file);
        let had_none = file == DAY_TOML && fs::metadata(&from).is_ok_and(|meta| meta.len() == 0);
        if !had_none && !file.ends_with(TEMPORARY) && !date_dir.join(&file).exists() {
            move_file(&from, &date_dir.join(&file))?;
        }
    }
    Ok(())
}

/// Give a change up before its switch: the files it set aside put back, its working folder deleted.
pub(crate) fn put_back(work_dir: &Path, date_dir: &Path) -> Result<(), StoreError> {
    return_set_aside(work_dir, date_dir)?;
    remove_work(work_dir)
}
