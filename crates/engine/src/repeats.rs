//! Steps 7 and 8 of the workflow (03-plan.md, duplicates.md): the copies of a batch become its
//! orders. An order saved in a live batch of the date loses every copy; an order with two or more
//! copies is a repeat, and one of its copies stays — the one the owner picks, else the first — or
//! none, while the owner checks the order first. Every other copy is left out, and why is kept.
//! Inputs that hold the same orders, every copy printing the same, are found for the read to stop.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::copies::Copy;
use crate::ids::{BatchId, OrderId};

/// What the copies of a repeated order differ in, the first difference that can be named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difference {
    TrackingId,
    LineCount,
    PageCount,
    /// The pages print something else, but none of the above.
    Pages,
}

/// An order with two or more copies, by their indexes in the batch's copies (reading order).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repeat {
    pub order_id: OrderId,
    pub copies: Vec<usize>,
    /// None: every page of every copy prints the same.
    pub difference: Option<Difference>,
}

/// The copy the owner picked for a repeated order, by the order; `None` there leaves out every copy
/// of the order. A repeat not picked keeps its first copy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choices {
    pub by_hand: BTreeMap<OrderId, Option<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeftOutBecause {
    /// A copy of a repeat; the copy kept instead, none when every copy is left out.
    Repeat { kept: Option<usize> },
    /// The order is in this live batch of the date already.
    SavedEarlier { batch: BatchId },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub copy: usize,
    pub because: LeftOutBecause,
}

/// The orders of a batch, one copy each, and the copies left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orders {
    /// One copy per order, in reading order.
    pub kept: Vec<usize>,
    pub left_out: Vec<LeftOut>,
    pub repeats: Vec<Repeat>,
}

impl Orders {
    /// The orders that repeat, the copies beyond one per order, and their pages.
    pub fn repeat_counts(&self, copies: &[Copy]) -> (usize, usize, usize) {
        let extra: Vec<&LeftOut> = self
            .left_out
            .iter()
            .filter(|left| matches!(left.because, LeftOutBecause::Repeat { .. }))
            .collect();
        let pages = extra
            .iter()
            .map(|left| {
                let copy = &copies[left.copy];
                (copy.page_end - copy.page_start + 1) as usize
            })
            .sum();
        (self.repeats.len(), extra.len(), pages)
    }
}

/// A choice that cannot apply; nothing is chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChoiceError {
    /// The copy chosen by hand is not a copy of that order.
    NotACopy { order_id: OrderId, copy: usize },
    /// The choices leave out every order of the batch.
    NothingKept,
}

impl fmt::Display for ChoiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChoiceError::NotACopy { order_id, copy } => {
                write!(f, "copy {copy} is not a copy of order {order_id}")
            }
            ChoiceError::NothingKept => write!(
                f,
                "Every order of the batch would be left out. Keep a copy of at least one order."
            ),
        }
    }
}

/// The batch's orders from its copies. `saved` holds the orders of the date's live batches.
pub fn sort_out(
    copies: &[Copy],
    saved: &BTreeMap<OrderId, BatchId>,
    choices: &Choices,
) -> Result<Orders, ChoiceError> {
    let mut by_order: Vec<(OrderId, Vec<usize>)> = Vec::new();
    for (index, copy) in copies.iter().enumerate() {
        match by_order.iter_mut().find(|(id, _)| *id == copy.order_id) {
            Some((_, list)) => list.push(index),
            None => by_order.push((copy.order_id.clone(), vec![index])),
        }
    }
    let mut kept = Vec::new();
    let mut left_out = Vec::new();
    let mut repeats = Vec::new();
    for (order_id, list) in by_order {
        if let Some(batch) = saved.get(&order_id) {
            left_out.extend(list.iter().map(|&copy| LeftOut {
                copy,
                because: LeftOutBecause::SavedEarlier { batch: *batch },
            }));
        } else if list.len() == 1 {
            kept.push(list[0]);
        } else {
            let difference = difference(copies, &list);
            repeats.push(Repeat {
                order_id,
                copies: list,
                difference,
            });
        }
    }
    for repeat in &repeats {
        let keep = match choices.by_hand.get(&repeat.order_id) {
            Some(&None) => None,
            Some(&Some(copy)) if repeat.copies.contains(&copy) => Some(copy),
            Some(&Some(copy)) => {
                return Err(ChoiceError::NotACopy {
                    order_id: repeat.order_id.clone(),
                    copy,
                });
            }
            None => Some(repeat.copies[0]),
        };
        kept.extend(keep);
        left_out.extend(
            repeat
                .copies
                .iter()
                .filter(|&&copy| Some(copy) != keep)
                .map(|&copy| LeftOut {
                    copy,
                    because: LeftOutBecause::Repeat { kept: keep },
                }),
        );
    }
    if kept.is_empty() && !repeats.is_empty() {
        return Err(ChoiceError::NothingKept);
    }
    kept.sort_unstable();
    left_out.sort_by_key(|left| left.copy);
    Ok(Orders {
        kept,
        left_out,
        repeats,
    })
}

/// The inputs that hold the same orders as another input, every copy of those orders printing the
/// same: a download printed again. Each set of such inputs in reading order, the sets by their first
/// input.
pub fn same_inputs(copies: &[Copy]) -> Vec<Vec<usize>> {
    let mut by_order: BTreeMap<&OrderId, Vec<usize>> = BTreeMap::new();
    let mut held: BTreeMap<usize, BTreeSet<&OrderId>> = BTreeMap::new();
    for (index, copy) in copies.iter().enumerate() {
        by_order.entry(&copy.order_id).or_default().push(index);
        held.entry(copy.input).or_default().insert(&copy.order_id);
    }
    let mut sets: Vec<(BTreeSet<&OrderId>, Vec<usize>)> = Vec::new();
    for (input, orders) in held {
        match sets.iter_mut().find(|(known, _)| *known == orders) {
            Some((_, inputs)) => inputs.push(input),
            None => sets.push((orders, vec![input])),
        }
    }
    sets.into_iter()
        .filter(|(orders, inputs)| {
            inputs.len() > 1
                && orders
                    .iter()
                    .all(|order| difference(copies, &by_order[order]).is_none())
        })
        .map(|(_, inputs)| inputs)
        .collect()
}

fn difference(copies: &[Copy], list: &[usize]) -> Option<Difference> {
    let first = &copies[list[0]];
    let others = list[1..].iter().map(|&at| &copies[at]);
    let mut found = None;
    for other in others {
        let this = if other.tracking_id != first.tracking_id {
            Some(Difference::TrackingId)
        } else if other.lines.len() != first.lines.len() {
            Some(Difference::LineCount)
        } else if other.fingerprints.len() != first.fingerprints.len() {
            Some(Difference::PageCount)
        } else if other.fingerprints != first.fingerprints {
            Some(Difference::Pages)
        } else {
            None
        };
        found = found.or(this);
    }
    found
}
