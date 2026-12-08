//! Steps 11–15 (04-save.md): the inputs stored by content, the outputs and the date's files
//! written into `.partial/`, verified, then committed. Nothing of the date changes before the
//! commit; after it the batch is saved, whatever a later move says.

use std::path::PathBuf;

use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::ids::BatchId;
use packing_engine::record::{BatchSaved, Datetime, InputPdf, SavedFinding, input_shops};
use packing_engine::sorting::{SortedBatch, check_file_names};
use packing_pdf::summary_pdf::{SummaryFacts, write_summary};
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, DateFolder, Day, StoreError, input_path, partial_dir, store_input};
use packing_verify::{BatchCheck, Findings, verify_batch};

use crate::summaries::{delete_account_summaries, for_verifier};
use crate::written::{copy_pages, described, partial};
use crate::{BatchError, Draft};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStage {
    CopyingInputs,
    Writing,
    Verifying,
    Saving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveProgress {
    pub stage: SaveStage,
    pub done: usize,
    pub total: usize,
}

pub struct SaveRequest<'a> {
    pub worker: &'a PdfWorker,
    pub folder: &'a DateFolder,
    pub draft: &'a Draft,
    /// *Save anyway*: the verifier's findings go into the batch's files, and it is saved.
    pub save_anyway: bool,
    /// The app version the summary PDF prints.
    pub app: &'a str,
    pub progress: &'a dyn Fn(SaveProgress),
}

#[derive(Debug)]
pub enum SaveOutcome {
    Saved(Box<Saved>),
    /// The verifier found something and *Save anyway* was not chosen: nothing was saved.
    Findings(Findings),
}

#[derive(Debug)]
pub struct Saved {
    pub record: BatchSaved,
    /// What failed after the commit (a move Windows refused, a view): the batch is saved, and the
    /// next open settles it.
    pub after_commit: Vec<StoreError>,
}

pub fn save(request: &SaveRequest<'_>, files: &mut DateFiles) -> Result<SaveOutcome, BatchError> {
    let dir = request.folder.dir();
    let day = files.day().clone();
    let batch = number(request.draft, &day)?;
    request.draft.check_current(&day)?;
    let draft = request.draft;
    if let Some(&at) = draft
        .orders
        .kept
        .iter()
        .find(|&&at| draft.copies[at].account.is_none())
    {
        return Err(BatchError::NoAccount {
            order_id: draft.copies[at].order_id.clone(),
        });
    }
    let progress = |stage, done, total| (request.progress)(SaveProgress { stage, done, total });

    progress(SaveStage::CopyingInputs, 0, request.draft.files.len());
    let inputs = store_inputs(request.draft, request.folder, batch, &day)?;
    let sorted = request.draft.sorted(batch);
    let mut names: Vec<String> = sorted.groups.iter().map(|g| g.file.clone()).collect();
    names.push(sorted.summary_file());
    check_file_names(&names).map_err(BatchError::FileName)?;

    files.begin()?;
    let amends = draft.redo.is_some();
    let written = write_outputs(request, &inputs, &sorted, &day, &progress).and_then(|record| {
        let mut next = day.clone();
        next.save_batch(record.clone(), amends, Datetime::now())?;
        files.stage(&next)?;
        Ok((record, next))
    });
    let (mut record, mut next) = match written {
        Ok(written) => written,
        Err(error) => {
            files.discard()?;
            return Err(error);
        }
    };

    progress(SaveStage::Verifying, 0, 1);
    let findings = verify_batch(&BatchCheck {
        date_dir: dir,
        partial_dir: &partial_dir(dir),
        batch: batch.get(),
        accounts: &for_verifier(&request.draft.accounts),
    });
    if !findings.is_clean() {
        if !request.save_anyway {
            files.discard()?;
            return Ok(SaveOutcome::Findings(findings));
        }
        record
            .errors
            .extend(findings.errors.iter().map(|text| verifier(text)));
        record
            .warnings
            .extend(findings.warnings.iter().map(|text| verifier(text)));
        next = day.clone();
        let staged = next
            .save_batch(record.clone(), amends, Datetime::now())
            .and_then(|()| files.stage(&next));
        if let Err(error) = staged {
            files.discard()?;
            return Err(error.into());
        }
    }

    progress(SaveStage::Saving, 0, 1);
    let replaced = match amends {
        true => day.live[&batch].output_files(),
        false => Vec::new(),
    };
    let mut after_commit = files.commit(next, &replaced)?;
    if amends && let Err(error) = delete_account_summaries(dir, batch) {
        after_commit.push(error);
    }
    Ok(SaveOutcome::Saved(Box::new(Saved {
        record,
        after_commit,
    })))
}

