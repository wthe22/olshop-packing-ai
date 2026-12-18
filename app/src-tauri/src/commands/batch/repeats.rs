//! Repeated orders (duplicates.md) as the file list shows them after a read: each order that
//! appears more than once, or that a batch of the date saved with another label, with its copies —
//! where each is, its courier and tracking ID — the copy kept and whether the owner picked it; the
//! orders saved earlier today that printed the same; and the owner's pick sent back.

use packing_batch::Draft;
use packing_engine::ids::{BatchId, CourierCode, OrderId};
use packing_engine::repeats::{Choices, Difference, LeftOutBecause};
use packing_engine::workflows::{Courier, courier_name};
use serde::{Deserialize, Serialize};

/// One repeated order. Copies that print the same keep the first without asking; an order whose
/// copies differ waits for the owner's pick.
#[derive(Serialize)]
pub struct RepeatView {
    order_id: String,
    /// None: every page of every copy prints the same.
    difference: Option<DifferenceView>,
    copies: Vec<CopyView>,
    /// The copy that stays, by its `copy`; none when every copy is left out.
    kept: Option<usize>,
    /// The owner picked the copy kept, or none.
    picked: bool,
    /// The batch of the date that saved the order, its label as saved there: a copy picked is saved
    /// again in this batch, none keeps that batch's.
    saved: Option<SavedView>,
}

#[derive(Serialize)]
pub struct SavedView {
    batch: BatchId,
    courier: Option<String>,
    tracking_id: Option<String>,
}

/// An order a batch of the date saved, read again printing the same: left out.
#[derive(Serialize)]
pub struct SavedTodayView {
    order_id: String,
    batch: BatchId,
}

#[derive(Serialize)]
pub struct CopyView {
    /// Its place in the batch's copies: what a pick names.
    copy: usize,
    /// The file's number in the batch, from 1.
    file: usize,
    page_start: u16,
    page_end: u16,
    /// The courier's name, as the rules name it.
    courier: Option<String>,
    tracking_id: Option<String>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DifferenceView {
    TrackingId,
    Courier,
    LineCount,
    PageCount,
    Pages,
}

/// The owner's pick for one repeated order: a copy, or none to leave every copy out.
#[derive(Debug, Deserialize)]
pub struct Pick {
    order_id: String,
    copy: Option<usize>,
}

impl Pick {
    /// The draft's choices with this pick in.
    pub(super) fn applied_to(&self, choices: &Choices) -> Choices {
        let mut next = choices.clone();
        next.by_hand.insert(OrderId::new(&self.order_id), self.copy);
        next
    }
}

/// The batch's repeated orders in reading order; none when every order has one copy.
pub(super) fn repeats_view(draft: &Draft, couriers: &[Courier]) -> Vec<RepeatView> {
    let copies = &draft.copies;
    let kept = &draft.orders.kept;
    draft
        .orders
        .repeats
        .iter()
        .map(|repeat| RepeatView {
            order_id: repeat.order_id.to_string(),
            difference: repeat.difference.map(difference_view),
            copies: repeat
                .copies
                .iter()
                .map(|&c| CopyView {
                    copy: c,
                    file: copies[c].input + 1,
                    page_start: copies[c].page_start,
                    page_end: copies[c].page_end,
                    courier: courier_of(couriers, copies[c].courier.as_ref()),
                    tracking_id: copies[c].tracking_id.as_ref().map(ToString::to_string),
                })
                .collect(),
            kept: repeat
                .copies
                .iter()
                .copied()
                .find(|c| kept.binary_search(c).is_ok()),
            picked: draft.choices.by_hand.contains_key(&repeat.order_id),
            saved: repeat.saved.and_then(|batch| {
                let saved = draft.saved.get(&repeat.order_id)?;
                Some(SavedView {
                    batch,
                    courier: courier_of(couriers, saved.courier.as_ref()),
                    tracking_id: saved.tracking_id.as_ref().map(ToString::to_string),
                })
            }),
        })
        .collect()
}

/// The orders a batch of the date saved that the files print the same, in reading order.
pub(super) fn saved_today(draft: &Draft) -> Vec<SavedTodayView> {
    let mut views: Vec<SavedTodayView> = Vec::new();
    let waiting = |id: &OrderId| draft.orders.repeats.iter().any(|r| &r.order_id == id);
    for left in &draft.orders.left_out {
        let LeftOutBecause::SavedEarlier { batch } = left.because else {
            continue;
        };
        let id = &draft.copies[left.copy].order_id;
        if !waiting(id) && views.iter().all(|view| view.order_id != id.as_str()) {
            views.push(SavedTodayView {
                order_id: id.to_string(),
                batch,
            });
        }
    }
    views
}

pub(super) fn difference_view(difference: Difference) -> DifferenceView {
    match difference {
        Difference::TrackingId => DifferenceView::TrackingId,
        Difference::Courier => DifferenceView::Courier,
        Difference::LineCount => DifferenceView::LineCount,
        Difference::PageCount => DifferenceView::PageCount,
        Difference::Pages => DifferenceView::Pages,
    }
}

/// A courier's name, as the rules name it.
fn courier_of(couriers: &[Courier], code: Option<&CourierCode>) -> Option<String> {
    code.map(|code| courier_name(couriers, code.as_str()).to_string())
}
