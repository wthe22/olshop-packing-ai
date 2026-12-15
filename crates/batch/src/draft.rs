//! A batch read but not saved (steps 4–10): the chosen files read into copies, each copy given its
//! account, the copies into orders by the already-saved guard and the repeat choices, and the orders
//! into the plan's label groups. A choice works out the orders again from the copies.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

use packing_engine::account_questions::{ShopQuestion, account_questions, assign_accounts};
use packing_engine::accounts::Account;
use packing_engine::batch_record::{read_findings, saved_orders};
use packing_engine::copies::{Copy, Given, LeftOutPage, read_copies};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::orders::{PageItem, UnseenLogo, UnseenTag};
use packing_engine::record::{Finding, InputPdf};
use packing_engine::repeats::{Choices, Orders, SavedCopy, sort_out};
use packing_engine::sorting::{Plan, SortedBatch, plan_of, sort_batch};
use packing_engine::workflows::{Courier, SortRule, Workflows};
use packing_pdf::read;
use packing_pdf::worker::{PdfWorker, Progress};
use packing_store::Day;

use crate::{BatchError, ChosenFile};

pub struct ReadRequest<'a> {
    pub worker: &'a PdfWorker,
    /// In reading order.
    pub files: Vec<ChosenFile>,
    pub workflows: &'a Workflows,
    pub rule: &'a SortRule,
    pub day: &'a Day,
    /// The accounts of `packing-settings.toml`, which name each label's account.
    pub accounts: &'a [Account],
    /// The batch an amend redoes: its own orders are not saved earlier.
    pub redo: Option<BatchId>,
    /// What the labels do not print: none for a new read; a saved batch's own values when its
    /// labels are read again.
    pub given: Given,
    pub cancel: Arc<AtomicBool>,
    pub progress: Sender<Progress>,
}

#[derive(Clone, Debug)]
pub struct Draft {
    pub files: Vec<ChosenFile>,
    /// Every page as read, so the copies can be read again with new rules.
    pub pages: Vec<PageItem>,
    pub copies: Vec<Copy>,
    /// The pages in no copy, in reading order.
    pub left_out_pages: Vec<LeftOutPage>,
    /// The values the owner gave for what the labels do not print.
    pub given: Given,
    pub unseen_logos: Vec<UnseenLogo>,
    pub unseen_tags: Vec<UnseenTag>,
    /// The orders of the date's other live batches.
    pub saved: BTreeMap<OrderId, SavedCopy>,
    pub choices: Choices,
    pub orders: Orders,
    pub rule_name: String,
    pub plan: Plan,
    /// The couriers of the rules the copies were read with: the summary PDF names them.
    pub couriers: Vec<Courier>,
    /// The batch an amend redoes.
    pub redo: Option<BatchId>,
    /// The accounts the copies are matched with.
    pub accounts: Vec<Account>,
}

impl Draft {
    /// The shop prompt's questions: the copies that have no account yet.
    pub fn account_questions(&self) -> Vec<ShopQuestion> {
        account_questions(&self.copies)
    }

    /// Match the copies again with `accounts`, the prompt's shops written into them.
    pub fn answer_accounts(&mut self, accounts: Vec<Account>) {
        self.accounts = accounts;
        self.assign_accounts();
    }

    fn assign_accounts(&mut self) {
        assign_accounts(&mut self.copies, &self.accounts);
    }
    /// Keep the copies `choices` names; nothing changes when one cannot apply.
    pub fn choose(&mut self, choices: Choices) -> Result<(), BatchError> {
        self.orders = sort_out(&self.copies, &self.saved, &choices)?;
        self.choices = choices;
        Ok(())
    }

    /// The batch's number on a date whose day is `day`: the batch it redoes, or the next one.
    pub fn batch(&self, day: &Day) -> BatchId {
        self.redo.unwrap_or_else(|| day.next_batch())
    }

    pub fn sorted(&self, batch: BatchId) -> SortedBatch {
        sort_batch(
            &self.copies,
            &self.orders.kept,
            &self.plan,
            batch,
            &self.couriers,
        )
    }