/// The draft's number on the date as it is now: an amend's batch must still be the newest.
fn number(draft: &Draft, day: &Day) -> Result<BatchId, BatchError> {
    match draft.redo {
        Some(batch) if day.newest_live() != Some(batch) => Err(BatchError::NotNewest),
        _ => Ok(draft.batch(day)),
    }
}

/// Step 11: each input in the date folder under `batch`, by its content, as it was read.
fn store_inputs(
    draft: &Draft,
    folder: &DateFolder,
    batch: BatchId,
    day: &Day,
) -> Result<Vec<InputPdf>, BatchError> {
    let inputs = draft.inputs(day);
    for (file, input) in draft.files.iter().zip(&inputs) {
        let stored = store_input(folder, batch, input.pdf, &file.path)?;
        if stored.sha256 != input.sha256 || stored.size != input.size {
            return Err(BatchError::FileChanged {
                file: file.filename.clone(),
            });
        }
    }
    Ok(inputs)
}

/// Step 12: the group PDFs, in plan order, each order's pages copied from the inputs; the record;
/// then the summary PDF from it.
fn write_outputs(
    request: &SaveRequest<'_>,
    inputs: &[InputPdf],
    sorted: &SortedBatch,
    day: &Day,
    progress: &dyn Fn(SaveStage, usize, usize),
) -> Result<BatchSaved, BatchError> {
    let dir = request.folder.dir();
    let partial = partial(dir)?;
    let draft = request.draft;
    let sources: Vec<PathBuf> = inputs
        .iter()
        .map(|i| input_path(request.folder, sorted.batch, i.pdf, &i.sha256))
        .collect();
    let mut outputs = Vec::new();
    let total = sorted.groups.len() + 1;
    for (done, group) in sorted.groups.iter().enumerate() {
        progress(SaveStage::Writing, done, total);
        let pages: Vec<(usize, usize)> = group
            .contents
            .iter()
            .flat_map(|block| &block.orders)
            .flat_map(|&at| {
                let copy = &draft.copies[at];
                (copy.page_start..=copy.page_end).map(move |p| (copy.input, p as usize - 1))
            })
            .collect();
        let out = partial.join(&group.file);
        copy_pages(request.worker, sources.clone(), pages, out.clone())?;
        outputs.push(described(&out, Some(&group.code)));
    }
    let mut record = batch_saved(BatchFacts {
        batch: sorted.batch,
        inputs,
        rule_name: &draft.rule_name,
        plan: &draft.plan,
        copies: &draft.copies,
        orders: &draft.orders,
        sorted,
        outputs,
    });

    progress(SaveStage::Writing, total - 1, total);
    let out = partial.join(sorted.summary_file());
    let target = out.clone();
    let (date, app) = (day.date, request.app.to_string());
    let printed = jiff::Zoned::now().strftime("%H:%M").to_string();
    let snapshot = record.clone();
    let input_shops = input_shops([&snapshot]);
    let couriers = draft.couriers.clone();
    let accounts = draft.accounts.clone();
    request.worker.run(move |pdfium| {
        write_summary(
            pdfium,
            &target,
            &SummaryFacts {
                date,
                record: &snapshot,
                account: None,
                app: &app,
                couriers: &couriers,
                accounts: &accounts,
                input_shops: &input_shops,
            },
            &printed,
        )
    })??;
    record.outputs.push(described(&out, None));
    Ok(record)
}

/// A finding of the verifier as the batch keeps it when saved anyway.
fn verifier(text: &str) -> SavedFinding {
    SavedFinding {
        pdf: None,
        text: text.to_string(),
    }
}
