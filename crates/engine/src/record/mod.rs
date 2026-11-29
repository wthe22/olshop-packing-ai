//! The records of the journal (records.md): what one line of `journal.jsonl` says. The engine
//! builds a batch's record from its plan; `packing-store` seals, appends and folds them. A field
//! or a record type an older copy may pass over is added without a new major version; a field that
//! changes meaning is not.

mod accounts;
mod time;

use std::fmt;

use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use crate::schema::Schema;

pub use self::accounts::{AccountCount, account_counts, of_account, order_units};
pub use self::time::Datetime;

/// The schema version of a date's journal (its `started` record): one date for every account.
/// 2.1: an item carries its `sku`; a saved order no longer writes its SKUs or its pickup code (its
/// tracking ID is the pickup code).
pub const JOURNAL_SCHEMA: Schema = Schema::new(2, 1);

/// The schema version of the TOML files beside the program.
pub const SCHEMA: Schema = Schema::new(1, 0);

/// The schema version of `order-contents.toml`. 1.1: an item has its `sku`.
pub const ORDER_CONTENTS_SCHEMA: Schema = Schema::new(1, 1);

/// One line of the journal: the numbering every record carries, then its own fields.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub seq: u32,
    pub time: Datetime,
    /// The version of the app that wrote the line.
    pub app: String,
    #[serde(flatten)]
    pub body: RecordBody,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RecordBody {
    Started(Started),
    BatchSaved(BatchSaved),
    BatchReverted(BatchReverted),
    PrintedMarked(PrintedMarked),
    PrintSent(PrintSent),
    OutputRestored(OutputRestored),
    ReprintMade(ReprintMade),
    AreasFilled(AreasFilled),
    WeightsFilled(WeightsFilled),
    ShopsFilled(ShopsFilled),
    CouriersFilled(CouriersFilled),
    Recovered(Recovered),
}

impl RecordBody {
    /// Every `type` this copy reads; a line of another type is a newer copy's, passed over.
    pub const KINDS: [&'static str; 12] = [
        "started",
        "batch_saved",
        "batch_reverted",
        "printed_marked",
        "print_sent",
        "output_restored",
        "reprint_made",
        "areas_filled",
        "weights_filled",
        "shops_filled",
        "couriers_filled",
        "recovered",
    ];

    /// The record's `type`, as the line writes it.
    pub fn kind(&self) -> &'static str {
        match self {
            RecordBody::Started(_) => "started",
            RecordBody::BatchSaved(_) => "batch_saved",
            RecordBody::BatchReverted(_) => "batch_reverted",
            RecordBody::PrintedMarked(_) => "printed_marked",
            RecordBody::PrintSent(_) => "print_sent",
            RecordBody::OutputRestored(_) => "output_restored",
            RecordBody::ReprintMade(_) => "reprint_made",
            RecordBody::AreasFilled(_) => "areas_filled",
            RecordBody::WeightsFilled(_) => "weights_filled",
            RecordBody::ShopsFilled(_) => "shops_filled",
            RecordBody::CouriersFilled(_) => "couriers_filled",
            RecordBody::Recovered(_) => "recovered",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Started {
    pub schema: String,
    /// Equals the date folder's name.
    pub date: Date,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchSaved {
    pub batch: BatchId,
    /// True: replaces the newest live batch under the same number.
    pub amends: bool,
    /// In reading order.
    pub inputs: Vec<InputPdf>,
    /// The rule used, as it was.
    pub sort_rule: LabelSortRule,
    /// The distinct contents of the batch; an order names one by index.
    pub contents: Vec<OrderContent>,
    /// In printing order: group by group, content by content, then reading position.
    pub orders: Vec<SavedOrder>,
    pub left_out: Vec<LeftOutCopy>,
    /// The group PDFs in group order, then the summary PDF.
    pub outputs: Vec<OutputFile>,
    pub warnings: Vec<Finding>,
    /// The verifier's errors; only on a batch saved anyway.
    pub errors: Vec<Finding>,
}

/// A label download, stored in the date folder as `{batch} Input {pdf} {short hash}.pdf`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPdf {
    pub pdf: PdfId,
    pub sha256: Sha256,
    /// The name it had when it was chosen.
    pub filename: String,
    pub size: u64,
    pub page_count: u16,
    /// Of the chosen file.
    pub create_time: Datetime,
    pub modify_time: Datetime,
}

/// A named list of label groups, as a batch used it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelSortRule {
    pub name: String,
    pub label_groups: Vec<LabelGroupRule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LabelGroupRule {
    pub code: String,
    pub name: String,
    /// None: takes every order left; only the last group.
    pub filter: Option<String>,
}

/// What an order is packed with: its lines as (name, variation, quantity).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OrderContent {
    /// Sorted by name, variant, quantity.
    pub items: Vec<ItemPick>,
}

/// As the Plan screen and a Day group row print it: `Sepatu Standar ×1, Kaos (Merah) ×2`.
impl fmt::Display for OrderContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, item) in self.items.iter().enumerate() {
            if at > 0 {
                f.write_str(", ")?;
            }
            let name = crate::orders::display_name(&item.name, &item.variant);
            write!(f, "{name} ×{}", item.quantity)?;
        }
        Ok(())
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedOrder {
    pub order_id: OrderId,
    pub tracking_id: Option<TrackingId>,
    pub courier: Option<CourierCode>,
    pub courier_clue: CourierClue,
    /// Written by 2.0 only and never read: an order's account is the account that lists its shop now
    /// (accounts.md). Kept, and written back only as read, so the field is not named as unknown.
    #[serde(rename = "account", default, skip_serializing_if = "Option::is_none")]
    pub account_of_2_0: Option<String>,
    /// The listed shop found on its label, as the account listed it; none: no sender.
    pub shop: Option<String>,
    /// Index into the batch's `contents`.
    pub content: u16,
    /// Written by 2.0 only: the Seller SKU of each of its content's items, in their order.
    /// The fold moves them into the content's items; a saved order of 2.1 never writes them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skus: Vec<Option<String>>,
    /// The `Qty Total` the slip prints; none on the Shopee-style slip.
    pub total_quantity: Option<u16>,
    pub ship_by_date: Option<Date>,
    /// Written by 2.0 only: the instant-service label's pickup code, read to give an order with no
    /// tracking ID its tracking ID. A saved order of 2.1 never writes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pickup_code: Option<String>,
    /// None: saved before the area was read, until an `areas_filled` record names the order.
    pub area: Option<Area>,
    /// None: saved before the weight was read, until a `weights_filled` record names the order.
    pub weight: Option<Weight>,
    /// The input that holds the copy written.
    pub pdf: PdfId,
    pub page_start: u16,
    pub page_end: u16,
    /// The label group's code.
    pub group: String,
}

