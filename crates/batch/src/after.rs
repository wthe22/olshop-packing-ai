//! Steps 16 and 17 (05-after-save.md): the Sent mark, the Printed tick and the revert of the
//! newest live batch; and Check data's legacy order written into older batches. Each one commit
//! of the date's files.

use std::path::PathBuf;

use packing_engine::ids::BatchId;
use packing_engine::label_order::LabelOrder;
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

/// The live batches saved with no label order (before v0.10), which print in the legacy order.
pub fn without_label_order(files: &DateFiles) -> Vec<BatchId> {
    let live = &files.day().live;
    live.iter()
        .filter(|(_, batch)| batch.saved.sort_rule.label_order.is_none())
        .map(|(&batch, _)| batch)
        .collect()
}

/// Check data's **Fix**: the legacy order written into each of those batches, so each keeps
/// printing as before. Nothing is written when every batch has its order.
pub fn write_legacy_orders(files: &mut DateFiles) -> Result<(), BatchError> {
    if without_label_order(files).is_empty() {
        return Ok(());
    }
    let mut next = files.day().clone();
    for live in next.live.values_mut() {
        let order = &mut live.saved.sort_rule.label_order;
        order.get_or_insert_with(LabelOrder::legacy);
    }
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
