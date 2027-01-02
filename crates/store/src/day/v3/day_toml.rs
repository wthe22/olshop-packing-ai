//! `day.toml` 3.x as read by the migration: the date's inputs, sort rules and live batches with
//! their group PDFs, marks and copies left out. What 4.0 counts again (an input's counts and shops,
//! a batch's picking list) and the reprints, which are gone, are not read.

use jiff::civil::Date;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{Datetime, LeftOutCopy, LeftOutPages, Sha256};
use packing_engine::schema::Schema;
use serde::Deserialize;

use super::super::numbered::Numbered;
use super::super::sort_rules::own_order_by;

/// 3.1: the date's truth; a group's `press_print_time` and `is_printed`; an input's `shops`.
/// 3.2: a batch's `left_out_pages`.
pub const DAY_TOML_SCHEMA: Schema = Schema::new(3, 2);

#[derive(Deserialize)]
pub(super) struct Root {
    pub schema: String,
    pub date: Date,
    #[serde(default)]
    pub input_pdfs: Numbered<LabelPdf>,
    #[serde(default)]
    pub label_sort_rules: Numbered<SortRule>,
    #[serde(default)]
    pub label_batches: Vec<LabelBatch>,
}

#[derive(Deserialize)]
pub(super) struct LabelPdf {
    pub filename: String,
    pub hash_sha256: Sha256,
    pub page_count: u16,
}

#[derive(Deserialize)]
pub(super) struct SortRule {
    pub name: String,
    #[serde(default, deserialize_with = "own_order_by")]
    pub label_order: Option<LabelOrder>,
    pub label_groups: Vec<GroupRule>,
}

#[derive(Deserialize)]
pub(super) struct GroupRule {
    pub code: String,
    pub name: String,
    pub filter: Option<String>,
    #[serde(default, deserialize_with = "own_order_by")]
    pub label_order: Option<LabelOrder>,
}

#[derive(Deserialize)]
pub(super) struct LabelBatch {
    pub id: BatchId,
    pub create_time: Datetime,
    pub modify_time: Datetime,
    pub input_pdfs: Vec<PdfId>,
    pub sort_rule_id: u16,
    pub result_groups: Vec<LabelGroup>,
    #[serde(default)]
    pub left_out: Vec<LeftOutCopy>,
    #[serde(default)]
    pub left_out_pages: Vec<LeftOutPages>,
    pub order_count: u16,
}

#[derive(Deserialize)]
pub(super) struct LabelGroup {
    pub code: String,
    pub output_path: String,
    #[serde(default)]
    pub press_print_time: Option<Datetime>,
    #[serde(default)]
    pub is_printed: bool,
}
