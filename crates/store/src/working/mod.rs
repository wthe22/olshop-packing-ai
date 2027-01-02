//! The working folder (save.md, *A change*): every change of a date is carried out in
//! `{data_dir}/working/{date}` (or `{date}_{batch}` for a batch) and switched in by the rename of its
//! `day.toml` over the date's. `operation.toml`, written once before anything else, holds the whole
//! change; `progress.txt` gains a line at each step. The date folder is not touched before the
//! switch, and its three files are kept in `replaced/` until the change is done.

mod operation;
mod progress;
mod switch;
mod unfinished;

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::ids::BatchId;

use crate::StoreError;
use crate::day::{Day, PAGES_CSV, texts};
use crate::files::{files_in, folders_in, write_replacing};

use self::unfinished::has_switched;

pub use operation::{
    Check, CheckedAccount, CopyIn, MakePdf, Operation, OperationKind, PdfSource, Records,
};
pub use progress::{Code, Step};
pub use unfinished::{
    CannotDiscard, CannotResume, Finished, Unfinished, discard_unfinished, finish_unfinished,
    reopen_unfinished, unfinished,
};

pub(crate) use switch::{
    check_free, keep_records, move_in, put_back, remove_copies, set_aside, switch_in,
};

/// `{data_dir}/working/`.
pub const WORKING: &str = "working";
pub const OPERATION_TOML: &str = "operation.toml";
pub const PROGRESS_TXT: &str = "progress.txt";
/// The date's three files as they were, and the files the change takes away.
pub const REPLACED: &str = "replaced";
/// What a working folder's name ends in while it is being deleted.
const DONE: &str = ".done";

pub fn working_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(WORKING)
}

/// `{date}`, or `{date}_{batch}` for a change of one batch.
fn folder_name(date: Date, batch: Option<BatchId>) -> String {
    match batch {
        Some(batch) => format!("{date}_{}", batch.get()),
        None => date.to_string(),
    }
}

/// The date and batch a working folder's name gives; none for a name the program does not make.
fn parse_name(name: &str) -> Option<(Date, Option<BatchId>)> {
    let (date_part, batch) = match name.split_once('_') {
        Some((date, batch)) => {
            let number = batch.parse::<u8>().ok()?;
            (number.to_string() == batch).then_some(())?;
            (date, Some(BatchId::new(number)))
        }
        None => (name, None),
    };
    let date = date_part.parse::<Date>().ok()?;
    (date.to_string() == date_part).then_some((date, batch))
}

/// The working folders of `date` left in `data_dir`, by name.
pub fn working_of(data_dir: &Path, date: Date) -> Result<Vec<String>, StoreError> {
    Ok(folders_in(&working_dir(data_dir))?
        .into_iter()
        .filter(|name| parse_name(name).is_some_and(|(of, _)| of == date))
        .collect())
}

/// A change being carried out: its working folder, the date folder it switches into, and the files
/// of the date it takes away.
#[derive(Clone, Debug)]
pub struct Work {
    dir: PathBuf,
    date_dir: PathBuf,
    remove: Vec<String>,
    copy_out_to: Option<PathBuf>,
    operation: OperationKind,
}

impl Work {
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn date_dir(&self) -> &Path {
        &self.date_dir
    }

    /// The data folder the date folder is in.
    pub fn data_dir(&self) -> &Path {
        self.date_dir.parent().unwrap_or(&self.date_dir)
    }

    /// A line added to `progress.txt`.
    pub fn progress(&self, code: Code, fields: &[&str]) -> Result<(), StoreError> {
        progress::append(&self.dir, code, fields)
    }

    /// The six files of `next` written into the working folder, `day.toml` last, each replacing
    /// the one there whole.
    pub fn stage(&self, next: &Day) -> Result<(), StoreError> {
        let texts = texts(next);
        write_records(&self.dir, texts.iter().map(|(name, text)| (*name, text)))
    }

    /// Whether the change is a migration: its date is of an older format.
    pub(crate) fn migrates(&self) -> bool {
        self.operation == OperationKind::Migrate
    }

    /// Whether the change may have printed orders the date did not print before.
    pub(crate) fn prints_orders(&self) -> bool {
        self.operation.prints_orders()
    }

    /// The files written into the working folder so far, past `operation.toml` and `progress.txt`.
    pub fn written(&self) -> Result<Vec<String>, StoreError> {
        Ok(files_in(&self.dir)?
            .into_iter()
            .filter(|name| ![OPERATION_TOML, PROGRESS_TXT].contains(&name.as_str()))
            .collect())
    }

