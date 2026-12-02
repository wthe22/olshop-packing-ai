//! A summary as its parts, in the order the PDF prints them: what the summary PDF and the day
//! summary draw, and what the app's Summary screen shows (ui/summary.md). Built without PDFium.

use packing_engine::ids::BatchId;
use serde::Serialize;

pub use crate::facts::{Count, Row, Section};
pub use crate::summary_pdf::content::ContentRow;

/// The pick part's heading.
pub(crate) const PICKS_HEADING: &str = "Pick summary (units to take from stock)";
pub(crate) const INPUTS_HEADING: &str = "Inputs";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SummaryView {
    /// `Summary · All accounts · 2026-10-07 · batch 2`, the PDF's title.
    pub title: String,
    /// The header's counts; the PDF adds the time it was printed.
    pub counts: String,
    pub parts: Vec<Part>,
}

/// One part under its heading bar. The PDF starts a part of another kind than the one before on a
/// new page; the inputs are facts there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Part {
    /// Ruled rows: the accounts, couriers, a batch as its Day card.
    Facts(Section),
    /// The label PDFs each batch was read from, with where their pages went.
    Inputs {
        heading: String,
        batches: Vec<BatchInputs>,
    },
    /// Numbered order contents with their orders: a group of a batch, or the day's contents.
    Contents {
        heading: String,
        right: String,
        rows: Vec<ContentRow>,
    },
    /// The units to take from stock per item.
    Picks { heading: String, rows: Vec<Pick> },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Pick {
    pub units: i64,
    pub item: String,
}

/// A batch's label PDFs in reading order, and its ledger.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BatchInputs {
    /// Named on the day summary, which lists every batch's; none on a batch's own summary.
    pub batch: Option<BatchId>,
    pub files: Vec<InputFile>,
    pub ledger: Ledger,
}

/// A label PDF as the batch read it: the name it had, its pages, its short hash and its shops.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct InputFile {
    pub name: String,
    pub pages: u16,
    pub hash: String,
    /// The shops its orders name, as `day.toml` keeps them; none: no sender on them.
    pub shops: Vec<String>,
}

/// Where a batch's pages went: every page read is written or left out, as a repeat or as saved
/// earlier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Ledger {
    pub read: u32,
    pub written: u32,
    pub repeats: u32,
    pub earlier: u32,
}

impl Part {
    /// The pick part of `picks`; none when there is nothing to pick.
    pub(crate) fn picks(picks: Vec<(i64, String)>) -> Option<Part> {
        (!picks.is_empty()).then(|| Part::Picks {
            heading: PICKS_HEADING.to_string(),
            rows: picks
                .into_iter()
                .map(|(units, item)| Pick { units, item })
                .collect(),
        })
    }

    pub(crate) fn inputs(batches: Vec<BatchInputs>) -> Part {
        Part::Inputs {
            heading: INPUTS_HEADING.to_string(),
            batches,
        }
    }
}
