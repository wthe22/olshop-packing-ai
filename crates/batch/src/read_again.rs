//! Step 21 (05-after-save.md): each live batch's stored inputs read again with today's
//! `parser.toml`. A batch whose orders are saved keeps them where they were printed and takes
//! each field from its label ([`corrected`]); one whose `orders.csv` is gone is planned again with
//! its own sort rule and left-out copies, and the orders read must name the group PDFs' pages.
//! **Check data** is the read without the commit: what it would change.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Sender};
use std::thread;

use packing_engine::accounts::{Account, NO_ACCOUNT, OrderAccount};
use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::copies::{Given, PageAt};
use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{BatchSaved, SavedFinding};
use packing_engine::workflows::Workflows;
use packing_pdf::worker::{PdfWorker, Progress};
use packing_store::{
    Check, DateFiles, Day, InputState, Operation, OperationKind, StoreError, check_inputs,
};
use packing_verify::Findings;

use crate::amend::{snapshot_rule, stored_files};
use crate::carry::{Carried, Job, OnStop, carry_and_commit};
use crate::correct::{Unseen, corrected, unseen};
use crate::differences::{Difference, differences as differences_of};
use crate::pairing::{PageRead, Pairing};
use crate::{BatchError, ReadRequest, read_draft};

pub struct ReadAgainRequest<'a> {
    pub worker: &'a PdfWorker,
    pub workflows: &'a Workflows,
    pub accounts: &'a [Account],
    pub progress: Sender<ReadAgainStep>,
    /// Set to stop between pages: the read ends with [`PdfError::Cancelled`] and gives nothing.
    pub cancel: Arc<AtomicBool>,
}

/// How far the read is: the label PDF being read, counted over the whole date (all its batches),
/// and the page of that PDF; both counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadAgainStep {
    pub pdf: usize,
    pub pdfs: usize,
    pub page: usize,
    pub pages: usize,
}

/// The date as its labels read again give it, and what that changes.
pub struct ReadAgain {
    pub next: Day,
    pub differences: Vec<Difference>,
    /// The courier logos and instant tags the rules do not know: their orders keep their courier.
    pub unseen: Vec<Unseen>,
    /// The pages that read otherwise than they were saved; they stay as saved.
    pub pages: Vec<PageRead>,
}

/// The date's live batches read again, oldest first; nothing is written. An input missing, or a
/// batch whose labels no longer give its group PDFs, stops it with its name; a changed input is
/// read as it is.
pub fn read_labels_again(
    request: &ReadAgainRequest<'_>,
    files: &DateFiles,
) -> Result<ReadAgain, BatchError> {
    let (folder, current) = (files.folder(), files.day());
    let inputs = check_inputs(folder, current)?;
    if let Some(problem) = (inputs.iter()).find(|input| input.state == InputState::Missing) {
        return Err(BatchError::InputChanged {
            file: problem.filename.clone(),
            date: current.date,
        });
    }
    let mut next = current.clone();
    let mut differences = Vec::new();
    let mut unknown = Vec::new();
    let mut pages = Vec::new();
    let pdfs: usize = current
        .live
        .values()
        .map(|live| live.saved.inputs.len())
        .sum();
    let mut before = 0;
    for (&batch, live) in &current.live {
        let at = PdfsAt { before, pdfs };
        let (record, seen, otherwise) = read_batch(request, files, batch, &live.saved, at)?;
        before += live.saved.inputs.len();
        differences.extend(differences_of(batch, &live.saved, &record));
        unknown.extend(seen);
        pages.extend(otherwise);
        next.read_again(record)?;
    }
    Ok(ReadAgain {
        next,
        differences,
        unseen: unknown,
        pages,
    })
}

/// What [`commit_read_again`] did: committed, or stopped by the verifier with nothing written.
#[derive(Debug)]
pub enum ReadAgainOutcome {
    Committed { after_commit: Vec<StoreError> },
    Findings(Findings),
}

/// Commit the date as read again: the three files written whatever `orders.csv` and
/// `order-contents.toml` hold now, after the verifier checked them against the group PDFs.
pub fn commit_read_again(files: &mut DateFiles, next: Day) -> Result<ReadAgainOutcome, BatchError> {
    let mut operation = Operation::new(OperationKind::ReadAgain, &next);
    operation.check = Check::ReadAgain;
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: None,
        operation: &operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: &|_| {},
    };
    match carry_and_commit(&job, files, work, next)? {
        Carried::Findings(findings) => Ok(ReadAgainOutcome::Findings(findings)),
        Carried::Committed(after_commit) => Ok(ReadAgainOutcome::Committed { after_commit }),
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
    fn step(self, counts: &[usize], done: usize) -> ReadAgainStep {
        let mut left = done;
        for (index, &pages) in counts.iter().enumerate() {
            if left <= pages {
                return ReadAgainStep {
                    pdf: self.before + index + 1,
                    pdfs: self.pdfs,
                    page: left,
                    pages,
                };
            }
            left -= pages;
        }
        ReadAgainStep {
            pdf: self.before + counts.len(),
            pdfs: self.pdfs,
            page: counts.last().copied().unwrap_or(0),
            pages: counts.last().copied().unwrap_or(0),
        }
    }
}