/// The receiver's area as the label prints it; a part the layout does not print is none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Area {
    pub province: Option<String>,
    pub city: Option<String>,
    pub district: Option<String>,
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
    /// The hash, text or tag that named the courier.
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
    Tag,
    None,
}

impl CourierClueKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CourierClueKind::Logo => "logo",
            CourierClueKind::Shape => "shape",
            CourierClueKind::Text => "text",
            CourierClueKind::Form => "form",
            CourierClueKind::Tag => "tag",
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputFile {
    /// The name in the date folder.
    pub file: String,
    /// The label group's code; none for the summary PDF.
    pub group: Option<String>,
    pub pages: u16,
    pub size: u64,
    pub sha256: Sha256,
}

/// A warning or an error, as shown, with what it names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: FindingKind,
    pub pdf: Option<PdfId>,
    pub page: Option<u16>,
    pub order_id: Option<OrderId>,
    pub text: String,
}

/// What a finding is about (`slip_total_differs`, `courier_unknown`, `page_doubled`): the reader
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchReverted {
    pub batch: BatchId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintedMarked {
    pub batch: BatchId,
    pub group: String,
    pub printed: bool,
}

/// **Print** opened the preview of a group PDF (`sent: true`), or its *Sent* mark was taken back.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrintSent {
    pub batch: BatchId,
    pub group: String,
    pub sent: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputRestored {
    pub batch: BatchId,
    pub file: String,
    pub pages: u16,
    pub size: u64,
    pub sha256: Sha256,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReprintMade {
    /// 1, 2, … within the date.
    pub number: u8,
    pub file: String,
    pub pages: u16,
    pub size: u64,
    pub sha256: Sha256,
    /// In printing order.
    pub orders: Vec<ReprintedOrder>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReprintedOrder {
    pub order_id: OrderId,
    /// The date the order was saved.
    pub date: Date,
    pub batch: BatchId,
    /// Its input, in the date folder: the bytes of this hash.
    pub sha256: Sha256,
    pub page_start: u16,
    pub page_end: u16,
}

impl SavedOrder {
    /// Saved by v0.4, which kept the account and not the shop, until a `shops_filled` record names it.
    pub fn shop_unread(&self) -> bool {
        self.shop.is_none() && self.account_of_2_0.is_some()
    }

    /// Saved before its area, its weight or its shop was read from its label.
    pub fn unread(&self) -> bool {
        self.area.is_none() || self.weight.is_none() || self.shop_unread()
    }
}

/// The area of every order of a batch saved before the area was read, read from its stored inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AreasFilled {
    pub batch: BatchId,
    /// In the batch's printing order.
    pub orders: Vec<OrderArea>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderArea {
    pub order_id: OrderId,
    #[serde(flatten)]
    pub area: Area,
}

/// The weight of every order of a batch saved before the weight was read, read from its stored
/// inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeightsFilled {
    pub batch: BatchId,
    /// In the batch's printing order.
    pub orders: Vec<OrderWeight>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderWeight {
    pub order_id: OrderId,
    pub weight: Weight,
}

/// The shop of every order of a batch saved by v0.4, which kept the account only, read from its
/// stored inputs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShopsFilled {
    pub batch: BatchId,
    /// In the batch's printing order.
    pub orders: Vec<OrderShop>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderShop {
    pub order_id: OrderId,
    /// The listed shop the label shows, else its sender as printed; none: no sender.
    pub shop: Option<String>,
}

/// The tracking ID or the courier of orders saved without one, read again from the batch's stored
/// inputs when the Update reads them: what the label gives now, where the order had none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouriersFilled {
    pub batch: BatchId,
    /// In the batch's printing order.
    pub orders: Vec<OrderCourier>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderCourier {
    pub order_id: OrderId,
    /// Given only to an order that had none.
    pub tracking_id: Option<TrackingId>,
    /// Given, with its clue, only to an order that had none.
    pub courier: Option<CourierCode>,
    pub courier_clue: CourierClue,
}

/// The cut-off tail of an append that did not finish.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recovered {
    pub dropped_bytes: u64,
    /// The bytes as UTF-8, invalid ones replaced.
    pub dropped_text: String,
}

/// A file's SHA-256 as 64 lower-case hex characters: an input's or an output's name and proof.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Sha256(String);

impl Sha256 {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first 12 characters: the short hash an input's file name and the summaries show.
    pub fn short(&self) -> &str {
        &self.0[..12]
    }
}

impl TryFrom<String> for Sha256 {
    type Error = String;

    fn try_from(hex: String) -> Result<Self, String> {
        let valid = hex.len() == 64 && hex.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        if valid {
            Ok(Self(hex))
        } else {
            Err(format!("{hex:?} is not a SHA-256 in lower-case hex"))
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
