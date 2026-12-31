//! A batch read but not saved (steps 4–10): the chosen files read into copies, each copy given its
//! account, the copies into orders by the already-saved guard and the repeat choices, and the orders
//! into the plan's label groups. A choice works out the orders again from the copies, and a file
//! taken off works out the batch again from the other files' pages.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;

use packing_engine::account_questions::{
    ShopQuestion, account_questions, assign_accounts, labels_print,
};
use packing_engine::accounts::Account;
use packing_engine::batch_record::{read_findings, saved_orders};
use packing_engine::copies::{Copy, Given, LeftOutPage, PageAt, read_copies};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::names::{NameSeparators, Names};
use packing_engine::orders::{PageItem, UnseenLogo};
use packing_engine::record::{BatchSaved, Finding, InputPdf};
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
    /// The accounts of `config.toml`, which name each label's account.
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
    /// The orders of the date's other live batches.
    pub saved: BTreeMap<OrderId, SavedCopy>,
    pub choices: Choices,
    pub orders: Orders,
    pub rule_name: String,
    pub plan: Plan,
    /// The couriers of the rules the copies were read with.
    pub couriers: Vec<Courier>,
    /// What the items' names are cut at, as the rules say now.
    pub separators: NameSeparators,
    /// The batch an amend redoes.
    pub redo: Option<BatchId>,
    /// That batch as the date had it at the read.
    redone: Option<BatchSaved>,
    /// The accounts the copies are matched with.
    pub accounts: Vec<Account>,
}

impl Draft {
    /// The shop prompt's questions: the copies that have no account yet.
    pub fn account_questions(&self) -> Vec<ShopQuestion> {
        account_questions(&self.copies)
    }

    /// Whether every label of the shop prompt's question `read` prints `shop`.
    pub fn labels_print(&self, read: &str, shop: &str) -> bool {
        labels_print(&self.copies, read, shop)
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
            self.names(),
        )
    }

    /// What the couriers and the items are called in its groups.
    pub fn names(&self) -> Names<'_> {
        Names {
            couriers: &self.couriers,
            separators: &self.separators,
        }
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
                    page_count: file.page_count,
                }
            })
            .collect()
    }

    /// The read's warnings of the orders kept.
    pub fn findings(&self, day: &Day) -> Vec<Finding> {
        read_findings(&self.copies, &self.orders.kept, &self.inputs(day))
    }

    /// Whether the draft still holds the orders it would hold if read now, and redoes the batch as it
    /// was read: another copy of the app may have saved, amended or reverted a batch of the date
    /// since.
    pub fn check_current(&self, day: &Day) -> Result<(), BatchError> {
        if redone(day, self.redo) != self.redone.as_ref() {
            return Err(BatchError::DateChanged);
        }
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
        self.read_pages(workflows);
        self.sort_out_kept()
    }

    /// Take the file at `file`, its place in the reading order, out of the batch: its pages, the
    /// values given on them and the copies picked in it go, the files after it move up one, and the
    /// batch is worked out again from the pages already read. A repeated order whose picked copy
    /// was in the file keeps its first copy left, as one never picked.
    pub fn take_off(&mut self, file: usize, workflows: &Workflows) -> Result<(), BatchError> {
        let place = |input: usize| match input.cmp(&file) {
            Ordering::Less => Some(input),
            Ordering::Equal => None,
            Ordering::Greater => Some(input - 1),
        };
        let moved = |at: &PageAt| {
            Some(PageAt {
                input: place(at.input)?,
                page: at.page,
            })
        };
        self.choices.by_hand = (std::mem::take(&mut self.choices.by_hand).into_iter())
            .filter_map(|(order, pick)| match pick {
                None => Some((order, None)),
                Some(at) => moved(&at).map(|at| (order, Some(at))),
            })
            .collect();
        self.files.remove(file);
        self.pages = (std::mem::take(&mut self.pages).into_iter())
            .filter_map(|(input, page, text)| Some((place(input)?, page, text)))
            .collect();
        self.given = Given {
            order_ids: moved_keys(&self.given.order_ids, moved),
            tracking_ids: moved_keys(&self.given.tracking_ids, moved),
            couriers: moved_keys(&self.given.couriers, moved),
        };
        self.read_pages(workflows);
        self.sort_out_kept()
    }

    /// The copies read from the pages with `workflows` and the values given.
    fn read_pages(&mut self, workflows: &Workflows) {
        let read = read_copies(self.pages.clone(), workflows, &self.given);
        self.copies = read.copies;
        self.left_out_pages = read.left_out;
        self.assign_accounts();
        self.unseen_logos = read.unseen_logos;
        self.couriers = workflows.couriers.clone();
        self.separators = workflows.item_name_separators.clone();
    }

    /// The orders out of the copies, with the owner's choices where they still apply: a pick whose page
    /// begins no copy of its order any more goes.
    fn sort_out_kept(&mut self) -> Result<(), BatchError> {
        forget_lost_picks(&mut self.choices, &self.copies);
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

/// Only the picks whose copy is still read.
fn forget_lost_picks(choices: &mut Choices, copies: &[Copy]) {
    choices.by_hand.retain(|order, pick| {
        pick.is_none_or(|at| {
            (copies.iter()).any(|copy| copy.order_id == *order && copy.first_page() == at)
        })
    });
}

/// `values` at their pages as `moved` places them; a value whose page goes goes with it.
fn moved_keys<V: Clone>(
    values: &BTreeMap<PageAt, V>,
    moved: impl Fn(&PageAt) -> Option<PageAt>,
) -> BTreeMap<PageAt, V> {
    (values.iter())
        .filter_map(|(at, value)| Some((moved(at)?, value.clone())))
        .collect()
}

/// Read the chosen files on the worker and work out the draft. A page that cannot be placed is
/// left out; only a cancel or a file that cannot be read stops it.
pub fn read_draft(request: ReadRequest<'_>) -> Result<Draft, BatchError> {
    let all: Vec<usize> = (0..request.files.len()).collect();
    let pages = read_part(&request, &all, 0)?;
    draft_of(&request, pages, &Choices::default())
}

/// A batch read again: the files that had problems first.
pub struct FirstRead<'a> {
    /// The files read first, by their place in the reading order.
    pub first: Vec<usize>,
    /// The earlier read's pages of every other file, numbered as the files now are; none when one of
    /// them was not read then.
    pub earlier: Option<Vec<PageItem>>,
    /// The copies the owner picked in the earlier read, kept where they still apply.
    pub choices: Choices,
    /// Given the draft the first files make with `earlier`, once they are read and before the
    /// others are.
    pub early: &'a mut dyn FnMut(&Draft),
}

