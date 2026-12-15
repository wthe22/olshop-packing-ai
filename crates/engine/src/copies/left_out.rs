//! The pages a batch places in no copy, and the values the owner gives for what a label does not
//! print. A page that cannot be placed never stops the read: it is left out with its reason, and
//! the pages that continue it go with it.

use std::collections::BTreeMap;

use crate::ids::{CourierCode, OrderId, TrackingId};

/// A page of a batch: its input by its place in the reading order, and its number counted from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageAt {
    pub input: usize,
    pub page: u16,
}

/// Why a page is in no copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageLeftOut {
    /// A page headed `Packing List`: the shop's list, not a shipping label.
    PackingList,
    /// No label part, and no label before it in its input to continue.
    NotLabel,
    /// A label with no Order ID found or given.
    NoOrderId,
    /// A page that names another order than the label right before it.
    OtherOrder { order_id: OrderId, after: OrderId },
}

/// A page in no copy, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOutPage {
    pub at: PageAt,
    pub reason: PageLeftOut,
}

/// The values the owner gives where a label prints none (typed or chosen at the read's questions),
/// or that a saved batch keeps when its labels are read again. Each is used only where the label
/// gives nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Given {
    /// By the label page.
    pub order_ids: BTreeMap<PageAt, OrderId>,
    /// By the copy's first page.
    pub tracking_ids: BTreeMap<PageAt, TrackingId>,
    /// By the copy's first page.
    pub couriers: BTreeMap<PageAt, CourierCode>,
}

/// Which of a copy's values were given, not read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GivenFields {
    pub order_id: bool,
    pub tracking_id: bool,
    pub courier: bool,
}

/// `1–3, 7`: the pages, a run of three or more written as its ends.
pub fn page_list(pages: &[u16]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut at = 0;
    while at < pages.len() {
        let mut end = at;
        while end + 1 < pages.len() && pages[end + 1] == pages[end] + 1 {
            end += 1;
        }
        if end - at >= 2 {
            parts.push(format!("{}–{}", pages[at], pages[end]));
        } else {
            parts.extend(pages[at..=end].iter().map(u16::to_string));
        }
        at = end + 1;
    }
    parts.join(", ")
}
