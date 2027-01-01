//! The Day screen's data from a date's files: the live batches, newest first, each with its group
//! PDFs, accounts, Sent marks and Printed ticks, the copies left out, its warnings and errors; the outputs the open-time checks found missing, the inputs that cannot be used, and a date
//! that cannot be written.

use std::collections::BTreeSet;
use std::path::Path;

use packing_engine::ids::{BatchId, PdfId};
use packing_engine::names::NameSeparators;
use packing_engine::record::{BatchSaved, LeftOutReason, OrderContent, PageReason, account_counts};
use packing_engine::reminders::Reminder;
use packing_engine::sorting::{REST_CODE, REST_NAME};
use packing_engine::workflows::Workflows;
use packing_store::{FoundOrder, InputState, LiveBatch, OlderData, OlderVersion, printed};
use serde::Serialize;

use super::damage::date_problem;
use super::edited::FilesNote;
use crate::OpenDay;
use crate::commands::content_run::ContentRun;
use crate::commands::reminders;

#[derive(Serialize)]
pub struct GroupPdfView {
    /// The label group's code: the Printed tick names it.
    group: String,
    name: String,
    file: String,
    orders: usize,
    /// Its pages: those of its orders' labels.
    pages: usize,
    contents: usize,
    /// Its order contents in printing order, each with its orders: the row's **▸**.
    runs: Vec<ContentRun>,
    /// When **Print** opened its preview, `hh:mm`; none once the mark is taken back.
    sent: Option<String>,
    printed: bool,
    problem: Option<FileProblem>,
    /// The reminders of its orders, in printing order.
    reminders: Vec<PdfReminder>,
}

/// A reminder whose order a group PDF holds, and the order's pages in it, counted from 1.
#[derive(Serialize)]
pub struct PdfReminder {
    order_id: String,
    first_page: u16,
    last_page: u16,
    notes: String,
}

/// The runs of order contents in printing order: an order of the same content as the one before it
/// joins its run.
fn content_runs(
    contents: &[OrderContent],
    orders: &[u16],
    separators: &NameSeparators,
) -> Vec<ContentRun> {
    let mut runs: Vec<(u16, usize)> = Vec::new();
    for &content in orders {
        match runs.last_mut() {
            Some((last, count)) if *last == content => *count += 1,
            _ => runs.push((content, 1)),
        }
    }
    let none = OrderContent { items: Vec::new() };
    runs.into_iter()
        .map(|(content, orders)| {
            let content = contents.get(usize::from(content)).unwrap_or(&none);
            ContentRun::new(content, orders, separators)
        })
        .collect()
}

/// An output PDF not in the folder, as the open-time checks found it.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FileProblem {
    /// Every input PDF its orders come from is there: its **Print** and **Open**, greyed, make it
    /// again.
    Gone,
    /// An input PDF its orders come from is gone too: it cannot be made; no button.
    Missing,
    /// The date holds no input PDF: its PDFs were deleted; no button.
    Deleted,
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

/// Pages of a batch's input that are in no copy: where they are, and why.
#[derive(Serialize)]
pub struct PagesLeftOutView {
    input: String,
    page_start: u16,
    page_end: u16,
    reason: PageReason,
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
    /// The whole time of it, which a **Revert** gives back.
    saved_at: String,
    sort_rule: String,
    files: usize,
    orders: usize,
    /// Its accounts, most orders first.
    accounts: Vec<AccountOrders>,
    left_out: Vec<LeftOutView>,
    left_out_pages: Vec<PagesLeftOutView>,
    pdfs: Vec<GroupPdfView>,
    /// The read's warnings, then the verifier's on a batch saved anyway.
    warnings: Vec<String>,
    /// The verifier's errors: only on a batch saved anyway.
    errors: Vec<String>,
    /// Its input PDFs missing from the date's input folder, which an amend cannot use, by file name.
    inputs_missing: Vec<String>,
    /// Its input PDFs changed since they were saved, used as they are, by file name.
    inputs_changed: Vec<String>,
    /// The date folder, for *Open* and *Open folder*.
    folder: String,
}

#[derive(Serialize)]
pub struct Totals {
    batches: usize,
    orders: usize,
}

#[derive(Serialize)]
pub struct DayOverview {
    day: String,
    /// Its PDFs were all deleted (archive.md): nothing that needs one is offered.
    archived: bool,
    batches: Vec<BatchView>,
    totals: Totals,
    /// A file of the date that cannot be read as written: the date is only viewed.
    damage: Option<String>,
    /// The date's files changed outside the program or missing.
    files: FilesNote,
    /// Data of older versions in the data folder, which is not read.
    older: Vec<OlderView>,
}

