//! `day.toml` 4.1: what the owner did. The inputs, the sort rules as used, the live batches with
//! their group PDFs and marks: enough to make the date again from its inputs, with no value typed
//! and no choice made. Its last line is its seal.

use jiff::civil::Date;
use packing_engine::ids::PdfId;
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{Datetime, LabelGroupRule, LabelSortRule, Sha256};
use packing_engine::schema::Schema;
use serde::{Deserialize, Serialize};

use super::numbered::Numbered;
use super::sort_rules::{order_by, own_order_by};

/// 4.0: a date is six files; `day.toml` holds what the owner did, the rest is in the others.
/// 4.1: `sort_rule_syntax`; the pages are in `label-pages.csv`, which was `pages.csv`.
pub const DAY_TOML_SCHEMA: Schema = Schema::new(4, 1);

#[derive(Serialize, Deserialize)]
pub(super) struct Root {
    pub schema: String,
    /// The syntax the filters and label orders of `sort_rules` are written in; 4.0 has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_rule_syntax: Option<i64>,
    pub date: Date,
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub input_pdfs: Numbered<InputToml>,
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub sort_rules: Numbered<SortRuleToml>,
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub print_batches: Numbered<PrintBatch>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct InputToml {
    pub file_name: String,
    pub sha256: Sha256,
    pub page_count: u16,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct SortRuleToml {
    pub name: String,
    #[serde(deserialize_with = "order_by")]
    pub order_by: LabelOrder,
    pub groups: Vec<GroupToml>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct GroupToml {
    pub code: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    #[serde(
        default,
        deserialize_with = "own_order_by",
        skip_serializing_if = "Option::is_none"
    )]
    pub order_by: Option<LabelOrder>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct PrintBatch {
    pub create_time: Datetime,
    pub modify_time: Datetime,
    pub input_pdfs: Vec<PdfId>,
    pub sort_rule_id: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group_pdfs: Vec<GroupPdf>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct GroupPdf {
    pub code: String,
    pub file_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press_print_time: Option<Datetime>,
    #[serde(default)]
    pub is_printed: bool,
}

impl From<&LabelSortRule> for SortRuleToml {
    /// A rule saved with no order of its own takes the legacy order: `day.toml` always names one.
    fn from(rule: &LabelSortRule) -> Self {
        SortRuleToml {
            name: rule.name.clone(),
            order_by: rule.order(),
            groups: (rule.label_groups.iter())
                .map(|group| GroupToml {
                    code: group.code.clone(),
                    name: group.name.clone(),
                    filter: group.filter.clone(),
                    order_by: group.label_order.clone(),
                })
                .collect(),
        }
    }
}

impl From<SortRuleToml> for LabelSortRule {
    fn from(rule: SortRuleToml) -> Self {
        LabelSortRule {
            name: rule.name,
            label_order: Some(rule.order_by),
            label_groups: (rule.groups.into_iter())
                .map(|group| LabelGroupRule {
                    code: group.code,
                    name: group.name,
                    filter: group.filter,
                    label_order: group.order_by,
                })
                .collect(),
        }
    }
}
