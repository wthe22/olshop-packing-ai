//! A summary as its parts, in the order the PDF prints them: what the summary PDF and the day
//! summary draw, and what the app's Summary screen shows (ui/summary.md). Built without PDFium.

use jiff::civil::Date;
use packing_engine::ids::BatchId;
use serde::Serialize;

pub use crate::section::{Count, Row, Section};
pub use crate::summary_pdf::content::{ContentRow, ItemLine};

/// The pick part's heading.
pub(crate) const PICKS_HEADING: &str = "Pick summary (units to take from stock)";
pub(crate) const INPUTS_HEADING: &str = "Inputs";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SummaryView {
    /// `Summary · All accounts · 2026-10-07 · batch 2`, the PDF's title.
    pub title: String,
    /// The header's counts; the PDF adds the time it was printed.
    pub counts: String,
    /// The same counts as numbers, for the screen's figures.
    pub totals: Totals,
    pub parts: Vec<Part>,
    /// Each item's units and each order content's labels shown with their share of all: on the
    /// summary of several dates, which tells what sold most.
    pub shares: bool,
}

/// What a summary counts: its orders and units, and the batches and group PDFs that hold them (a
/// summary of several dates counts no groups: they differ from date to date).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    pub orders: usize,
    pub units: u32,
    pub batches: usize,
    pub groups: usize,
}

/// One part under its heading bar. The PDF starts a part of another kind than the one before on a
/// new page; the inputs are facts there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Part {
    /// Ruled rows: a batch as its Day card, the warnings, the versions.
    Facts(Section),
    /// The batch's sort rule: the order of its labels, then each group with its filter and the
    /// order of its own labels. The PDF draws it as facts, the order under its bar.
    Rule {
        heading: String,
        /// `Labels: Ship by A to Z`: the order of the groups without one of their own.
        label_order: String,
        groups: Vec<RuleGroup>,
    },
    /// Names with their counts, short enough to stand beside each other on the screen: the
    /// accounts, the couriers. The PDF draws them as facts.
    Counts(Section),
    /// Each date of a summary of several dates, oldest first.
    Days { heading: String, rows: Vec<DayRow> },
    /// The label PDFs each batch was read from, with where their pages went.
    Inputs {
        heading: String,
        batches: Vec<BatchInputs>,
    },
    /// Numbered order contents with their labels: a group of a batch, or the day's contents.
    Contents {
        heading: String,
        right: String,
        /// The line under a batch's group bar: the order of its labels, `Labels: Ship by A to Z`;
        /// none for the contents of a date or of several.
        label_order: Option<String>,
        rows: Vec<ContentRow>,
    },
    /// The units to take from stock per item.
    Picks { heading: String, rows: Vec<Pick> },
}

/// A group of the batch's sort rule as the batch saved it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuleGroup {
    pub code: String,
    pub name: String,
    /// None: it takes every order left.
    pub filter: Option<String>,
    /// The order of its own labels in words; none: the rule's.
    pub label_order: Option<String>,
}

/// A date's orders, units and batches.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DayRow {
    pub date: Date,
    pub orders: usize,
    pub units: u32,
    pub batches: usize,
}

/// The units of one item to take from stock: its name up to the first `|`, its variation, empty for
/// none, and its Seller SKU.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pick {
    pub units: i64,
    pub name: String,
    pub variant: String,
    pub sku: Option<String>,
}

/// A batch's label PDFs in reading order, and its ledger.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BatchInputs {
    /// Named on the day summary, which lists every batch's; none on a batch's own summary.
    pub batch: Option<BatchId>,
    pub files: Vec<InputFile>,
    pub ledger: Ledger,
}

/// A label PDF as the batch read it: the name it had, its pages, its short hash and its shops; the
/// orders written from it and how many of them share a label with one before, its pages left out, and the warnings and errors that name it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InputFile {
    pub name: String,
    pub pages: u16,
    pub hash: String,
    /// The shops its orders name, as `day.toml` keeps them; none: no sender on them.
    pub shops: Vec<String>,
    pub orders: u32,
    pub combined: u32,
    /// Its pages in no written copy.
    pub left_out: u32,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

/// Where a batch's pages went: every page read is written or left out, as a repeat, as saved
/// earlier, or as a page that could not be read as a label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Ledger {
    pub read: u32,
    pub written: u32,
    pub repeats: u32,
    pub earlier: u32,
    pub unread: u32,
}

impl Part {
    /// The pick part of `picks` under `heading`; none when there is nothing to pick.
    pub(crate) fn picks(heading: &str, picks: Vec<Pick>) -> Option<Part> {
        (!picks.is_empty()).then(|| Part::Picks {
            heading: heading.to_string(),
            rows: picks,
        })
    }

    pub(crate) fn inputs(batches: Vec<BatchInputs>) -> Part {
        Part::Inputs {
            heading: INPUTS_HEADING.to_string(),
            batches,
        }
    }
}
