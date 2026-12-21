//! Check data (05-after-save.md step 21): each live batch's stored inputs read again with today's
//! `parser.toml`, as a new batch reads them, nothing typed or chosen. **Check** lists what reads
//! otherwise and writes nothing; **Fix** writes the values found into the pages as they were saved
//! ([`corrected`]): never a group, an output page or a PDF. The migration of a date of 3.x reads its
//! inputs the same way to fill what 3.x never held ([`fill_from_inputs`]).

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Sender};
use std::thread;

use packing_engine::accounts::{Account, NO_ACCOUNT, OrderAccount};
use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::copies::Given;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::BatchSaved;
use packing_engine::workflows::Workflows;
use packing_pdf::worker::{PdfWorker, Progress};
use packing_pdf::{PdfError, read};
use packing_store::{
    Check, DateFiles, DateFolder, Day, InputState, Operation, OperationKind, StoreError,
    check_inputs,
};
use packing_verify::Findings;

use crate::amend::{snapshot_rule, stored_files};
use crate::carry::{Carried, Job, OnStop, carry_and_commit};
use crate::correct::{Correction, Merge, Unseen, corrected, unseen};
use crate::differences::{Difference, differences as differences_of};
use crate::pairing::{PageRead, Pairing};
use crate::{BatchError, ReadRequest, read_draft};

pub struct CheckRequest<'a> {
    pub worker: &'a PdfWorker,
    pub workflows: &'a Workflows,
    pub accounts: &'a [Account],
    pub progress: Sender<CheckStep>,
    /// Set to stop between pages: the read ends with [`PdfError::Cancelled`] and gives nothing.
    pub cancel: Arc<AtomicBool>,
}

/// How far the read is: the input PDF being read, counted over the whole date (all its batches),
/// and the page of that PDF; both counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckStep {
    pub pdf: usize,
    pub pdfs: usize,
    pub page: usize,
    pub pages: usize,
}

/// The date as its labels read again give it, and what that changes.
pub struct Checked {
    /// The date as **Fix** writes it.
    pub next: Day,
    pub differences: Vec<Difference>,
    /// The courier logos and instant tags the rules do not know: their orders keep their courier.
    pub unseen: Vec<Unseen>,
    /// The pages that read otherwise than they were saved; they stay as saved.
    pub pages: Vec<PageRead>,
}

/// The date's live batches read again, oldest first; nothing is written. A record file missing, an
/// input missing, or one of another page count than saved, stops it with its name; a changed input
/// is read as it is.
pub fn check_date(request: &CheckRequest<'_>, files: &DateFiles) -> Result<Checked, BatchError> {
    if !files.writable() {
        return Err(StoreError::FilesChanged.into());
    }
    let (folder, current) = (files.folder(), files.day());
    stop_on_missing_input(folder, current)?;
    let mut next = current.clone();
    let mut differences = Vec::new();
    let mut unknown = Vec::new();
    let mut pages = Vec::new();
    let pdfs: usize = (current.live.values())
        .map(|live| live.saved.inputs.len())
        .sum();
    let mut before = 0;
    for (&batch, live) in &current.live {
        let at = PdfsAt { before, pdfs };
        let read = read_batch(request, folder, current, batch, at)?;
        before += live.saved.inputs.len();
        let saved = &live.saved;
        let seen = unseen(batch, &read.draft);
        let keep: BTreeSet<&OrderId> = seen.iter().flat_map(|mark| &mark.order_ids).collect();
        let taken = taken_by_others(current, batch);
        let how = Correction {
            merge: Merge::Fix,
            keep_courier: &keep,
            taken: &taken,
        };
        let record = corrected(saved, &read.fresh, &how);
        pages.extend(
            Pairing {
                saved,
                read: &read.fresh,
            }
            .pages(batch),
        );
        differences.extend(differences_of(
            batch,
            saved,
            &record,
            &request.workflows.item_name_separators,
        ));
        unknown.extend(seen);
        next.correct(record)?;
    }
    Ok(Checked {
        next,
        differences,
        unseen: unknown,
        pages,
    })
}

