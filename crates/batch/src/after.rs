//! Steps 16 and 17 (05-after-save.md): the Sent mark, the Printed tick and the revert of the
//! newest live batch. Each one change of the date, and each gives back what failed after its switch:
//! the change is saved.

use std::path::PathBuf;

use packing_engine::ids::BatchId;
use packing_engine::record::Datetime;
use packing_store::{DateFiles, Operation, OperationKind, StoreError};

use crate::BatchError;
use crate::carry::{Carried, Job, OnStop, carry_and_commit};
use crate::reverted::{RevertedPdfs, free_folder};
use crate::save::replaced;

/// A label group's *Sent* mark: set to now when **Print** opened its preview, or taken back.
/// A note only.
pub fn set_sent(
    files: &mut DateFiles,
    batch: BatchId,
    group: &str,
    sent: bool,
) -> Result<Vec<StoreError>, BatchError> {
    let mut next = files.day().clone();
    next.set_sent(batch, group, sent.then(Datetime::now))?;
    Ok(files.change(OperationKind::Mark, next)?)
}

/// A label group's printed tick. A note only: nothing depends on it.
pub fn set_printed(
    files: &mut DateFiles,
    batch: BatchId,
    group: &str,
    printed: bool,
) -> Result<Vec<StoreError>, BatchError> {
    let mut next = files.day().clone();
    next.set_printed(batch, group, printed)?;
    Ok(files.change(OperationKind::Mark, next)?)
}

/// The batch a revert undid, and the folder its PDFs were saved in.
#[derive(Debug)]
pub struct Reverted {
    pub batch: BatchId,
    pub saved_to: Option<PathBuf>,
    pub after_commit: Vec<StoreError>,
}

/// Revert the newest live batch: its input PDFs copied into a folder of their own when `pdfs`
/// says so, then the date's files written without it — its inputs no other batch uses with them,
/// so their numbers are free again — and its input PDFs and group PDFs taken away. A file Windows
/// refuses to move stops it with the file named, and the date is as before.
pub fn revert(files: &mut DateFiles, pdfs: RevertedPdfs) -> Result<Reverted, BatchError> {
    let folder = files.folder().clone();
    let mut next = files.day().clone();
    let batch = next.newest_live().ok_or(BatchError::NoBatch)?;
    let remove = replaced(files.day(), batch);
    next.revert(batch)?;
    let mut operation = Operation::new(OperationKind::Undo, &next);
    operation.batch = Some(batch);
    operation.remove = remove;
    operation.copy_out_to = match pdfs {
        RevertedPdfs::Save(into) => Some(free_folder(&into, folder.date(), batch)),
        RevertedPdfs::Discard => None,
    };
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: None,
        operation: &operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: &|_| {},
    };
    let after_commit = match carry_and_commit(&job, files, work, next)? {
        Carried::Committed(after_commit) => after_commit,
        Carried::Findings(_) => unreachable!("an undo has no check"),
    };
    Ok(Reverted {
        batch,
        saved_to: operation.copy_out_to,
        after_commit,
    })
}
