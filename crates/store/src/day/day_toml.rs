//! `day.toml` as written and read: the date's inputs, sort rules, live batches with their group
//! PDFs, marks and order contents, and the reprints an older version made. Its last line,
//! `# sha256: <hex>`, is the SHA-256 of the text before it.

use jiff::civil::Date;
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId};
use packing_engine::record::{
    Datetime, ItemPick, LabelSortRule, LeftOutCopy, LeftOutPages, Sha256,
};
use packing_engine::schema::Schema;
use serde::{Deserialize, Serialize};

use super::numbered::Numbered;
use crate::files::sha256_of_bytes;

/// 3.1: the date's truth; a group's `press_print_time` and `is_printed`; an input's `shops`.
/// 3.2: a batch's `left_out_pages`.
pub const DAY_TOML_SCHEMA: Schema = Schema::new(3, 2);

const SEAL: &str = "# sha256: ";

#[derive(Serialize, Deserialize)]
pub(super) struct Root {
    pub schema: String,
    pub date: Date,
    pub orders_csv_sha256: Sha256,
    pub order_contents_sha256: Sha256,
    #[serde(default)]
    pub input_pdfs: Numbered<LabelPdf>,
    #[serde(default)]
    pub label_sort_rules: Numbered<LabelSortRule>,
    #[serde(default)]
    pub label_batches: Vec<LabelBatch>,
    #[serde(default)]
    pub reprints: Vec<Reprint>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct LabelPdf {
    pub filename: String,
    pub size: u64,
    pub hash_sha256: Sha256,
    pub create_time: Datetime,
    pub modify_time: Datetime,
    pub order_count: u16,
    pub page_count: u16,
    pub earliest_ship_by_date: Option<Date>,
    pub latest_ship_by_date: Option<Date>,
    #[serde(default)]
    pub couriers: Vec<CourierCode>,
    /// The shops named by the orders written from it, by name; none: no sender on them.
    #[serde(default)]
    pub shops: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct LabelBatch {
    pub id: BatchId,
    pub create_time: Datetime,
    pub modify_time: Datetime,
    pub input_pdfs: Vec<PdfId>,
    pub sort_rule_id: u16,
    pub result_groups: Vec<LabelGroup>,
    #[serde(default)]
    pub picking_list: Vec<ItemPick>,
    pub earliest_ship_by_date: Option<Date>,
    pub latest_ship_by_date: Option<Date>,
    #[serde(default)]
    pub couriers: Vec<CourierCode>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub errors: Vec<String>,
    #[serde(default)]
    pub left_out: Vec<LeftOutCopy>,
    #[serde(default)]
    pub left_out_pages: Vec<LeftOutPages>,
    pub order_count: u16,
    pub summary_pdf_path: String,
}

#[derive(Serialize, Deserialize)]
pub(super) struct LabelGroup {
    pub code: String,
    pub output_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press_print_time: Option<Datetime>,
    #[serde(default)]
    pub is_printed: bool,
    #[serde(default)]
    pub order_contents: Vec<OrderContentSummary>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct OrderContentSummary {
    pub content_id: u16,
    pub order_count: u16,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Reprint {
    pub number: u8,
    pub output_path: String,
    pub order_ids: Vec<OrderId>,
}

/// The text with its last line: the SHA-256 of the text before it.
pub(crate) fn sealed(text: String, sha256: &Sha256) -> String {
    format!("{text}{SEAL}{sha256}\n")
}

/// The text before the last line, and the SHA-256 that line names; none when the last line is
/// not a seal.
pub fn unseal(text: &str) -> Option<(&str, &str)> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let at = body.rfind('\n').map_or(0, |at| at + 1);
    let hex = body[at..].strip_prefix(SEAL)?.trim_end_matches('\r');
    Some((&text[..at], hex))
}

/// The text before the seal; all of it when its last line is no seal (a `day.toml` written by hand).
pub(crate) fn body_of(text: &str) -> &str {
    unseal(text).map_or(text, |(body, _)| body)
}

/// Whether the last line is a seal and names the SHA-256 of the text before it. One that does not
/// hold is only warned about: the file was changed outside the program, and is read as it is.
pub(crate) fn seal_holds(text: &str) -> bool {
    unseal(text).is_some_and(|(body, seal)| sha256_of_bytes(body.as_bytes()).as_str() == seal)
}
