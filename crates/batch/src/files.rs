//! The files chosen for a batch (step 3): each one's SHA-256, size, times and page count, and the
//! live batch of the date that read the same bytes — never the batch an amend redoes, whose own
//! files they may be. One file chosen twice is listed once. A file chosen from the date's own
//! inputs, named by batch, number and hash, keeps the name the record of that batch gives it.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use packing_engine::ids::BatchId;
use packing_engine::record::{Datetime, Sha256};
use packing_pdf::worker::PdfWorker;
use packing_pdf::{PdfError, read};
use packing_store::{DateFolder, Fold, StoreError, input_path, sha256_of};

use crate::BatchError;

#[derive(Clone, Debug, PartialEq)]
pub struct ChosenFile {
    pub path: PathBuf,
    /// The name it had where it was chosen.
    pub filename: String,
    pub sha256: Sha256,
    pub size: u64,
    pub page_count: u16,
    pub create_time: Datetime,
    pub modify_time: Datetime,
    /// The live batch of the date that read the same bytes, other than the one an amend redoes.
    pub used_in: Option<BatchId>,
}

/// The chosen files split by whether they open as a PDF, each list in the order chosen. A file that
/// does not open has no page count: its `page_count` is 0 and is never read.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedFiles {
    pub readable: Vec<ChosenFile>,
    pub unreadable: Vec<ChosenFile>,
}

impl CheckedFiles {
    /// The files to read, or the stop naming every file that does not open.
    pub fn to_read(self) -> Result<Vec<ChosenFile>, BatchError> {
        if self.unreadable.is_empty() {
            return Ok(self.readable);
        }
        Err(BatchError::Unreadable {
            files: self
                .unreadable
                .into_iter()
                .map(|file| file.filename)
                .collect(),
        })
    }
}

/// The files at `paths` for a batch on `fold`'s date, kept in `folder`; `redo` is the batch an
/// amend redoes. Every file that does not open as a PDF stops it.
pub fn check_files(
    worker: &PdfWorker,
    paths: &[PathBuf],
    folder: &DateFolder,
    fold: &Fold,
    redo: Option<BatchId>,
) -> Result<Vec<ChosenFile>, BatchError> {
    look_at_files(worker, paths, folder, fold, redo)?.to_read()
}

/// As [`check_files`], with the files that do not open as a PDF listed apart.
pub fn look_at_files(
    worker: &PdfWorker,
    paths: &[PathBuf],
    folder: &DateFolder,
    fold: &Fold,
    redo: Option<BatchId>,
) -> Result<CheckedFiles, BatchError> {
    let mut files: Vec<ChosenFile> = Vec::new();
    for path in paths {
        let sha256 = sha256_of(path)?;
        if files.iter().any(|file| file.sha256 == sha256) {
            continue;
        }
        let meta = fs::metadata(path).map_err(|error| StoreError::Io {
            path: path.clone(),
            error,
        })?;
        let recorded = recorded_name(fold, folder, path, &sha256);
        files.push(ChosenFile {
            path: path.clone(),
            filename: recorded.unwrap_or_else(|| {
                path.file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
            }),
            used_in: used_in(fold, &sha256, redo),
            sha256,
            size: meta.len(),
            page_count: 0,
            create_time: time(meta.created().ok()),
            modify_time: time(meta.modified().ok()),
        });
    }
    let paths: Vec<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    let counts = worker.run(move |pdfium| {
        paths
            .iter()
            .map(|path| match read::open(pdfium, path) {
                Ok(opened) => Ok(Some(opened.pages)),
                Err(PdfError::Open { .. }) => Ok(None),
                Err(error) => Err(error),
            })
            .collect::<Result<Vec<_>, PdfError>>()
    })??;
    let mut checked = CheckedFiles {
        readable: Vec::new(),
        unreadable: Vec::new(),
    };
    for (mut file, pages) in files.into_iter().zip(counts) {
        match pages {
            Some(pages) => {
                file.page_count = u16::try_from(pages).unwrap_or(u16::MAX);
                checked.readable.push(file);
            }
            None => checked.unreadable.push(file),
        }
    }
    Ok(checked)
}

/// The name a live batch's record gives the bytes `sha256` when `path` is that batch's stored input.
fn recorded_name(fold: &Fold, folder: &DateFolder, path: &Path, sha256: &Sha256) -> Option<String> {
    fold.live.iter().find_map(|(batch, live)| {
        live.saved
            .inputs
            .iter()
            .find(|input| {
                input.sha256 == *sha256 && path == input_path(folder, *batch, input.pdf, sha256)
            })
            .map(|input| input.filename.clone())
    })
}

/// The live batch other than `redo` whose inputs hold these bytes.
pub(crate) fn used_in(fold: &Fold, sha256: &Sha256, redo: Option<BatchId>) -> Option<BatchId> {
    fold.live
        .iter()
        .filter(|(batch, _)| Some(**batch) != redo)
        .find(|(_, live)| live.saved.inputs.iter().any(|i| i.sha256 == *sha256))
        .map(|(batch, _)| *batch)
}

/// A file time on the PC's clock, to the second; the Unix epoch when the system gives none.
fn time(system: Option<SystemTime>) -> Datetime {
    let second = system
        .and_then(|time| Timestamp::try_from(time).ok())
        .map_or(0, |stamp| stamp.as_second());
    let stamp = Timestamp::from_second(second).unwrap_or(Timestamp::UNIX_EPOCH);
    Datetime::from(stamp.to_zoned(TimeZone::system()))
}