/// A date of 3.x, as the migration read it from its files, with what they never held taken from its
/// inputs: a value saved empty, and the warnings of its printed pages. A saved value stays. A batch
/// whose inputs are not all there is kept as its files hold it.
pub fn fill_from_inputs(
    request: &CheckRequest<'_>,
    folder: &DateFolder,
    day: Day,
) -> Result<Day, BatchError> {
    let missing: BTreeSet<BatchId> = (check_inputs(folder, &day)?.iter())
        .filter(|input| input.state == InputState::Missing)
        .map(|input| input.batch)
        .collect();
    let mut next = day.clone();
    let pdfs: usize = day.live.values().map(|live| live.saved.inputs.len()).sum();
    let mut before = 0;
    for (&batch, live) in &day.live {
        let at = PdfsAt { before, pdfs };
        before += live.saved.inputs.len();
        if missing.contains(&batch) {
            continue;
        }
        let read = read_batch(request, folder, &day, batch, at)?;
        let how = Correction {
            merge: Merge::Fill,
            keep_courier: &BTreeSet::new(),
            taken: &BTreeSet::new(),
        };
        next.correct(corrected(&live.saved, &read.fresh, &how))?;
    }
    Ok(next)
}

/// An input of a live batch missing, or of another page count than saved: named.
fn stop_on_missing_input(folder: &DateFolder, day: &Day) -> Result<(), BatchError> {
    let inputs = check_inputs(folder, day)?;
    if let Some(problem) = (inputs.iter()).find(|input| input.state == InputState::Missing) {
        return Err(BatchError::InputChanged {
            file: problem.filename.clone(),
            date: day.date,
        });
    }
    Ok(())
}

/// The Order IDs the date's live batches other than `batch` hold.
fn taken_by_others(day: &Day, batch: BatchId) -> BTreeSet<OrderId> {
    (day.live.iter())
        .filter(|(number, _)| **number != batch)
        .flat_map(|(_, live)| live.saved.orders.iter().map(|order| order.order_id.clone()))
        .collect()
}

/// What [`commit_fix`] did: committed, or stopped with nothing written because the files it wrote
/// do not read.
#[derive(Debug)]
pub enum FixOutcome {
    Committed { after_commit: Vec<StoreError> },
    Findings(Findings),
}

/// Commit the date as Check data's **Fix** gives it: the files that differ written, `day.toml` as
/// it was, no PDF. The verifier checks it against the inputs and the group PDFs there; what it
/// finds is noted on its batch and does not stop the Fix.
pub fn commit_fix(files: &mut DateFiles, next: Day) -> Result<FixOutcome, BatchError> {
    let mut operation = Operation::new(OperationKind::Fix, &next);
    operation.check = Check::Fix;
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: None,
        operation: &operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: &|_| {},
    };
    match carry_and_commit(&job, files, work, next)? {
        Carried::Findings(findings) => Ok(FixOutcome::Findings(findings)),
        Carried::Committed(after_commit) => Ok(FixOutcome::Committed { after_commit }),
    }
}

/// Where a batch's PDFs stand among the date's: how many come before them, and how many in all.
#[derive(Clone, Copy)]
struct PdfsAt {
    before: usize,
    pdfs: usize,
}

impl PdfsAt {
    /// The step at `done` pages read of the batch, whose PDFs have `counts` pages each.
    fn step(self, counts: &[usize], done: usize) -> CheckStep {
        let mut left = done;
        for (index, &pages) in counts.iter().enumerate() {
            if left <= pages {
                return CheckStep {
                    pdf: self.before + index + 1,
                    pdfs: self.pdfs,
                    page: left,
                    pages,
                };
            }
            left -= pages;
        }
        CheckStep {
            pdf: self.before + counts.len(),
            pdfs: self.pdfs,
            page: counts.last().copied().unwrap_or(0),
            pages: counts.last().copied().unwrap_or(0),
        }
    }
}

