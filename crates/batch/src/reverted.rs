//! The copies of a reverted batch's input PDFs the owner chose to save (05-after-save.md, step 17):
//! copied before the revert's switch into a new folder `{date} batch {n} reverted {hh.mm}` of the
//! folder the owner picked. Nothing reads them again.

use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::ids::BatchId;

/// What a revert does with the batch's input PDFs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevertedPdfs {
    /// Copied, before the batch leaves the date, into a new folder of this one.
    Save(PathBuf),
    Discard,
}

/// `2026-11-20 batch 2 reverted 14.05`, or with ` (2)`, ` (3)` after it when that folder is there.
pub(crate) fn free_folder(into: &Path, date: Date, batch: BatchId) -> PathBuf {
    let name = format!(
        "{date} batch {batch} reverted {}",
        jiff::Zoned::now().strftime("%H.%M")
    );
    let mut folder = into.join(&name);
    let mut n = 2;
    while folder.exists() {
        folder = into.join(format!("{name} ({n})"));
        n += 1;
    }
    folder
}