fn read_batch(
    request: &ReadAgainRequest<'_>,
    files: &DateFiles,
    batch: BatchId,
    saved: &BatchSaved,
    at: PdfsAt,
) -> Result<(BatchSaved, Vec<Unseen>, Vec<PageRead>), BatchError> {
    let current = files.day();
    let rule = snapshot_rule(&saved.sort_rule)?;
    let (pages, read) = mpsc::channel::<Progress>();
    let out = request.progress.clone();
    let counts: Vec<usize> = saved
        .inputs
        .iter()
        .map(|input| usize::from(input.page_count))
        .collect();
    let forwarder = thread::spawn(move || {
        for page in read {
            let _ = out.send(at.step(&counts, page.page));
        }
    });
    let draft = read_draft(ReadRequest {
        worker: request.worker,
        files: stored_files(files.folder(), current, batch),
        workflows: request.workflows,
        rule: &rule,
        day: current,
        accounts: request.accounts,
        redo: Some(batch),
        given: saved_given(saved),
        cancel: request.cancel.clone(),
        progress: pages,
    });
    let _ = forwarder.join();
    let mut draft = draft?;
    draft.keep_as_recorded(saved)?;
    let stop = |why: String| BatchError::NotReadAgain { batch, why };
    if !saved.orders.is_empty() {
        // A shop no account lists now cannot be named from its label: the order keeps its own, under
        // No account.
        for copy in draft
            .copies
            .iter_mut()
            .filter(|copy| copy.account.is_none())
        {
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
        let seen = unseen(batch, &draft);
        let keep: BTreeSet<&OrderId> = seen.iter().flat_map(|mark| &mark.order_ids).collect();
        let otherwise = Pairing {
            saved,
            read: &fresh,
        }
        .pages(batch);
        let mut record = corrected(saved, &fresh, &keep);
        record.warnings.extend(verifier_findings(saved));
        return Ok((record, seen, otherwise));
    }
    if !draft.unseen_logos.is_empty() {
        return Err(stop("a courier logo on its labels is not known".into()));
    }
    let sorted = draft.sorted(batch);
    let groups: Vec<&str> = sorted
        .groups
        .iter()
        .map(|group| group.file.as_str())
        .collect();
    let held: Vec<&str> = saved
        .outputs
        .iter()
        .filter(|output| output.group.is_some())
        .map(|output| output.file.as_str())
        .collect();
    if groups != held {
        return Err(stop(format!(
            "its group PDFs would now be {}, not {}",
            groups.join(", "),
            held.join(", ")
        )));
    }
    let inputs = draft.inputs(current);
    let mut record = batch_saved(BatchFacts {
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
    record.warnings.extend(verifier_findings(saved));
    record.errors = saved.errors.clone();
    // The batch keeps its label order as saved, none included: Check data's Fix writes that apart.
    record.sort_rule.label_order = saved.sort_rule.label_order.clone();
    Ok((record, Vec::new(), Vec::new()))
}

/// The batch's own values, for what its labels do not print: an Order ID or tracking ID typed at
/// its read and a courier chosen there are kept, as nothing on the label gives them.
fn saved_given(saved: &BatchSaved) -> Given {
    let at = |pdf: PdfId, page: u16| {
        saved
            .inputs
            .iter()
            .position(|input| input.pdf == pdf)
            .map(|input| PageAt { input, page })
    };
    let mut given = Given::default();
    for order in &saved.orders {
        let Some(at) = at(order.pdf, order.page_start) else {
            continue;
        };
        given.order_ids.insert(at, order.order_id.clone());
        if let Some(tracking_id) = &order.tracking_id {
            given.tracking_ids.insert(at, tracking_id.clone());
        }
        if let Some(courier) = &order.courier {
            given.couriers.insert(at, courier.clone());
        }
    }
    for left in &saved.left_out {
        if let Some(at) = at(left.pdf, left.page_start) {
            given.order_ids.insert(at, left.order_id.clone());
        }
    }
    given
}

/// The group PDFs stay as they are, so what the verifier found in them at the save stands.
fn verifier_findings(saved: &BatchSaved) -> Vec<SavedFinding> {
    let verifier = saved
        .warnings
        .iter()
        .filter(|finding| finding.pdf.is_none());
    verifier.cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::{PdfsAt, ReadAgainStep};

    #[test]
    fn the_pdf_being_read_is_counted_over_the_date_and_its_page_within_it() {
        // The second batch: three PDFs of 2, 10 and 1 pages, after a batch of one PDF.
        let at = PdfsAt { before: 1, pdfs: 4 };
        let counts = [2, 10, 1];
        let step = |done| {
            let ReadAgainStep {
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