/// Read the files of `first` before the others, then work out the draft as [`read_draft`] does: the
/// reading order stays the files' own.
pub fn read_draft_first(
    request: ReadRequest<'_>,
    first: FirstRead<'_>,
) -> Result<Draft, BatchError> {
    let rest: Vec<usize> = (0..request.files.len())
        .filter(|file| !first.first.contains(file))
        .collect();
    let mut pages = read_part(&request, &first.first, 0)?;
    if let Some(earlier) = first
        .earlier
        .filter(|_| !first.first.is_empty() && !rest.is_empty())
    {
        let mut known = pages.clone();
        known.extend(earlier);
        known.sort_by_key(|(file, page, _)| (*file, *page));
        (first.early)(&draft_of(&request, known, &first.choices)?);
    }
    pages.extend(read_part(&request, &rest, pages.len())?);
    pages.sort_by_key(|(file, page, _)| (*file, *page));
    draft_of(&request, pages, &first.choices)
}

/// The pages of `files` (places in the reading order), read on the worker; `done` pages of the
/// batch were read before them, which the progress counts on from.
fn read_part(
    request: &ReadRequest<'_>,
    files: &[usize],
    done: usize,
) -> Result<Vec<PageItem>, BatchError> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let paths: Vec<PathBuf> = files
        .iter()
        .map(|&file| request.files[file].path.clone())
        .collect();
    let total: usize = request
        .files
        .iter()
        .map(|file| usize::from(file.page_count))
        .sum();
    let cancel = request.cancel.clone();
    let rules = request.workflows.clone();
    let progress = request.progress.clone();
    let pages = request.worker.run(move |pdfium| {
        read::read_all(pdfium, &paths, &cancel, &rules, &mut |page, _| {
            let _ = progress.send(Progress {
                page: done + page,
                pages: total,
            });
        })
    })??;
    Ok(pages
        .into_iter()
        .map(|(file, page, text)| (files[file], page, text))
        .collect())
}

/// The draft the pages make, in reading order, with the owner's `choices` where they still apply.
fn draft_of(
    request: &ReadRequest<'_>,
    pages: Vec<PageItem>,
    choices: &Choices,
) -> Result<Draft, BatchError> {
    let read = read_copies(pages.clone(), request.workflows, &request.given);
    let saved = saved_on(request.day, request.redo);
    let mut choices = choices.clone();
    forget_lost_picks(&mut choices, &read.copies);
    let (choices, orders) = match sort_out(&read.copies, &saved, &choices) {
        Ok(orders) => (choices, orders),
        Err(_) => (
            Choices::default(),
            sort_out(&read.copies, &saved, &Choices::default())?,
        ),
    };
    let mut draft = Draft {
        files: request.files.clone(),
        pages,
        copies: read.copies,
        left_out_pages: read.left_out,
        given: request.given.clone(),
        unseen_logos: read.unseen_logos,
        saved,
        choices,
        orders,
        rule_name: request.rule.name.clone(),
        plan: plan_of(request.rule),
        couriers: request.workflows.couriers.clone(),
        separators: request.workflows.item_name_separators.clone(),
        redo: request.redo,
        redone: redone(request.day, request.redo).cloned(),
        accounts: request.accounts.to_vec(),
    };
    draft.assign_accounts();
    Ok(draft)
}

/// The batch an amend redoes, as `day` has it.
fn redone(day: &Day, redo: Option<BatchId>) -> Option<&BatchSaved> {
    Some(&day.live.get(&redo?)?.saved)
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
