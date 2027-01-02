use std::fmt;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::text::windows_sentence;
use packing_engine::workflows::WorkflowsError;

use crate::archive::NotArchivable;
use crate::day::Damage;

#[derive(Debug)]
pub enum StoreError {
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The data folder is not where it was.
    NoDataFolder(PathBuf),
    /// The date's files are damaged: it can be viewed, nothing is written to it.
    Damaged(Damage),
    /// A change the date does not allow; nothing was written.
    Rejected(String),
    /// `label-pages.csv`, `order-contents.csv` or `problems.toml` is missing: nothing is written to the
    /// date until it is back.
    FilesChanged,
    /// A file of the date is of a newer minor version: it reads, and a write would drop what this
    /// copy does not know.
    SavedByNewer,
    /// Another copy of the app kept writing to the data folder longer than a write waits; the
    /// text says which copy, where that could be read.
    LockHeld { holder: Option<String> },
    /// Another copy of the app committed to the date after it was read: nothing was written.
    DateChanged,
    /// The copy of an input does not hash to what was read: the input is not stored.
    InputChanged { path: PathBuf },

    /// Windows refused to move a file, most often because a viewer has it open.
    FileInUse { path: PathBuf },
    /// The date is not archived, for this reason.
    NotArchivable(NotArchivable),
    /// A change of the date did not finish: it is resumed or discarded first.
    Unfinished { date: Date, folder: PathBuf },
    /// `app.toml` does not read, or is of a newer format: it is not written over.
    AppToml(WorkflowsError),
    /// The change is saved, and the reminders it prints were not marked found, for this reason.
    Reminders(Box<StoreError>),
}

impl StoreError {
    /// The error of the file at `path` when Windows refuses to move, open or replace it: in use, or
    /// any other.
    pub fn refused(path: &Path, error: std::io::Error) -> Self {
        let in_use = error.kind() == std::io::ErrorKind::PermissionDenied
            || error.raw_os_error() == Some(32);
        match in_use {
            true => StoreError::FileInUse {
                path: path.to_path_buf(),
            },
            false => StoreError::io(path, error),
        }
    }

    pub(crate) fn io(path: &Path, error: std::io::Error) -> Self {
        StoreError::Io {
            path: path.to_path_buf(),
            error,
        }
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Io { path, error } => {
                write!(
                    f,
                    "Cannot use {}: {}.",
                    path.display(),
                    windows_sentence(error)
                )
            }
            StoreError::NoDataFolder(path) => write!(
                f,
                "The data folder {} was not found, so nothing was changed. Put it back or connect its \
                 drive, then try again.",
                path.display()
            ),
            StoreError::Damaged(damage) => write!(f, "The date's files are damaged: {damage}"),
            StoreError::Rejected(reason) => write!(f, "Nothing was saved: {reason}."),
            StoreError::FilesChanged => f.write_str(
                "Nothing was saved: a data file of this date is missing. Put it back, then try again.",
            ),
            StoreError::SavedByNewer => f.write_str(
                "Nothing was saved: a newer version of the app changed this date. Update the app, \
                 then try again.",
            ),
            StoreError::LockHeld { holder } => {
                let named =
                    (holder.as_ref()).map_or_else(String::new, |holder| format!(" ({holder})"));
                write!(
                    f,
                    "Another copy of the app{named} is still saving to the data folder, so nothing \
                     was changed. Try again in a moment."
                )
            }
            StoreError::DateChanged => f.write_str(
                "Nothing was saved: this date was changed at the same time, by another copy of the app or outside it. Try again.",
            ),
            StoreError::InputChanged { path } => {
                write!(
                    f,
                    "{} changed while it was copied. Try again.",
                    path.display()
                )
            }

            StoreError::FileInUse { path } => {
                write!(
                    f,
                    "{} is open in another program. Close it and try again.",
                    path.display()
                )
            }
            StoreError::NotArchivable(reason) => write!(f, "Nothing was deleted: {reason}."),
            StoreError::Unfinished { date, .. } => write!(
                f,
                "The last operation on {} did not finish. Complete it first.",
                date.strftime("%a, %-d %b %Y")
            ),
            StoreError::AppToml(error) => error.fmt(f),
            StoreError::Reminders(error) => {
                write!(f, "Saved, but Reminders could not be updated. {error}")
            }
        }
    }
}

impl std::error::Error for StoreError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_io_error_ends_in_windows_sentence_without_its_number() {
        let day_toml = Path::new(r"D:\packing-data\2026\2026-10\2026-10-07\day.toml");
        let denied = StoreError::io(day_toml, std::io::Error::from_raw_os_error(5));
        assert_eq!(
            denied.to_string(),
            r"Cannot use D:\packing-data\2026\2026-10\2026-10-07\day.toml: Access is denied."
        );
        let ours = StoreError::io(day_toml, std::io::Error::other("the file ends early"));
        assert!(
            ours.to_string().ends_with("day.toml: the file ends early."),
            "{ours}"
        );
    }
}
