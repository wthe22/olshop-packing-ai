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

use packing_engine::accounts::{Account, OrderAccount};
use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{BatchSaved, SavedFinding};
use packing_engine::workflows::Workflows;
use packing_pdf::worker::{PdfWorker, Progress};
use packing_store::{DateFiles, Day, StoreError, check_inputs, partial_dir};
use packing_verify::{Findings, ReadAgainCheck, verify_read_again};

use crate::amend::{snapshot_rule, stored_files};
use crate::correct::{Unseen, corrected, unseen};
use crate::differences::{Difference, differences as differences_of};
use crate::{BatchError, ReadRequest, read_draft};

pub struct ReadAgainRequest<'a> {
    pub worker: &'a PdfWorker,
    pub workflows: &'a Workflows,
    pub accounts: &'a [Account],
    pub progress: Sender<ReadAgainStep>,
}

/// How far the read is: the batch it starts, then its pages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadAgainStep {
    Batch {
        batch: BatchId,
        number: usize,
        of: usize,
    },
    Page(Progress),
}

/// The date as its labels read again give it, and what that changes.
pub struct ReadAgain {
    pub next: Day,
    pub differences: Vec<Difference>,
    /// The courier logos and instant tags the rules do not know: their orders keep their courier.
    pub unseen: Vec<Unseen>,
}

/// The date's live batches read again, oldest first; nothing is written. An input missing or
/// changed, or a batch whose labels no longer give its group PDFs, stops it with its name.
pub fn read_labels_again(
    request: &ReadAgainRequest<'_>,
    files: &DateFiles,
) -> Result<ReadAgain, BatchError> {
    let (folder, current) = (files.folder(), files.day());
    if let Some(problem) = check_inputs(folder, current)?.first() {
        return Err(BatchError::InputChanged {
            file: problem.filename.clone(),
            date: current.date,
        });
    }
    let mut next = current.clone();
    let mut differences = Vec::new();
    let mut unknown = Vec::new();
    let of = current.live.len();
    for (number, (&batch, live)) in current.live.iter().enumerate() {
        let _ = request.progress.send(ReadAgainStep::Batch {
            batch,
            number: number + 1,
            of,
        });
        let (record, seen) = read_batch(request, files, batch, &live.saved)?;
        differences.extend(differences_of(batch, &live.saved, &record));
        unknown.extend(seen);
        next.read_again(record)?;
    }
    Ok(ReadAgain {
        next,
        differences,
        unseen: unknown,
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
    let dir = files.folder().dir().to_path_buf();
    files.begin_rewrite()?;
    if let Err(error) = files.stage(&next) {
        files.discard()?;
        return Err(error.into());
    }
    let findings = verify_read_again(&ReadAgainCheck {
        date_dir: &dir,
        partial_dir: &partial_dir(&dir),
    });
    if !findings.is_clean() {
        files.discard()?;
        return Ok(ReadAgainOutcome::Findings(findings));
    }
    let after_commit = files.commit(next, &[])?;
    Ok(ReadAgainOutcome::Committed { after_commit })
}

fn read_batch(
    request: &ReadAgainRequest<'_>,
    files: &DateFiles,
    batch: BatchId,
    saved: &BatchSaved,
) -> Result<(BatchSaved, Vec<Unseen>), BatchError> {
    let current = files.day();
    let rule = snapshot_rule(&saved.sort_rule)?;
    let (pages, read) = mpsc::channel::<Progress>();
    let out = request.progress.clone();
    let forwarder = thread::spawn(move || {
        for page in read {
            let _ = out.send(ReadAgainStep::Page(page));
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
        cancel: Arc::new(AtomicBool::new(false)),
        progress: pages,
    });
    let _ = forwarder.join();
    let mut draft = draft?;
    draft.keep_as_recorded(saved)?;
    let stop = |why: String| BatchError::NotReadAgain { batch, why };
    if !saved.orders.is_empty() {
        // A shop no account lists now cannot be named from its label: the order keeps its own.
        for copy in draft
            .copies
            .iter_mut()
            .filter(|copy| copy.account.is_none())
        {
            let order = saved.orders.iter().find(|o| o.order_id == copy.order_id);
            copy.account = Some(OrderAccount {
                account: String::new(),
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
            orders: &draft.orders,
            sorted: &sorted,
            outputs: saved.outputs.clone(),
        });
        let seen = unseen(batch, &draft);
        let keep: BTreeSet<&OrderId> = seen.iter().flat_map(|mark| &mark.order_ids).collect();
        let mut record = corrected(saved, &fresh, &keep);
        record.warnings.extend(verifier_findings(saved));
        return Ok((record, seen));
    }
    if !draft.unseen_logos.is_empty() || !draft.unseen_tags.is_empty() {
        return Err(stop(
            "a courier logo or tag on its labels is not known".into(),
        ));
    }
    if let Some(&at) = draft
        .orders
        .kept
        .iter()
        .find(|&&at| draft.copies[at].account.is_none())
    {
        let order = &draft.copies[at].order_id;
        return Err(stop(format!("the shop of order {order} is in no account")));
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
        orders: &draft.orders,
        sorted: &sorted,
        outputs: saved.outputs.clone(),
    });
    record.warnings.extend(verifier_findings(saved));
    record.errors = saved.errors.clone();
    // The batch keeps its label order as saved, none included: Check data's Fix writes that apart.
    record.sort_rule.label_order = saved.sort_rule.label_order.clone();
    Ok((record, Vec::new()))
}

/// The group PDFs stay as they are, so what the verifier found in them at the save stands.
fn verifier_findings(saved: &BatchSaved) -> Vec<SavedFinding> {
    let verifier = saved
        .warnings
        .iter()
        .filter(|finding| finding.pdf.is_none());
    verifier.cloned().collect()
}
