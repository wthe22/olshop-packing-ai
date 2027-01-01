//! A saved batch as a date's files hold it (data/files.md): the engine builds it from the plan,
//! `packing-store` writes it into `day.toml`, `orders.csv` and `order-contents.toml` and reads it
//! back.

mod accounts;
mod finding_text;
mod time;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use crate::label_order::LabelOrder;
use crate::names::NameSeparators;
use crate::schema::Schema;

pub use self::accounts::{AccountCount, account_counts, of_account, order_units};
pub use self::finding_text::{Named, finding_text};
pub use self::time::Datetime;

/// The shops of the orders `records` wrote, by the input each was written from: each name once,
/// sorted. An input none of whose orders names a shop has no entry.
pub fn input_shops<'a>(
    records: impl IntoIterator<Item = &'a BatchSaved>,
) -> BTreeMap<PdfId, Vec<String>> {
    let mut shops: BTreeMap<PdfId, BTreeSet<&str>> = BTreeMap::new();
    for order in records.into_iter().flat_map(|record| &record.orders) {
        if let Some(shop) = order.shop.as_deref().filter(|shop| !shop.is_empty()) {
            shops.entry(order.pdf).or_default().insert(shop);
        }
    }
    shops
        .into_iter()
        .map(|(pdf, names)| (pdf, names.into_iter().map(str::to_string).collect()))
        .collect()
}

/// The schema version of the TOML files beside the program.
pub const SCHEMA: Schema = Schema::new(1, 0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchSaved {
    pub batch: BatchId,
    /// In reading order.
    pub inputs: Vec<InputPdf>,
    /// The rule used, as it was.
    pub sort_rule: LabelSortRule,
    /// The distinct contents of the batch; an order names one by index.
    pub contents: Vec<OrderContent>,
    /// In printing order: group by group, content by content, then reading position.
    pub orders: Vec<SavedOrder>,
    pub left_out: Vec<LeftOutCopy>,
    /// The pages of its inputs in no copy, in reading order.
    pub left_out_pages: Vec<LeftOutPages>,
    /// The group PDFs in group order, then the summary PDF.
    pub outputs: Vec<OutputFile>,
    pub warnings: Vec<SavedFinding>,
    /// The verifier's errors; only on a batch saved anyway.
    pub errors: Vec<SavedFinding>,
}

/// A label download, stored in the date folder as `{batch} Input {pdf} {short hash}.pdf`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPdf {
    pub pdf: PdfId,
    pub sha256: Sha256,
    /// The name it had when it was chosen.
    pub filename: String,
    pub page_count: u16,
}

/// A named list of label groups, as a batch used it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelSortRule {
    pub name: String,
    /// The order of the labels of a group without one of its own. None: saved before v0.10,
    /// which prints in the legacy order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_order: Option<LabelOrder>,
    pub label_groups: Vec<LabelGroupRule>,
}