pub(super) fn overview(
    day: &OpenDay,
    older: Vec<OlderView>,
    files: FilesNote,
    workflows: &Workflows,
) -> DayOverview {
    let date = day.files.day();
    let kept = reminders::kept(day.folder.data_dir(), date.date);
    let reminded = match kept.is_empty() {
        true => Vec::new(),
        false => printed(date, |order| {
            kept.iter().any(|one| order.is_of(&one.order_id))
        }),
    };
    let batches: Vec<BatchView> = date
        .live
        .iter()
        .rev()
        .map(|(batch, live)| {
            let mut view = batch_view(day, *batch, live, workflows);
            for pdf in &mut view.pdfs {
                pdf.reminders = (reminded.iter())
                    .filter(|order| order.batch == *batch && order.order.group == pdf.group)
                    .flat_map(|order| reminders_of(order, &kept))
                    .collect();
            }
            view
        })
        .collect();
    DayOverview {
        day: date.date.to_string(),
        archived: day.archived,
        totals: Totals {
            batches: batches.len(),
            orders: batches.iter().map(|b| b.orders).sum(),
        },
        batches,
        damage: date_problem(day.files.damage()),
        files,
        older,
    }
}

/// The reminders of an order's label: one at most for each of its Order IDs.
fn reminders_of<'a>(
    order: &'a FoundOrder,
    kept: &'a [Reminder],
) -> impl Iterator<Item = PdfReminder> + 'a {
    (kept.iter())
        .filter(|one| order.order.is_of(&one.order_id))
        .map(|one| PdfReminder {
            order_id: one.order_id.to_string(),
            first_page: *order.file_pages.start(),
            last_page: *order.file_pages.end(),
            notes: one.notes.clone(),
        })
}

fn batch_view(day: &OpenDay, batch: BatchId, live: &LiveBatch, workflows: &Workflows) -> BatchView {
    let output = day.folder.dir();
    let saved = &live.saved;
    let problem = |file: &str, group: &str| {
        if day.archived {
            return (!output.join(file).is_file()).then_some(FileProblem::Deleted);
        }
        if !day
            .outputs
            .iter()
            .any(|missing| missing.batch == batch && missing.file == file)
        {
            return None;
        }
        let input_gone = day.inputs.iter().any(|input| {
            input.state == InputState::Missing
                && input.batch == batch
                && saved
                    .orders
                    .iter()
                    .any(|order| order.group == group && order.pdf == input.pdf)
        });
        Some(match input_gone {
            true => FileProblem::Missing,
            false => FileProblem::Gone,
        })
    };
    let pdfs = saved
        .outputs
        .iter()
        .filter_map(|file| {
            let group = file.group.as_ref()?;
            let of_group = saved.orders.iter().filter(|order| &order.group == group);
            let pages = of_group
                .clone()
                .map(|order| usize::from(order.page_end - order.page_start) + 1)
                .sum();
            let orders: Vec<u16> = of_group.map(|order| order.content).collect();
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
                pages,
                contents: contents.len(),
                runs: content_runs(&saved.contents, &orders, &workflows.item_name_separators),
                sent: live
                    .sent
                    .get(group)
                    .map(|time| time.zoned().strftime("%H:%M").to_string()),
                printed: live.printed.contains(group),
                problem: problem(&file.file, group),
                reminders: Vec::new(),
            })
        })
        .collect();
    BatchView {
        batch,
        time: live.modify_time.zoned().strftime("%H:%M").to_string(),
        saved_at: live.modify_time.to_string(),
        sort_rule: saved.sort_rule.name.clone(),
        files: saved.inputs.len(),
        orders: saved.orders.len(),
        accounts: account_counts([saved], &workflows.accounts)
            .into_iter()
            .map(|count| AccountOrders {
                account: count.account,
                orders: count.orders,
            })
            .collect(),
        left_out: left_out(saved),
        left_out_pages: left_out_pages(saved),
        pdfs,
        warnings: saved.warnings.iter().map(|f| f.text.clone()).collect(),
        errors: saved.errors.iter().map(|f| f.text.clone()).collect(),
        inputs_missing: inputs_in(day, batch, InputState::Missing),
        inputs_changed: inputs_in(day, batch, InputState::Changed),
        folder: output.display().to_string(),
    }
}

/// The file names of the batch's inputs found in the state at open.
fn inputs_in(day: &OpenDay, batch: BatchId, state: InputState) -> Vec<String> {
    (day.inputs.iter())
        .filter(|input| input.batch == batch && input.state == state)
        .map(|input| input.filename.clone())
        .collect()
}

/// The file name of a batch's input.
fn input_name(saved: &BatchSaved, pdf: &PdfId) -> String {
    saved
        .inputs
        .iter()
        .find(|input| &input.pdf == pdf)
        .map_or_else(String::new, |input| input.filename.clone())
}

fn left_out_pages(saved: &BatchSaved) -> Vec<PagesLeftOutView> {
    saved
        .left_out_pages
        .iter()
        .map(|pages| PagesLeftOutView {
            input: input_name(saved, &pages.pdf),
            page_start: pages.page_start,
            page_end: pages.page_end,
            reason: pages.reason,
        })
        .collect()
}

fn left_out(saved: &BatchSaved) -> Vec<LeftOutView> {
    let input = |pdf: &PdfId| input_name(saved, pdf);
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
    /// `v0.1` or `v0.4`.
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
