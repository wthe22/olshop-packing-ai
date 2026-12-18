//! The files chosen for a batch (step 3): each one's SHA-256, size, times and page count, and the
//! live batch of the date that read the same bytes — never the batch an amend redoes, whose own
//! files they may be. One path chosen twice is listed once; two paths of the same bytes are both
//! listed, and only the first is read. A file that does not open says why. A file chosen from the
//! date's own inputs, named by batch, number and hash, keeps the name the record of that batch
//! gives it.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use packing_engine::ids::BatchId;
use packing_engine::record::{Datetime, Sha256};
use packing_pdf::worker::PdfWorker;
use packing_pdf::{PdfError, read};
use packing_store::{DateFolder, Day, StoreError, input_path, sha256_of};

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

/// Why a chosen file does not open as a PDF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileProblem {
    /// Its first bytes are not a PDF's.
    NotPdf,
    /// It asks for a password.
    Locked,
    /// It starts as a PDF but does not open: damaged, or still downloading.
    Damaged,
}

/// A chosen file that does not open, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct UnreadableFile {
    pub file: ChosenFile,
    pub problem: FileProblem,
}

/// The chosen files split by whether they open as a PDF, each list in the order chosen. A file that
/// does not open has no page count: its `page_count` is 0 and is never read.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedFiles {
    pub readable: Vec<ChosenFile>,
    pub unreadable: Vec<UnreadableFile>,
}

impl CheckedFiles {
    /// The files to read, the bytes of each once, or the stop naming every file that does not open.
    pub fn to_read(self) -> Result<Vec<ChosenFile>, BatchError> {
        if !self.unreadable.is_empty() {
            return Err(BatchError::Unreadable {
                files: (self.unreadable.into_iter())
                    .map(|unreadable| unreadable.file.filename)
                    .collect(),
            });
        }
        let mut files: Vec<ChosenFile> = Vec::new();
        for file in self.readable {
            if !files.iter().any(|read| read.sha256 == file.sha256) {
                files.push(file);
            }
        }
        Ok(files)
    }
}

/// The files at `paths` for a batch on `day`'s date, kept in `folder`; `redo` is the batch an
/// amend redoes. Every file that does not open as a PDF stops it.
pub fn check_files(
    worker: &PdfWorker,
    paths: &[PathBuf],
    folder: &DateFolder,
    day: &Day,
    redo: Option<BatchId>,
) -> Result<Vec<ChosenFile>, BatchError> {
    look_at_files(worker, paths, folder, day, redo)?.to_read()
}

/// As [`check_files`], with the files that do not open as a PDF listed apart.
pub fn look_at_files(
    worker: &PdfWorker,
    paths: &[PathBuf],
    folder: &DateFolder,
    day: &Day,
    redo: Option<BatchId>,
) -> Result<CheckedFiles, BatchError> {
    let mut files: Vec<ChosenFile> = Vec::new();
    for path in paths {
        if files.iter().any(|file| &file.path == path) {
            continue;
        }
        let sha256 = sha256_of(path)?;
        let meta = fs::metadata(path).map_err(|error| StoreError::Io {
            path: path.clone(),
            error,
        })?;
        let recorded = recorded_name(day, folder, path, &sha256);
        files.push(ChosenFile {
            path: path.clone(),
            filename: recorded.unwrap_or_else(|| {
                path.file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
            }),
            used_in: used_in(day, &sha256, redo),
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
                Ok(opened) => Ok(Ok(opened.pages)),
                Err(PdfError::Open { message, .. }) => Ok(Err(problem_of(path, &message))),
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
            Ok(pages) => {
                file.page_count = u16::try_from(pages).unwrap_or(u16::MAX);
                checked.readable.push(file);
            }
            Err(problem) => checked.unreadable.push(UnreadableFile { file, problem }),
        }
    }
    Ok(checked)
}

/// Why the file at `path` did not open, PDFium having said `message`: a PDF's first kilobyte holds
/// `%PDF-`.
fn problem_of(path: &Path, message: &str) -> FileProblem {
    let mut head = Vec::new();
    let starts_as_pdf = fs::File::open(path)
        .and_then(|file| file.take(1024).read_to_end(&mut head))
        .is_ok_and(|_| head.windows(5).any(|window| window == b"%PDF-"));
    if !starts_as_pdf {
        FileProblem::NotPdf
    } else if message.contains("Password") {
        FileProblem::Locked
    } else {
        FileProblem::Damaged
    }
}

/// The name a live batch's record gives the bytes `sha256` when `path` is that batch's stored input.
fn recorded_name(day: &Day, folder: &DateFolder, path: &Path, sha256: &Sha256) -> Option<String> {
    day.live.iter().find_map(|(batch, live)| {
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
pub(crate) fn used_in(day: &Day, sha256: &Sha256, redo: Option<BatchId>) -> Option<BatchId> {
    day.live
        .iter()
        .filter(|(batch, _)| Some(**batch) != redo)
        .find(|(_, live)| live.saved.inputs.iter().any(|i| i.sha256 == *sha256))
        .map(|(batch, _)| *batch)
}

/// A file's size, and when it was made and last changed; none known (a file not there): 0 and the
/// Unix epoch.
pub(crate) fn size_and_times(path: &Path) -> (u64, Datetime, Datetime) {
    match std::fs::metadata(path) {
        Ok(meta) => (
            meta.len(),
            time(meta.created().ok()),
            time(meta.modified().ok()),
        ),
        Err(_) => (0, time(None), time(None)),
    }
}

/// A file time on the PC's clock, to the second; the Unix epoch when the system gives none.
fn time(system: Option<SystemTime>) -> Datetime {
    let second = system
        .and_then(|time| Timestamp::try_from(time).ok())
        .map_or(0, |stamp| stamp.as_second());
    let stamp = Timestamp::from_second(second).unwrap_or(Timestamp::UNIX_EPOCH);
    Datetime::from(stamp.to_zoned(TimeZone::system()))
}