/// A batch's stored inputs read again: the draft, and the batch as a new save of it would record
/// it.
struct BatchRead {
    draft: crate::Draft,
    fresh: BatchSaved,
}

fn read_batch(
    request: &CheckRequest<'_>,
    folder: &DateFolder,
    current: &Day,
    batch: BatchId,
    at: PdfsAt,
) -> Result<BatchRead, BatchError> {
    let saved = &current.live[&batch].saved;
    let rule = snapshot_rule(&saved.sort_rule)?;
    let files = stored_files(folder, current, batch);
    let paths: Vec<PathBuf> = files.iter().map(|file| file.path.clone()).collect();
    let counts = request.worker.run(move |pdfium| {
        (paths.iter())
            .map(|path| read::open(pdfium, path).map(|opened| opened.pages))
            .collect::<Result<Vec<usize>, PdfError>>()
    })??;
    for (input, now) in saved.inputs.iter().zip(counts) {
        if now != usize::from(input.page_count) {
            return Err(BatchError::PageCount {
                file: input.filename.clone(),
                saved: input.page_count,
                now: u16::try_from(now).unwrap_or(u16::MAX),
            });
        }
    }
    let (pages, read) = mpsc::channel::<Progress>();
    let out = request.progress.clone();
    let counts: Vec<usize> = (saved.inputs.iter())
        .map(|input| usize::from(input.page_count))
        .collect();
    let forwarder = thread::spawn(move || {
        for page in read {
            let _ = out.send(at.step(&counts, page.page));
        }
    });
    let draft = read_draft(ReadRequest {
        worker: request.worker,
        files,
        workflows: request.workflows,
        rule: &rule,
        day: current,
        accounts: request.accounts,
        redo: Some(batch),
        given: Given::default(),
        cancel: request.cancel.clone(),
        progress: pages,
    });
    let _ = forwarder.join();
    let mut draft = draft?;
    draft.keep_as_recorded(saved)?;
    // A shop no account lists now cannot be named from its label: the order keeps its own, under No
    // account.
    for copy in (draft.copies.iter_mut()).filter(|copy| copy.account.is_none()) {
        let order = saved.orders.iter().find(|o| o.order_id == copy.order_id);
        copy.account = Some(OrderAccount {
            account: NO_ACCOUNT.to_string(),
            shop: order.and_then(|order| order.shop.clone()),
        });
    }
    let sorted = draft.sorted(batch);
    let inputs = draft.inputs(current);
    let fresh = batch_saved(BatchFacts {
        batch,
        inputs: &inputs,
        rule_name: &saved.sort_rule.name,
        plan: &draft.plan,
        copies: &draft.copies,
        left_out_pages: &draft.left_out_pages,
        orders: &draft.orders,
        sorted: &sorted,
        outputs: saved.outputs.clone(),
    });
    Ok(BatchRead { draft, fresh })
}

#[cfg(test)]
mod tests {
    use super::{CheckStep, PdfsAt};

    #[test]
    fn the_pdf_being_read_is_counted_over_the_date_and_its_page_within_it() {
        // The second batch: three PDFs of 2, 10 and 1 pages, after a batch of one PDF.
        let at = PdfsAt { before: 1, pdfs: 4 };
        let counts = [2, 10, 1];
        let step = |done| {
            let CheckStep {
                pdf,
                pdfs,
                page,
                pages,
            } = at.step(&counts, done);
            (pdf, pdfs, page, pages)
        };
        assert_eq!(step(1), (2, 4, 1, 2));
        assert_eq!(step(2), (2, 4, 2, 2));
        assert_eq!(step(3), (3, 4, 1, 10));
        assert_eq!(step(12), (3, 4, 10, 10));
        assert_eq!(step(13), (4, 4, 1, 1));
        assert_eq!(step(14), (4, 4, 1, 1), "past the end: the last page");
    }
}
