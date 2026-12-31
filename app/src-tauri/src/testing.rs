//! A date saved for the app's tests: a batch committed through the store as a save does it.

use std::fs;
use std::path::PathBuf;

use packing_engine::ids::BatchId;
use packing_engine::record::BatchSaved;
use packing_store::{DateFiles, DateFolder, Operation, OperationKind, StoreError};

use crate::AppState;
use crate::commands::day::{RevertView, ShownBatch, overview, revert};

/// `saved` committed to `folder` at 09:12, each of its outputs written with its own name as bytes.
pub(crate) fn save(folder: &DateFolder, saved: BatchSaved) {
    let mut files = DateFiles::read(folder).unwrap();
    commit(&mut files, saved).unwrap();
}

/// `saved` committed to the date `files` holds, as [`save`] does.
pub(crate) fn commit(files: &mut DateFiles, saved: BatchSaved) -> Result<(), StoreError> {
    let mut next = files.day().clone();
    next.save_batch(
        saved.clone(),
        false,
        testkit::time("2026-10-07T09:12:00+07:00"),
    )
    .expect("a batch the date can take");
    let work = files.begin(Operation::new(OperationKind::Save, &next))?;
    for output in &saved.outputs {
        fs::write(work.dir().join(&output.file), output.file.as_bytes()).unwrap();
    }
    files.commit(&work, next).map(drop)
}

/// *Revert* pressed on `batch` as the Day screen shows it now.
pub(crate) fn revert_shown(
    state: &AppState,
    day: &str,
    batch: BatchId,
    save_to: Option<PathBuf>,
) -> Result<RevertView, String> {
    let overview = serde_json::to_value(overview(state, day)?).unwrap();
    let rows = overview["batches"].as_array().unwrap();
    let row = rows.iter().find(|row| row["batch"] == batch.get());
    let saved_at = row
        .map_or("", |row| row["saved_at"].as_str().unwrap())
        .to_string();
    revert(state, day, &ShownBatch { batch, saved_at }, save_to)
}