impl LabelSortRule {
    /// The order of the labels of a group without one of its own, the legacy order for none.
    pub fn order(&self) -> LabelOrder {
        self.label_order.clone().unwrap_or_else(LabelOrder::legacy)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelGroupRule {
    pub code: String,
    pub name: String,
    /// None: takes every order left; only the last group.
    pub filter: Option<String>,
    /// None: the rule's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_order: Option<LabelOrder>,
}

/// What an order is packed with: its lines as (name, variation, quantity).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OrderContent {
    /// Sorted by name, variant, quantity.
    pub items: Vec<ItemPick>,
}

impl OrderContent {
    /// As Check data shows a content that differs: `Sepatu Standar ×1, Kaos — Merah ×2`.
    pub fn text(&self, separators: &NameSeparators) -> String {
        (self.items.iter())
            .map(|item| {
                let name = separators.display_name(&item.name, &item.variant);
                format!("{name} ×{}", item.quantity)
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ItemPick {
    pub name: String,
    /// Empty for `Default` or none.
    pub variant: String,
    pub quantity: u16,
    /// The item's Seller SKU on the slip; none when the slip prints none. Part of the content: the same
    /// items with other SKUs are another content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sku: Option<String>,
}

/// A label's Order IDs besides its main one: one label for two or more orders of a buyer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OtherOrderIds {
    /// As the label prints them.
    pub ids: Vec<OrderId>,
    /// Its pages after the first that print one of them in place of the main one, each with it.
    pub pages: BTreeMap<u16, OrderId>,
}

impl OtherOrderIds {
    /// `separator` between the IDs; none when there is none.
    pub fn joined(&self, separator: &str) -> Option<String> {
        let ids: Vec<&str> = self.ids.iter().map(OrderId::as_str).collect();
        (!ids.is_empty()).then(|| ids.join(separator))
    }

    /// Every Order ID of the label whose main one is `main`, that one first.
    pub fn with_main(&self, main: &OrderId) -> Vec<OrderId> {
        std::iter::once(main).chain(&self.ids).cloned().collect()
    }
}

/// An order as `pages.csv` holds it: one label printed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedOrder {
    /// The main one of a label for two orders.
    pub order_id: OrderId,
    #[serde(skip)]
    pub other_ids: OtherOrderIds,
    pub tracking_id: Option<TrackingId>,
    pub courier: Option<CourierCode>,
    /// The listed shop found on its label, as the account listed it; none: no sender.
    pub shop: Option<String>,
    /// Index into the batch's `contents`.
    pub content: u16,
    /// The `Qty Total` the slip prints; none on the Shopee-style slip.
    pub total_quantity: Option<u16>,
    pub ship_by_date: Option<Date>,
    pub area: Area,
    pub weight: Weight,
    /// The input that holds the copy written.
    pub pdf: PdfId,
    pub page_start: u16,
    pub page_end: u16,
    /// The label group's code.
    pub group: String,
}

impl SavedOrder {
    /// Every Order ID of its label, the main one first.
    pub fn order_ids(&self) -> Vec<OrderId> {
        self.other_ids.with_main(&self.order_id)
    }

    /// How many orders its label holds beyond the first: 1 for a label of two.
    pub fn combined(&self) -> usize {
        self.other_ids.ids.len()
    }

    /// Whether its label is `id`'s, as its main order or another.
    pub fn is_of(&self, id: &OrderId) -> bool {
        std::iter::once(&self.order_id)
            .chain(&self.other_ids.ids)
            .any(|other| other.same_as(id))
    }
}

/// The receiver's area as the label prints it; a part the layout does not print is none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub province: Option<String>,
    pub city: Option<String>,
    pub district: Option<String>,
}

impl Area {
    /// The parts the label prints, joined by `, ` as Search shows them; empty when none is.
    pub fn joined(&self) -> String {
        [&self.province, &self.city, &self.district]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Whether the label prints no part of it.
    pub fn is_empty(&self) -> bool {
        self.province.is_none() && self.city.is_none() && self.district.is_none()
    }
}

/// The parcel's weight as the label prints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weight {
    Grams(u32),
    /// The layout prints no weight.
    NotPrinted,
}

/// The clue that named an order's courier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CourierClue {
    pub kind: CourierClueKind,
    /// The hash, text or caption that named the courier.
    pub value: Option<String>,
    /// The tracking-ID form that agreed with it.
    pub form: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CourierClueKind {
    Logo,
    Shape,
    Text,
    Form,
    Caption,
    None,
}

impl CourierClueKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CourierClueKind::Logo => "logo",
            CourierClueKind::Shape => "shape",
            CourierClueKind::Text => "text",
            CourierClueKind::Form => "form",
            CourierClueKind::Caption => "caption",
            CourierClueKind::None => "none",
        }
    }
}

/// A copy of an order that was not written, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutCopy {
    pub order_id: OrderId,
    pub pdf: PdfId,
    pub page_start: u16,
    pub page_end: u16,
    #[serde(flatten)]
    pub reason: LeftOutReason,
    /// What its label read as; empty for a copy saved before 4.0, whose values were not kept.
    #[serde(skip)]
    pub read: CopyRead,
}

/// What a copy left out read as: an order's values, its content whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyRead {
    pub other_ids: OtherOrderIds,
    pub tracking_id: Option<TrackingId>,
    pub courier: Option<CourierCode>,
    pub shop: Option<String>,
    pub content: OrderContent,
    pub total_quantity: Option<u16>,
    pub ship_by_date: Option<Date>,
    pub area: Area,
    pub weight: Weight,
}

