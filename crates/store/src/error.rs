use std::fmt;
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use crate::archive::NotArchivable;
use crate::day::Damage;

#[derive(Debug)]
pub enum StoreError {
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The date's files are damaged: it can be viewed, nothing is written to it.
    Damaged(Damage),
    /// A change the date does not allow; nothing was written.
    Rejected(String),
    /// `orders.csv` or `order-contents.toml` was changed outside the program or is missing, and
    /// the owner has not accepted it: nothing is written to the date.
    FilesChanged,
    /// Another copy of the app kept writing to the data folder longer than a write waits; the
    /// text says which copy.
    LockHeld { holder: String },
    /// Another copy of the app committed to the date after it was read: nothing was written.
    DateChanged { path: PathBuf },
    /// The copy of an input does not hash to what was read: the input is not stored.
    InputChanged { path: PathBuf },

    /// Windows refused to move a file, most often because a viewer has it open.
    FileInUse { path: PathBuf },
    /// The date is not archived, for this reason.
    NotArchivable(NotArchivable),
    /// A change of the date did not finish: it is resumed or discarded first.
    Unfinished { date: Date, folder: PathBuf },
}

impl StoreError {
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
            StoreError::Io { path, error } => write!(f, "{}: {error}", path.display()),
            StoreError::Damaged(damage) => write!(f, "the date's files are damaged: {damage}"),
            StoreError::Rejected(reason) => write!(f, "nothing was saved: {reason}"),
            StoreError::FilesChanged => f.write_str(
                "a file of the date was changed outside the program; choose on the Day screen first"
            ),
            StoreError::LockHeld { holder } => write!(
                f,
                "another copy of the app is still writing to the data folder ({holder}); try again in a moment"
            ),
            StoreError::DateChanged { path } => write!(
                f,
                "another copy of the app wrote to {} meanwhile; nothing was saved, try again",
                path.display()
            ),
            StoreError::InputChanged { path } => {
                write!(f, "{} changed while it was copied", path.display())
            }

            StoreError::FileInUse { path } => {
                write!(f, "{} is open in another program", path.display())
            }
            StoreError::NotArchivable(reason) => write!(f, "the date is not archived: {reason}"),
            StoreError::Unfinished { date, folder } => write!(
                f,
                "a change of {date} did not finish ({}); open Packing again to resume or discard it",
                folder.display()
            ),
        }
    }
}

impl std::error::Error for StoreError {}
