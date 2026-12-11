//! Steps 11–15 (04-save.md): the save written down whole in its `operation.toml`, then carried out
//! in its working folder — the inputs copied in by content, the group PDFs made, the date's files
//! written and checked — and committed. Nothing of the date changes before the switch; after it the
//! batch is saved, whatever a later move says.

use std::collections::BTreeSet;

use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{BatchSaved, Datetime, InputPdf, OutputFile};
use packing_engine::sorting::{SortedBatch, check_file_names};
use packing_pdf::worker::PdfWorker;
use packing_store::{
    Check, CheckedAccount, CopyIn, DateFiles, DateFolder, Day, MakePdf, Operation, OperationKind,
    PdfSource, StoreError, input_name,
};
use packing_verify::Findings;

use crate::carry::{Carried, Job, OnStop, SaveProgress, carry_and_commit};
use crate::reprinted::refuse_reprinted;
use crate::summaries::delete_account_summaries;
use crate::{BatchError, Draft};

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
    /// What failed after the switch (a move Windows refused): the batch is saved, and the next
    /// start asks to finish it.
    pub after_commit: Vec<StoreError>,
}

pub fn save(request: &SaveRequest<'_>, files: &mut DateFiles) -> Result<SaveOutcome, BatchError> {
    let day = files.day().clone();
    let draft = request.draft;
    let batch = number(draft, &day)?;
    draft.check_current(&day)?;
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
    let inputs = draft.inputs(&day);
    let sorted = draft.sorted(batch);
    let names: Vec<String> = sorted.groups.iter().map(|g| g.file.clone()).collect();
    check_file_names(&names).map_err(BatchError::FileName)?;

    let record = record_of(draft, &inputs, &sorted);
    let amends = draft.redo.is_some();
    if let Some(earlier) = day.live.get(&batch).filter(|_| amends) {
        let kept: BTreeSet<&OrderId> = record.orders.iter().map(|order| &order.order_id).collect();
        let left_out = earlier
            .saved
            .orders
            .iter()
            .map(|order| order.order_id.clone())
            .filter(|order_id| !kept.contains(order_id))
            .collect();
        refuse_reprinted(request.folder.data_dir(), &day, &left_out)?;
    }
    let mut next = day.clone();
    next.save_batch(record, amends, Datetime::now())?;
    let operation = operation_of(request, &day, &next, &inputs, &sorted);
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: Some(request.worker),
        operation: &operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: request.progress,
    };
    let mut after_commit = match carry_and_commit(&job, files, work, next)? {
        Carried::Findings(findings) => return Ok(SaveOutcome::Findings(findings)),
        Carried::Committed(after_commit) => after_commit,
    };
    if amends && let Err(error) = delete_account_summaries(request.folder.dir(), batch) {
        after_commit.push(error);
    }
    let record = files.day().live[&batch].saved.clone();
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

/// The batch as its files record it: the group PDFs named before they are made.
fn record_of(draft: &Draft, inputs: &[InputPdf], sorted: &SortedBatch) -> BatchSaved {
    let outputs = sorted
        .groups
        .iter()
        .map(|group| OutputFile {
            file: group.file.clone(),
            group: Some(group.code.clone()),
        })
        .collect();
    batch_saved(BatchFacts {
        batch: sorted.batch,
        inputs,
        rule_name: &draft.rule_name,
        plan: &draft.plan,
        copies: &draft.copies,
        orders: &draft.orders,
        sorted,
        outputs,
    })
}

/// The save written down whole: `next` as the date's files, each input copied in under the batch,
/// each group PDF's pages in plan order, and an amend's earlier files it no longer names.
fn operation_of(
    request: &SaveRequest<'_>,
    day: &Day,
    next: &Day,
    inputs: &[InputPdf],
    sorted: &SortedBatch,
) -> Operation {
    let (draft, batch) = (request.draft, sorted.batch);
    let input_files: Vec<String> = inputs
        .iter()
        .map(|input| input_name(batch, input.pdf, &input.sha256))
        .collect();
    let copy = draft
        .files
        .iter()
        .zip(inputs)
        .zip(&input_files)
        .map(|((file, input), name)| CopyIn {
            file: name.clone(),
            source: file.path.clone(),
            sha256: input.sha256.clone(),
            size: input.size,
        })
        .collect();
    let make = made_pdfs(draft, sorted, &input_files, day);
    let kind = match draft.redo {
        Some(_) => OperationKind::Amend,
        None => OperationKind::Save,
    };
    let mut operation = Operation::new(kind, next);
    operation.batch = Some(batch);
    operation.save_anyway = request.save_anyway;
    operation.remove = replaced(day, batch);
    operation.check = Check::Batch {
        batch,
        accounts: draft
            .accounts
            .iter()
            .map(|account| CheckedAccount {
                name: account.name.clone(),
                shops: account.shops.clone(),
            })
            .collect(),
    };
    operation.copy = copy;
    operation.make = make;
    operation
}

/// Each group PDF: its orders' pages in plan order, from the batch's inputs.
fn made_pdfs(
    draft: &Draft,
    sorted: &SortedBatch,
    input_files: &[String],
    day: &Day,
) -> Vec<MakePdf> {
    let sources: Vec<PdfSource> = input_files
        .iter()
        .map(|file| PdfSource {
            date: day.date,
            file: file.clone(),
        })
        .collect();
    sorted
        .groups
        .iter()
        .map(|group| MakePdf {
            file: group.file.clone(),
            pages: group
                .contents
                .iter()
                .flat_map(|block| &block.orders)
                .flat_map(|&at| {
                    let copy = &draft.copies[at];
                    let input = u32::try_from(copy.input).unwrap_or(u32::MAX);
                    (copy.page_start..=copy.page_end).map(move |page| [input, u32::from(page) - 1])
                })
                .collect(),
            sources: sources.clone(),
        })
        .collect()
}

/// An amend's earlier input PDFs and group PDFs, every one: set aside whole, a file of the same
/// name is put back as it was when the amend is discarded.
pub(crate) fn replaced(day: &Day, batch: BatchId) -> Vec<String> {
    let Some(earlier) = day.live.get(&batch) else {
        return Vec::new();
    };
    earlier
        .saved
        .inputs
        .iter()
        .map(|input| input_name(batch, input.pdf, &input.sha256))
        .chain(earlier.output_files())
        .collect()
}