impl Default for CopyRead {
    fn default() -> Self {
        Self {
            other_ids: OtherOrderIds::default(),
            tracking_id: None,
            courier: None,
            shop: None,
            content: OrderContent { items: Vec::new() },
            total_quantity: None,
            ship_by_date: None,
            area: Area::default(),
            weight: Weight::NotPrinted,
        }
    }
}

/// Stored as `reason` and `kept`: the copy written for a repeat, the batch that saved it earlier;
/// no `kept` for a repeat the owner left out whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "reason", content = "kept", rename_all = "snake_case")]
pub enum LeftOutReason {
    Repeat { pdf: PdfId, page_start: u16 },
    RepeatNoneKept,
    SavedEarlier { batch: BatchId },
}

/// A run of an input's pages in no copy, all for one reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftOutPages {
    pub pdf: PdfId,
    pub page_start: u16,
    pub page_end: u16,
    pub reason: PageReason,
}

/// Why a page is in no copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageReason {
    /// The shop's packing list, not a shipping label.
    PackingList,
    /// No label, and no label before it to continue.
    NotALabel,
    /// A label whose Order ID was neither found nor typed.
    NoOrderId,
    /// A page naming another order than the label before it.
    OtherOrder,
}

impl PageReason {
    /// Its type in `problems.toml`.
    pub fn kind(self) -> &'static str {
        match self {
            PageReason::PackingList => "packing_list",
            PageReason::NotALabel => "not_a_label",
            PageReason::NoOrderId => "no_order_id",
            PageReason::OtherOrder => "other_order",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputFile {
    /// The name in the date folder.
    pub file: String,
    /// The label group's code; none for the summary PDF.
    pub group: Option<String>,
}

/// A warning or an error, as shown, with what it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: FindingKind,
    pub pdf: Option<PdfId>,
    pub page: Option<u16>,
    pub order_id: Option<OrderId>,
    /// The Order ID or tracking ID typed, or the courier picked, for the problem it answers.
    pub answer: Option<String>,
    pub text: String,
}

/// What a finding is about (`courier_unknown`): the reader
/// and the verifier name their own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FindingKind(String);

impl FindingKind {
    pub fn new(kind: impl Into<String>) -> Self {
        Self(kind.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A finding as a saved batch keeps it: its kind (a `problems.toml` type), the input, page,
/// order and group PDF it names, if any, the owner's answer, and its words, which a date's files do
/// not hold: they are made again from the rest ([`finding_text`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFinding {
    pub kind: FindingKind,
    pub pdf: Option<PdfId>,
    pub page: Option<u16>,
    pub order_id: Option<OrderId>,
    /// The verifier's: the group PDF it is about.
    pub group: Option<String>,
    pub answer: Option<String>,
    pub text: String,
}

impl From<&Finding> for SavedFinding {
    fn from(finding: &Finding) -> Self {
        Self {
            kind: finding.kind.clone(),
            pdf: finding.pdf,
            page: finding.page,
            order_id: finding.order_id.clone(),
            group: None,
            answer: finding.answer.clone(),
            text: finding.text.clone(),
        }
    }
}

/// A file's SHA-256 as 64 lower-case hex characters: an input's or an output's name and proof.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256(String);

impl Sha256 {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first 12 characters: the short hash an input's file name and the summaries show. A
    /// made-up hash shorter than that is all of it.
    pub fn short(&self) -> &str {
        let end = self
            .0
            .char_indices()
            .nth(12)
            .map_or(self.0.len(), |(at, _)| at);
        &self.0[..end]
    }
}

impl TryFrom<String> for Sha256 {
    type Error = String;

    /// Any text but an empty one: a hash that is not a SHA-256 is kept, and the input it names is
    /// warned about as changed.
    fn try_from(hex: String) -> Result<Self, String> {
        match hex.trim().is_empty() {
            true => Err("a SHA-256 is empty".to_string()),
            false => Ok(Self(hex)),
        }
    }
}

impl From<Sha256> for String {
    fn from(sha: Sha256) -> String {
        sha.0
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
