//! The outputs of the live batches, checked when a date opens (save.md, step 5): a missing one is
//! shown with **Restore**.

use std::path::Path;

use packing_engine::ids::BatchId;

use crate::day::Day;

/// An output of a live batch that is not in the date folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingOutput {
    pub batch: BatchId,
    pub file: String,
}

/// Every output of a live batch that is not there.
pub fn missing_outputs(date_dir: &Path, day: &Day) -> Vec<MissingOutput> {
    day.live
        .iter()
        .flat_map(|(batch, live)| {
            live.output_files()
                .into_iter()
                .filter(|file| !date_dir.join(file).is_file())
                .map(|file| MissingOutput {
                    batch: *batch,
                    file,
                })
        })
        .collect()
}
