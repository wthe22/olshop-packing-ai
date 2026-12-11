//! A change that did not finish, asked about at start (save.md, *A change that did not finish*):
//! resumed from its `operation.toml` — before its switch carried out again whole, after it only
//! its files moved in — or discarded, the date put back as it was.

use std::path::Path;

use packing_pdf::worker::PdfWorker;
use packing_store::{
    DateFiles, DateFolder, StoreError, discard_unfinished, finish_unfinished, reopen_unfinished,
    unfinished,
};
use packing_verify::Findings;

use crate::BatchError;
use crate::carry::{Carried, Job, OnStop, SaveProgress, carry_and_commit};

pub struct ResumeRequest<'a> {
    /// None when the PDF library is not available: a change that makes PDFs then stops on it.
    pub worker: Option<&'a PdfWorker>,
    pub data_dir: &'a Path,
    /// The change's folder in `working/`.
    pub name: &'a str,
    /// *Save anyway*, chosen on the findings of an earlier resume of a save.
    pub save_anyway: bool,
    pub progress: &'a dyn Fn(SaveProgress),
}

#[derive(Debug)]
pub enum Resumed {
    Done {
        /// What failed after the switch: the change is saved, and asked about again.
        after_commit: Vec<StoreError>,
        /// PDFs the change made that could not be proven whole: the date shows them missing.
        left_out: Vec<String>,
    },
    /// The check found something: the change waits, to be saved anyway or discarded.
    Findings(Findings),
}

/// Resume the change in `request.name`, under the data folder's lock.
pub fn resume(request: &ResumeRequest<'_>) -> Result<Resumed, BatchError> {
    let left = unfinished(request.data_dir)?
        .into_iter()
        .find(|left| left.name == request.name)
        .ok_or_else(|| {
            StoreError::Rejected(format!("{} is not an unfinished change", request.name))
        })?;
    if left.switched {
        let finished = finish_unfinished(request.data_dir, request.name)?;
        return Ok(Resumed::Done {
            after_commit: Vec::new(),
            left_out: finished.left_out,
        });
    }
    let (work, operation) = reopen_unfinished(request.data_dir, request.name)?;
    let folder = DateFolder::new(request.data_dir, operation.date);
    let mut files = DateFiles::read(&folder, true)?;
    let next = operation.next_day()?;
    let job = Job {
        worker: request.worker,
        operation: &operation,
        save_anyway: request.save_anyway,
        on_stop: OnStop::Keep,
        progress: request.progress,
    };
    match carry_and_commit(&job, &mut files, work, next)? {
        Carried::Findings(findings) => Ok(Resumed::Findings(findings)),
        Carried::Committed(after_commit) => Ok(Resumed::Done {
            after_commit,
            left_out: Vec::new(),
        }),
    }
}

/// Discard the change in `name`, under the data folder's lock.
pub fn discard(data_dir: &Path, name: &str) -> Result<(), BatchError> {
    discard_unfinished(data_dir, name)?;
    Ok(())
}
