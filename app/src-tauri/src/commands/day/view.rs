//! The Day screen's data from a date's fold: the live batches, newest first, each with its group
//! PDFs, accounts, Sent marks, Printed ticks and summary PDF, the copies left out, its warnings and errors;
//! the outputs the open-time checks found missing, the inputs that cannot be used, and a damaged
//! journal.

use std::collections::BTreeSet;
use std::path::Path;

use packing_engine::accounts::Account;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{BatchSaved, LeftOutReason, OrderContent, account_counts};
use packing_engine::sorting::{REST_CODE, REST_NAME};
use packing_store::{InputState, LiveBatch, OlderData, OlderVersion, OutputState};
use serde::Serialize;

use super::edited::EditedNote;
use super::journal::{journal_notes, journal_problem};
use crate::{APP_VERSION, OpenDay};

#[derive(Serialize)]
pub struct GroupPdfView {
    /// The label group's code: the Printed tick names it.
    group: String,
    name: String,
    file: String,
    orders: usize,
    contents: usize,
    /// Its order contents in printing order, each with its orders: the row's **▸**.
    runs: Vec<ContentRun>,
    /// When **Print** opened its preview, `hh:mm`; none once the mark is taken back.
    sent: Option<String>,
    printed: bool,
    problem: Option<FileProblem>,
}

/// One order content of a group PDF and how many orders in a row carry it:
/// `Sepatu Standar Samping Motor ×1`, 80.
#[derive(Debug, PartialEq, Serialize)]
pub struct ContentRun {
    contents: String,
    orders: usize,
}

/// The runs of order contents in printing order: an order of the same content as the one before it
/// joins its run.
fn content_runs(contents: &[OrderContent], orders: &[u16]) -> Vec<ContentRun> {
    let mut runs: Vec<(u16, usize)> = Vec::new();
    for &content in orders {
        match runs.last_mut() {
            Some((last, count)) if *last == content => *count += 1,
            _ => runs.push((content, 1)),
        }
    }
    runs.into_iter()
        .map(|(content, orders)| ContentRun {
            contents: contents
                .get(usize::from(content))
                .map(OrderContent::to_string)
                .unwrap_or_default(),
            orders,
        })
        .collect()
}

/// What the open-time check found of an output: its card offers **Restore**.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileProblem {
    Missing,
    /// Its size is not the one its record names.
    Changed,
}

/// One copy left out of a batch: where it is, and why.
#[derive(Serialize)]
pub struct LeftOutView {
    order_id: String,
    input: String,
    page_start: u16,
    page_end: u16,
    #[serde(flatten)]
    because: LeftOutBecause,
}

#[derive(Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum LeftOutBecause {
    /// A repeat in this batch: the copy written instead.
    Repeat {
        kept_input: String,
        kept_page: u16,
    },
    /// A repeat the owner left out whole: no copy was written.
    RepeatNoneKept,
    SavedEarlier {
        batch: BatchId,
    },
}

/// An account of a batch and its orders there.
#[derive(Serialize)]
pub struct AccountOrders {
    account: String,
    orders: usize,
}

#[derive(Serialize)]
pub struct BatchView {
    batch: BatchId,
    /// `HH:MM` of its newest save.
    time: String,
    /// Saved again by an amend.
    amended: bool,
    sort_rule: String,
    files: usize,
    orders: usize,
    /// Its accounts, most orders first.
    accounts: Vec<AccountOrders>,
    left_out: Vec<LeftOutView>,
    pdfs: Vec<GroupPdfView>,
    summary: String,
    summary_problem: Option<FileProblem>,
    /// The read's warnings, then the verifier's on a batch saved anyway.
    warnings: Vec<String>,
    /// The verifier's errors: only on a batch saved anyway.
    errors: Vec<String>,
    /// The date folder, for *Open* and *Open folder*.
    folder: String,
}

#[derive(Serialize)]
pub struct Totals {
    batches: usize,
    orders: usize,
    pdfs: usize,
}

#[derive(Serialize)]
pub struct DayOverview {
    day: String,
    /// Its PDFs were removed (archive.md): nothing that needs one is offered.
    archived: bool,
    batches: Vec<BatchView>,
    totals: Totals,
    /// What keeps a part of the date from being used: a damaged journal, an input missing or
    /// changed.
    problems: Vec<String>,
    /// Quiet notes: what the journal holds that this version does not know, all of it kept.
    notes: Vec<String>,
    /// The date's files changed outside the program.
    edited: EditedNote,
    /// Data of older versions in the data folder, which is not read.
    older: Vec<OlderView>,
    /// The reprints made on this date.
    reprints: Vec<ReprintRow>,
}

#[derive(Serialize)]
pub struct ReprintRow {
    number: u8,
    /// `HH:MM` when it was made.
    time: String,
    file: String,
    orders: usize,
    pages: u16,
    path: String,
}