    pub(crate) fn remove(&self) -> &[String] {
        &self.remove
    }

    /// Whatever the change is, it takes the date's `pages.csv` away: it writes `label-pages.csv`.
    fn of(dir: PathBuf, date_dir: &Path, operation: &Operation) -> Self {
        let mut remove = operation.remove.clone();
        remove.push(PAGES_CSV.to_string());
        Work {
            dir,
            date_dir: date_dir.to_path_buf(),
            remove,
            copy_out_to: operation.copy_out_to.clone(),
            operation: operation.operation,
        }
    }

    /// Give the change up before its switch: the files it set aside put back, an undo's copies
    /// taken away, the working folder deleted. A change past its switch is saved, also when Windows
    /// said the rename failed: its working folder stays, to be finished.
    pub(crate) fn give_up(&self) -> Result<(), StoreError> {
        if has_switched(&self.dir) {
            return Ok(());
        }
        put_back(&self.dir, &self.date_dir)?;
        match &self.copy_out_to {
            Some(folder) => remove_copies(folder, &self.remove),
            None => Ok(()),
        }
    }
}

/// Start `operation` for the date folder `date_dir`: its working folder made, `operation.toml`
/// written and named in `progress.txt`, then its six files. A date with a change left unfinished
/// takes no other.
pub(crate) fn start(date_dir: &Path, operation: &Operation) -> Result<Work, StoreError> {
    let data_dir = date_dir.parent().unwrap_or(date_dir);
    if let Some(left) = working_of(data_dir, operation.date)?.into_iter().next() {
        return Err(StoreError::Unfinished {
            date: operation.date,
            folder: working_dir(data_dir).join(left),
        });
    }
    let dir = working_dir(data_dir).join(folder_name(operation.date, operation.batch));
    fs::create_dir_all(&dir).map_err(|e| StoreError::io(&dir, e))?;
    progress::append(&dir, Code::Started, &[operation.operation.code()])?;
    let seal = operation::write(&dir, operation)?;
    progress::append(&dir, Code::OperationWritten, &[&seal])?;
    write_records(&dir, operation.records.files())?;
    progress::append(&dir, Code::RecordsWritten, &[])?;
    Ok(Work::of(dir, date_dir, operation))
}

/// The files written into `dir` in this order, each through a temporary file and a rename.
pub(crate) fn write_records<'a>(
    dir: &Path,
    files: impl IntoIterator<Item = (&'a str, &'a String)>,
) -> Result<(), StoreError> {
    for (name, text) in files {
        write_replacing(&dir.join(name), text.as_bytes())?;
    }
    Ok(())
}

/// Delete a working folder whole; one already gone is fine. It is renamed first to a name no change
/// has, so a stop while its files go leaves no change to ask about.
pub(crate) fn remove_work(dir: &Path) -> Result<(), StoreError> {
    let done = dir.with_file_name(format!(
        "{}{DONE}",
        dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    let _ = remove_folder(&done);
    match fs::rename(dir, &done) {
        Ok(()) => remove_folder(&done),
        Err(_) => remove_folder(dir),
    }
}

/// Delete what a stop left of the working folders of finished changes.
fn remove_done(data_dir: &Path) -> Result<(), StoreError> {
    let working = working_dir(data_dir);
    for name in folders_in(&working)? {
        if (name.strip_suffix(DONE)).is_some_and(|name| parse_name(name).is_some()) {
            remove_folder(&working.join(name))?;
        }
    }
    Ok(())
}

fn remove_if_there(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StoreError::io(path, error)),
    }
}

fn remove_folder(dir: &Path) -> Result<(), StoreError> {
    match fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StoreError::io(dir, error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn a_working_folder_name_gives_its_date_and_batch() {
        let day = date(2026, 11, 23);
        assert_eq!(parse_name("2026-11-23"), Some((day, None)));
        assert_eq!(
            parse_name("2026-11-23_5"),
            Some((day, Some(BatchId::new(5))))
        );
        assert_eq!(folder_name(day, Some(BatchId::new(5))), "2026-11-23_5");
        for other in [
            "notes",
            "2026-11-23_x",
            "2026-11-23_",
            "2026-13-01",
            "2026-11-23 copy",
        ] {
            assert_eq!(parse_name(other), None, "{other}");
        }
    }
}
