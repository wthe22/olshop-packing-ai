//! One batch as the date's files say it, in the verifier's own types: its inputs, orders, left-out
//! copies, group PDFs and summary PDF, and the contents its orders name.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Clone, Debug)]
pub(crate) struct Batch {
    pub id: u8,
    /// In reading order.
    pub inputs: Vec<Input>,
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

/// A row of `orders.csv`.
#[derive(Clone, Debug)]
pub(crate) struct Order {
    pub order_id: String,
    /// The label as printed: its tracking ID and courier code, empty when none.
    pub tracking_id: String,
    pub courier: String,
    pub content: u16,
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
    pub batch: u8,
    pub group: String,
    pub shop: Option<String>,
}

impl Order {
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

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Content {
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Item {
    pub quantity: u16,
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct LeftOut {
    pub order_id: String,
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
    pub reason: Reason,
    /// None for a repeat left out whole.
    pub kept: Option<Kept>,
}

/// A run of an input's pages in no copy.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct LeftOutPages {
    pub pdf: u8,
    pub page_start: u16,
    pub page_end: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Reason {
    Repeat,
    RepeatNoneKept,
    SavedEarlier,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum Kept {
    Copy { pdf: u8, page_start: u16 },
    Batch { batch: u8 },
}

/// The number of pages from `start` to `end`.
pub(crate) fn pages(start: u16, end: u16) -> u64 {
    u64::from(end.saturating_sub(start)) + 1
}