    /// The inputs as a save on `day`'s date numbers them: bytes the date knows keep their
    /// number, new ones take the next, in reading order. An amend numbers them as if its batch were
    /// undone first, so the inputs it no longer uses leave no gap.
    pub fn inputs(&self, day: &Day) -> Vec<InputPdf> {
        let without;
        let day = match self.redo {
            Some(batch) => {
                without = day.without(batch);
                &without
            }
            None => day,
        };
        let mut next = day.next_pdf();
        self.files
            .iter()
            .map(|file| {
                let pdf = day.pdf_of(&file.sha256).unwrap_or_else(|| {
                    let pdf = next;
                    next = next.next();
                    pdf
                });
                InputPdf {
                    pdf,
                    sha256: file.sha256.clone(),
                    filename: file.filename.clone(),
                    size: file.size,
                    page_count: file.page_count,
                    create_time: file.create_time.clone(),
                    modify_time: file.modify_time.clone(),
                }
            })
            .collect()
    }

    /// The read's warnings of the orders kept.
    pub fn findings(&self, day: &Day) -> Vec<Finding> {
        read_findings(&self.copies, &self.orders.kept, &self.inputs(day))
    }

    /// Whether the draft still holds the orders it would hold if read now: another copy of the
    /// app may have saved or reverted a batch of the date since it was read.
    pub fn check_current(&self, day: &Day) -> Result<(), BatchError> {
        let saved = saved_on(day, self.redo);
        if saved == self.saved {
            return Ok(());
        }
        match sort_out(&self.copies, &saved, &self.choices) {
            Ok(orders) if orders == self.orders => Ok(()),
            _ => Err(BatchError::DateChanged),
        }
    }

    /// Read the copies again with `workflows` (a logo, a tag or a form answered) and the values given:
    /// the owner's choices stay where they still apply.
    pub fn reclassify(&mut self, workflows: &Workflows) -> Result<(), BatchError> {
        let read = read_copies(self.pages.clone(), workflows, &self.given);
        self.copies = read.copies;
        self.left_out_pages = read.left_out;
        self.assign_accounts();
        self.unseen_logos = read.unseen_logos;
        self.unseen_tags = read.unseen_tags;
        self.couriers = workflows.couriers.clone();
        self.orders = match sort_out(&self.copies, &self.saved, &self.choices) {
            Ok(orders) => orders,
            Err(_) => {
                self.choices = Choices::default();
                sort_out(&self.copies, &self.saved, &self.choices)?
            }
        };
        Ok(())
    }
}

/// Read the chosen files on the worker and work out the draft. A page that cannot be placed is
/// left out; only a cancel or a file that cannot be read stops it.
pub fn read_draft(request: ReadRequest<'_>) -> Result<Draft, BatchError> {
    let paths: Vec<PathBuf> = request.files.iter().map(|f| f.path.clone()).collect();
    let cancel = request.cancel;
    let rules = request.workflows.clone();
    let progress = request.progress;
    let pages = request.worker.run(move |pdfium| {
        read::read_all(pdfium, &paths, &cancel, &rules, &mut |page, pages| {
            let _ = progress.send(Progress { page, pages });
        })
    })??;
    let read = read_copies(pages.clone(), request.workflows, &request.given);
    let saved = saved_on(request.day, request.redo);
    let choices = Choices::default();
    let orders = sort_out(&read.copies, &saved, &choices)?;
    let mut draft = Draft {
        files: request.files,
        pages,
        copies: read.copies,
        left_out_pages: read.left_out,
        given: request.given,
        unseen_logos: read.unseen_logos,
        unseen_tags: read.unseen_tags,
        saved,
        choices,
        orders,
        rule_name: request.rule.name.clone(),
        plan: plan_of(request.rule),
        couriers: request.workflows.couriers.clone(),
        redo: request.redo,
        accounts: request.accounts.to_vec(),
    };
    draft.assign_accounts();
    Ok(draft)
}

/// The orders of the date's live batches other than the one an amend redoes.
fn saved_on(day: &Day, redo: Option<BatchId>) -> BTreeMap<OrderId, SavedCopy> {
    saved_orders(
        day.live
            .iter()
            .filter(|(batch, _)| Some(**batch) != redo)
            .map(|(_, live)| &live.saved),
    )
}
