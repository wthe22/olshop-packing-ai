//! One batch as the date's files say it, in the verifier's own types: its inputs, orders, left-out
//! copies and pages, group PDFs, and the contents its orders name.

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub(crate) struct Batch {
    pub id: u8,
    /// In reading order.
    pub inputs: Vec<Input>,
    /// The inputs it names that `day.toml` does not describe.
    pub inputs_unknown: Vec<u8>,
    /// In printing order.
    pub orders: Vec<Order>,
    pub left_out: Vec<LeftOut>,
    /// The pages in no copy.
    pub left_out_pages: Vec<LeftOutPages>,
    /// In printing order.
    pub groups: Vec<Group>,
    pub contents: BTreeMap<u16, Content>,
}

#[derive(Clone, Debug)]
pub(crate) struct Input {
    pub pdf: u8,
    pub sha256: String,
    pub filename: String,
    pub page_count: u16,
}

/// A copy printed: its rows of `label-pages.csv`, part 1 first.
#[derive(Clone, Debug)]
pub(crate) struct Order {
    /// The main one of a label for two orders.
    pub order_id: String,
    pub other_order_ids: Vec<String>,
    /// The label as printed: its tracking ID and courier code, empty when none.
    pub tracking_id: String,
    pub courier: String,
    pub content: u16,
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
    pub group: String,
    /// The page of the group PDF each of its pages is on, as `label-pages.csv` says; 0 when it says none.
    pub output_pages: Vec<u16>,
    pub shop: Option<String>,
}

impl Order {
    /// Every Order ID of its label.
    pub fn order_ids(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.order_id).chain(&self.other_order_ids)
    }

    /// Whether `other` is the same label: an order saved again on its date must differ.
    pub fn same_label(&self, other: &Order) -> bool {
        self.tracking_id == other.tracking_id
            && self.courier == other.courier
            && self.page_end - self.page_start == other.page_end - other.page_start
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub code: String,
    pub file: String,
}

#[derive(Clone, Debug)]
pub(crate) struct Content {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug)]
pub(crate) struct Item {
    pub quantity: u16,
}

/// A copy not printed: a row of `label-pages.csv` with an Order ID and no group.
#[derive(Clone, Debug)]
pub(crate) struct LeftOut {
    pub order_id: String,
    pub other_order_ids: Vec<String>,
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
    /// Why, as `problems.toml` says on its part 1; none when it says none.
    pub reason: Option<Reason>,
}

/// A run of an input's pages in no copy.
#[derive(Clone, Debug)]
pub(crate) struct LeftOutPages {
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
}

/// Why a copy was left out (`problems.toml`): the same label as the batch's printed copy, an order
/// whose copies differ and none printed, or saved in another batch of the date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reason {
    Repeat,
    ChangedCopies,
    SavedEarlier,
}

impl Reason {
    pub fn of(kind: &str) -> Option<Self> {
        match kind {
            "repeat" => Some(Self::Repeat),
            "changed_copies" => Some(Self::ChangedCopies),
            "saved_earlier" => Some(Self::SavedEarlier),
            _ => None,
        }
    }
}

/// The number of pages from `start` to `end`.
pub(crate) fn pages(start: u16, end: u16) -> u64 {
    u64::from(end.saturating_sub(start)) + 1
}