pub(super) fn overview(
    day: &OpenDay,
    older: Vec<OlderView>,
    edited: EditedNote,
    accounts: &[Account],
) -> DayOverview {
    let fold = day.journal.fold();
    let output = day.folder.dir();
    let batches: Vec<BatchView> = fold
        .live
        .iter()
        .rev()
        .map(|(batch, live)| batch_view(day, *batch, live, output, accounts))
        .collect();
    let mut problems = Vec::new();
    problems.extend(journal_problem(day.journal.damage()));
    for input in &day.inputs {
        let state = match input.state {
            InputState::Missing => "is missing",
            InputState::Changed => "has changed",
        };
        problems.push(format!(
            "{} of batch {} {state} in the date's input folder. An amend cannot use it.",
            input.filename, input.batch
        ));
    }
    DayOverview {
        day: fold.date.to_string(),
        archived: day.archived,
        totals: Totals {
            batches: batches.len(),
            orders: batches.iter().map(|b| b.orders).sum(),
            pdfs: batches.iter().map(|b| b.pdfs.len()).sum(),
        },
        batches,
        problems,
        notes: journal_notes(&fold.unknown, APP_VERSION),
        edited,
        older,
        reprints: fold
            .reprints
            .iter()
            .map(|reprint| ReprintRow {
                number: reprint.made.number,
                time: reprint.create_time.zoned().strftime("%H:%M").to_string(),
                file: reprint.made.file.clone(),
                orders: reprint.made.orders.len(),
                pages: reprint.made.pages,
                path: output.join(&reprint.made.file).display().to_string(),
            })
            .collect(),
    }
}

fn batch_view(
    day: &OpenDay,
    batch: BatchId,
    live: &LiveBatch,
    output: &Path,
    accounts: &[Account],
) -> BatchView {
    let saved = &live.saved;
    let problem = |file: &str| {
        day.outputs
            .iter()
            .find(|problem| problem.batch == batch && problem.file == file)
            .map(|problem| match problem.state {
                OutputState::Missing => FileProblem::Missing,
                OutputState::Changed => FileProblem::Changed,
            })
    };
    let pdfs = saved
        .outputs
        .iter()
        .filter_map(|file| {
            let group = file.group.as_ref()?;
            let orders: Vec<u16> = saved
                .orders
                .iter()
                .filter(|order| &order.group == group)
                .map(|order| order.content)
                .collect();
            let contents: BTreeSet<u16> = orders.iter().copied().collect();
            let name = if group == REST_CODE {
                REST_NAME.to_string()
            } else {
                saved
                    .sort_rule
                    .label_groups
                    .iter()
                    .find(|rule| &rule.code == group)
                    .map_or_else(String::new, |rule| rule.name.clone())
            };
            Some(GroupPdfView {
                group: group.clone(),
                name,
                file: file.file.clone(),
                orders: orders.len(),
                contents: contents.len(),
                runs: content_runs(&saved.contents, &orders),
                sent: live
                    .sent
                    .get(group)
                    .map(|time| time.zoned().strftime("%H:%M").to_string()),
                printed: live.printed.contains(group),
                problem: problem(&file.file),
            })
        })
        .collect();
    let summary = saved
        .outputs
        .iter()
        .find(|file| file.group.is_none())
        .map_or_else(String::new, |file| file.file.clone());
    BatchView {
        batch,
        time: live.modify_time.zoned().strftime("%H:%M").to_string(),
        amended: saved.amends,
        sort_rule: saved.sort_rule.name.clone(),
        files: saved.inputs.len(),
        orders: saved.orders.len(),
        accounts: account_counts([saved], accounts)
            .into_iter()
            .map(|count| AccountOrders {
                account: count.account,
                orders: count.orders,
            })
            .collect(),
        left_out: left_out(saved),
        pdfs,
        summary_problem: problem(&summary),
        summary,
        warnings: saved.warnings.iter().map(|f| f.text.clone()).collect(),
        errors: saved.errors.iter().map(|f| f.text.clone()).collect(),
        folder: output.display().to_string(),
    }
}

fn left_out(saved: &BatchSaved) -> Vec<LeftOutView> {
    let input = |pdf: &PdfId| {
        saved
            .inputs
            .iter()
            .find(|input| &input.pdf == pdf)
            .map_or_else(String::new, |input| input.filename.clone())
    };
    saved
        .left_out
        .iter()
        .map(|copy| LeftOutView {
            order_id: copy.order_id.to_string(),
            input: input(&copy.pdf),
            page_start: copy.page_start,
            page_end: copy.page_end,
            because: match &copy.reason {
                LeftOutReason::Repeat { pdf, page_start } => LeftOutBecause::Repeat {
                    kept_input: input(pdf),
                    kept_page: *page_start,
                },
                LeftOutReason::RepeatNoneKept => LeftOutBecause::RepeatNoneKept,
                LeftOutReason::SavedEarlier { batch } => {
                    LeftOutBecause::SavedEarlier { batch: *batch }
                }
            },
        })
        .collect()
}

/// One older version's data as the Day screen's note names it.
#[derive(Serialize)]
pub struct OlderView {
    /// `v0.1`, `v0.4` or `v0.7`.
    version: &'static str,
    /// The files and folders that show it; a folder's name ends in `\`.
    names: Vec<String>,
}

pub(super) fn older_views(data_dir: &Path, older: &[OlderData]) -> Vec<OlderView> {
    older
        .iter()
        .map(|found| OlderView {
            version: match found.version {
                OlderVersion::V0_1 => "v0.1",
                OlderVersion::V0_4 => "v0.4",
                OlderVersion::V0_7 => "v0.7",
            },
            names: found
                .names
                .iter()
                .map(|name| {
                    if data_dir.join(name).is_dir() {
                        format!("{name}\\")
                    } else {
                        name.clone()
                    }
                })
                .collect(),
        })
        .collect()
}
