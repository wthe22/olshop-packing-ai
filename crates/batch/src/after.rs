//! Steps 16 and 17 (05-after-save.md): the Sent mark, the Printed tick and the revert of the
//! newest live batch, each one commit of the date's files.

use std::path::PathBuf;

use packing_engine::ids::BatchId;
use packing_engine::record::Datetime;
use packing_store::{DateFiles, input_path};

use crate::BatchError;
use crate::reverted::{RevertedPdfs, drop_copies, save_copies};
use crate::summaries::delete_account_summaries;

/// A label group's *Sent* mark: set to now when **Print** opened its preview, or taken back.
/// A note only.
pub fn set_sent(
    files: &mut DateFiles,
    batch: BatchId,
    group: &str,
    sent: bool,
) -> Result<(), BatchError> {
    let mut next = files.day().clone();
    next.set_sent(batch, group, sent.then(Datetime::now))?;
    files.change(next)?;
    Ok(())
}

/// A label group's printed tick. A note only: nothing depends on it.
pub fn set_printed(
    files: &mut DateFiles,
    batch: BatchId,
    group: &str,
    printed: bool,
) -> Result<(), BatchError> {
    let mut next = files.day().clone();
    next.set_printed(batch, group, printed)?;
    files.change(next)?;
    Ok(())
}

/// The batch a revert undid, and the folder its PDFs were saved in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reverted {
    pub batch: BatchId,
    pub saved_to: Option<PathBuf>,
}

/// Revert the newest live batch: its input PDFs copied into a folder of their own when `pdfs`
/// says so, then the date's files written without it and its outputs moved aside, which the
/// commit deletes. A file Windows refuses to move stops it with the file named, and the date is
/// as before.
pub fn revert(files: &mut DateFiles, pdfs: RevertedPdfs) -> Result<Reverted, BatchError> {
    let folder = files.folder().clone();
    let mut next = files.day().clone();
    let batch = next.newest_live().ok_or(BatchError::NoBatch)?;
    let gone = next.revert(batch)?;
    let inputs: Vec<PathBuf> = gone
        .saved
        .inputs
        .iter()
        .map(|input| input_path(&folder, batch, input.pdf, &input.sha256))
        .collect();
    files.begin()?;
    let saved_to = match pdfs {
        RevertedPdfs::Save(into) => match save_copies(&into, folder.date(), batch, &inputs) {
            Ok(copies) => Some(copies),
            Err(error) => {
                files.discard()?;
                return Err(error.into());
            }
        },
        RevertedPdfs::Discard => None,
    };
    let committed = files
        .stage(&next)
        .and_then(|()| files.commit(next, &gone.output_files()));
    if let Err(error) = committed {
        saved_to.iter().for_each(|copies| drop_copies(copies));
        files.discard()?;
        return Err(error.into());
    }
    delete_account_summaries(folder.dir(), batch)?;
    Ok(Reverted { batch, saved_to })
}
