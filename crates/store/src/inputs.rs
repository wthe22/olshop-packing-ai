//! The inputs: each label download stored in the date folder under the batch that names it, by its
//! content (04-save.md, step 11), and checked when a date opens.

use std::fs;
use std::path::{Path, PathBuf};

use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::Sha256;

use crate::StoreError;
use crate::date::DateFolder;
use crate::day::Day;
use crate::files::{move_file, sha256_of};
use crate::working::CopyIn;

/// `{batch} Input {pdf} {short hash}.pdf`, the number in two digits, so a file list sorted by name
/// shows a batch's inputs beside its outputs, in the order they were first read.
pub fn input_path(folder: &DateFolder, batch: BatchId, pdf: PdfId, sha256: &Sha256) -> PathBuf {
    folder.dir().join(input_name(batch, pdf, sha256))
}

pub fn input_name(batch: BatchId, pdf: PdfId, sha256: &Sha256) -> String {
    format!(
        "{} Input {:02} {}.pdf",
        batch.get(),
        pdf.get(),
        sha256.short()
    )
}

/// Whether `name` is written as a stored input PDF is: `{batch} Input {pdf} {short hash}.pdf`.
pub fn is_input_name(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".pdf") else {
        return false;
    };
    let parts: Vec<&str> = stem.split(' ').collect();
    matches!(parts.as_slice(), [batch, "Input", pdf, short]
        if batch.parse::<u8>().is_ok() && pdf.parse::<u8>().is_ok() && short.len() == 12)
}

/// Whether `name` is a stored input PDF the date's records name: `{batch} Input {pdf} {short hash}.pdf`
/// of an input of `day`, live or not. A copy under another name is not.
pub fn is_known_input(name: &str, day: &Day) -> bool {
    let Some(stem) = name.strip_suffix(".pdf") else {
        return false;
    };
    let parts: Vec<&str> = stem.split(' ').collect();
    let [batch, "Input", pdf, _] = parts.as_slice() else {
        return false;
    };
    let (Ok(batch), Ok(pdf)) = (batch.parse::<u8>(), pdf.parse::<u8>()) else {
        return false;
    };
    let pdf = PdfId::new(pdf);
    day.inputs
        .get(&pdf)
        .is_some_and(|input| name == input_name(BatchId::new(batch), pdf, &input.sha256))
}

/// The file names of the live batches' inputs.
pub fn live_inputs(day: &Day) -> Vec<String> {
    day.live
        .iter()
        .flat_map(|(batch, live)| {
            live.saved
                .inputs
                .iter()
                .map(|input| input_name(*batch, input.pdf, &input.sha256))
        })
        .collect()
}

/// Copy an input PDF into `dir` as `copy.file` unless a whole copy is there: copied to a `.tmp`
/// file, synced, hashed and renamed. A source whose bytes are not the ones read is not copied.
pub fn copy_in(copy: &CopyIn, dir: &Path) -> Result<(), StoreError> {
    let target = dir.join(&copy.file);
    let source = copy.source.as_path();
    // The stored input itself, changed since it was read, is kept as it is: only warned about.
    if target.is_file() && (target == source || sha256_of(&target)? == copy.sha256) {
        return Ok(());
    }
    let changed = || StoreError::InputChanged {
        path: source.to_path_buf(),
    };
    let size = fs::metadata(source)
        .map_err(|e| StoreError::io(source, e))?
        .len();
    if size != copy.size {
        return Err(changed());
    }
    let temporary = dir.join(format!("{}.tmp", copy.file));
    let mut from = fs::File::open(source).map_err(|e| StoreError::io(source, e))?;
    let mut to = fs::File::create(&temporary).map_err(|e| StoreError::io(&temporary, e))?;
    std::io::copy(&mut from, &mut to)
        .and_then(|_| to.sync_all())
        .map_err(|e| StoreError::io(&temporary, e))?;
    drop(to);
    if sha256_of(&temporary)? != copy.sha256 {
        let _ = fs::remove_file(&temporary);
        return Err(changed());
    }
    move_file(&temporary, &target)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputState {
    Missing,
    Changed,
}

/// An input of a live batch that is missing, which amend, reprint and restore stop on, or changed
/// since it was saved, which is warned about and used as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputProblem {
    pub batch: BatchId,
    pub pdf: PdfId,
    pub filename: String,
    pub state: InputState,
}

/// Every input of a live batch, hashed and compared with its record.
pub fn check_inputs(folder: &DateFolder, day: &Day) -> Result<Vec<InputProblem>, StoreError> {
    let mut problems = Vec::new();
    for (batch, live) in &day.live {
        for input in &live.saved.inputs {
            let path = input_path(folder, *batch, input.pdf, &input.sha256);
            let state = if !path.is_file() {
                Some(InputState::Missing)
            } else if sha256_of(&path)? != input.sha256 {
                Some(InputState::Changed)
            } else {
                None
            };
            if let Some(state) = state {
                problems.push(InputProblem {
                    batch: *batch,
                    pdf: input.pdf,
                    filename: input.filename.clone(),
                    state,
                });
            }
        }
    }
    Ok(problems)
}
