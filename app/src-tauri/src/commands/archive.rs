//! The Cleanup page (ui/archive.md): every date with its orders, its size by part and what each
//! cleanup would delete; a date's known PDFs deleted and its data kept, for the ticked dates (all
//! its PDFs or its output PDFs) or the output PDFs of the dates older than
//! `delete_output_pdfs_after_days` of `app.toml` (Settings, and at start); what that would
//! delete, asked first.

use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use packing_store::{
    ArchivePlan, ArchiveWhat, DateFolder, NotArchivable, StoreError, archive, change_app_toml,
    dates, folder_size, holds_pdf, look_at_date, plan_archive, read_app_toml,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::day::date_of;
use crate::summaries::Progress;
use crate::{AppState, settings, today};

/// The event that tells how many dates the Archive page has read.
const PAGE_PROGRESS: &str = "archive-page-progress";

/// The dates an archive is asked for.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ArchiveScope {
    /// The ticked dates: every PDF, or the output PDFs only.
    Dates {
        dates: Vec<String>,
        #[serde(default)]
        what: ArchiveWhat,
    },
    /// The dates more than `days` days before today: their output PDFs.
    OlderThan { days: u16 },
}

/// The dates more than `days` days before `today`.
pub(crate) fn older_than(dates: &[Date], today: Date, days: u16) -> Vec<Date> {
    let limit = today.saturating_sub(i64::from(days).days());
    dates.iter().copied().filter(|date| *date < limit).collect()
}

impl ArchiveScope {
    /// The dates of `all` (oldest first) it covers.
    fn dates(&self, all: &[Date], today: Date) -> Result<Vec<Date>, String> {
        Ok(match self {
            ArchiveScope::Dates { dates, .. } => {
                let asked = dates
                    .iter()
                    .map(|date| date_of(date))
                    .collect::<Result<Vec<Date>, String>>()?;
                all.iter()
                    .copied()
                    .filter(|date| asked.contains(date))
                    .collect()
            }
            ArchiveScope::OlderThan { days } => older_than(all, today, *days),
        })
    }

    /// What it deletes: Settings' number, the output PDFs only.
    fn what(&self) -> ArchiveWhat {
        match self {
            ArchiveScope::Dates { what, .. } => *what,
            ArchiveScope::OlderThan { .. } => ArchiveWhat::Outputs,
        }
    }
}

/// What archiving the asked dates would delete.
#[derive(Debug, Serialize)]
pub struct ArchivePreview {
    /// The dates that would be archived, oldest first; today, a date with no batch and an archived
    /// date are passed over.
    dates: Vec<String>,
    pdfs: usize,
    bytes: u64,
}

/// The date being archived, as *Archiving: 2026-10-07, 3 of 18* names it.
#[derive(Clone, Debug, Serialize)]
pub struct ArchiveStep {
    date: String,
    number: usize,
    of: usize,
}

/// A PDF Windows refused to delete: it stays, and its date is not archived when it is an input.
#[derive(Debug, Serialize)]
pub struct LeftPdf {
    date: String,
    file: String,
}

#[derive(Debug, Serialize)]
pub struct ArchiveOutcome {
    /// The dates any PDF was deleted of now: the screens that show them are read again.
    cleaned: Vec<String>,
    left: Vec<LeftPdf>,
}

/// The plans of the dates of data folder `dir` that `scope` covers and can be archived, oldest
/// first.
fn plans(dir: &Path, scope: &ArchiveScope) -> Result<Vec<ArchivePlan>, String> {
    let today = today();
    let all = dates(dir).map_err(|error| error.to_string())?;
    let mut plans = Vec::new();
    for date in scope.dates(&all, today)? {
        let folder = DateFolder::new(dir, date);
        if !holds_pdf(folder.dir(), scope.what()).map_err(|error| error.to_string())? {
            continue;
        }
        match plan_archive(&folder, today, scope.what()) {
            Ok(plan) => plans.push(plan),
            Err(StoreError::NotArchivable(_)) => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    Ok(plans)
}

pub(crate) fn preview(state: &AppState, scope: &ArchiveScope) -> Result<ArchivePreview, String> {
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let plans = plans(&dir, scope)?;
    Ok(ArchivePreview {
        dates: plans
            .iter()
            .map(|plan| plan.folder.date().to_string())
            .collect(),
        pdfs: plans.iter().map(|plan| plan.pdfs.len()).sum(),
        bytes: plans.iter().map(ArchivePlan::bytes).sum(),
    })
}

/// Archive the dates `scope` covers, oldest first, under the data folder's lock; each date is
/// sent to `step` as it starts. Read-only, nothing is archived.
pub(crate) fn archive_dates(
    state: &AppState,
    scope: &ArchiveScope,
    step: &dyn Fn(ArchiveStep),
) -> Result<ArchiveOutcome, String> {
    state.write_data(|data, _lock| {
        let plans = plans(&data.dir, scope)?;
        let of = plans.len();
        let mut outcome = ArchiveOutcome {
            cleaned: Vec::new(),
            left: Vec::new(),
        };
        for (at, plan) in plans.into_iter().enumerate() {
            let date = plan.folder.date();
            step(ArchiveStep {
                date: date.to_string(),
                number: at + 1,
                of,
            });
            let done = archive(plan);
            if data
                .day
                .as_ref()
                .is_some_and(|day| day.folder.date() == date)
            {
                data.day = None;
            }
            if !done.deleted.is_empty() {
                outcome.cleaned.push(date.to_string());
            }
            outcome
                .left
                .extend(done.left.into_iter().map(|file| LeftPdf {
                    date: date.to_string(),
                    file,
                }));
        }
        Ok(outcome)
    })
}

/// What archiving a date would delete.
#[derive(Debug, Serialize)]
pub struct PdfsView {
    pdfs: usize,
    bytes: u64,
}

/// One date of the Cleanup page.
#[derive(Debug, Serialize)]
pub struct ArchiveRow {
    date: String,
    today: bool,
    /// Its saved orders, from its summary.
    orders: usize,
    /// Every file of its folder together.
    size_bytes: u64,
    /// Its PDFs were all deleted.
    archived: bool,
    /// Its output PDFs were deleted, its input PDFs kept.
    outputs_removed: bool,
    /// The known input PDFs and output PDFs in its folder, and their sizes; the size of its data
    /// files and of every other file, `size_bytes` the whole folder's.
    input_pdfs: usize,
    output_pdfs: usize,
    input_bytes: u64,
    output_bytes: u64,
    data_bytes: u64,
    other_bytes: u64,
    /// What *Delete All PDFs* would delete; none: it cannot (today, nothing saved, damaged, its
    /// PDFs deleted already, or a change of it that did not finish).
    archive: Option<PdfsView>,
    /// What *Delete Output PDFs* would delete; none: it cannot, or it holds no known output PDF.
    outputs: Option<PdfsView>,
}

#[derive(Debug, Serialize)]
pub struct ArchivePage {
    /// The data folder's size.
    total_bytes: u64,
    /// Newest first.
    dates: Vec<ArchiveRow>,
}

/// The page, reading each date's files and its summary, which is kept; `read` is told after each date.
pub(crate) fn page(
    state: &AppState,
    mut read: impl FnMut(Progress),
) -> Result<ArchivePage, String> {
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let today = today();
    let all = dates(&dir).map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    for (done, date) in all.iter().copied().rev().enumerate() {
        let folder = DateFolder::new(&dir, date);
        state
            .summaries()
            .read(&[date])
            .map_err(|error| error.to_string())?;
        let look = look_at_date(&folder, today).map_err(|error| error.to_string())?;
        let view = |plan: &Result<ArchivePlan, NotArchivable>| {
            plan.as_ref().ok().map(|plan| PdfsView {
                pdfs: plan.pdfs.len(),
                bytes: plan.bytes(),
            })
        };
        let (archive, outputs) = (view(&look.all), view(&look.outputs));
        let archived = matches!(look.all, Err(NotArchivable::Archived));
        // Its PDFs not all deleted, and no known output PDF left: they were deleted.
        let removed = archive.is_some() && outputs.is_none();
        let counts = look.sizes;
        let size_bytes = folder_size(folder.dir()).map_err(|error| error.to_string())?;
        let other_bytes =
            size_bytes.saturating_sub(counts.input_bytes + counts.output_bytes + counts.data_bytes);
        rows.push(ArchiveRow {
            date: date.to_string(),
            today: date == today,
            orders: state
                .summaries()
                .with(|summaries| summaries.orders(date))
                .unwrap_or(0),
            size_bytes,
            archived,
            outputs_removed: removed,
            input_pdfs: counts.inputs,
            output_pdfs: counts.outputs,
            input_bytes: counts.input_bytes,
            output_bytes: counts.output_bytes,
            data_bytes: counts.data_bytes,
            other_bytes,
            archive,
            outputs,
        });
        read(Progress {
            done: done + 1,
            all: all.len(),
        });
    }
    Ok(ArchivePage {
        total_bytes: folder_size(&dir).map_err(|error| error.to_string())?,
        dates: rows,
    })
}

/// What archiving `scope` would delete, on its own thread: it reads each date's files.
#[tauri::command]
pub async fn archive_preview(
    app: AppHandle,
    scope: ArchiveScope,
) -> Result<ArchivePreview, String> {
    tauri::async_runtime::spawn_blocking(move || preview(&app.state::<AppState>(), &scope))
        .await
        .map_err(|error| format!("the archive preview stopped: {error}"))?
}

/// **Archive**, on its own thread; each date is sent as an `archive-step` event as it starts.
#[tauri::command]
pub async fn archive_scope(app: AppHandle, scope: ArchiveScope) -> Result<ArchiveOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app.clone();
        let step = move |step: ArchiveStep| {
            let _ = window.emit("archive-step", step);
        };
        archive_dates(&app.state::<AppState>(), &scope, &step)
    })
    .await
    .map_err(|error| format!("the archive task stopped: {error}"))?
}

/// The Archive page, on its own thread; each date read is told as an `archive-page-progress` event.
#[tauri::command]
pub async fn archive_page(app: AppHandle) -> Result<ArchivePage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        page(&app.state::<AppState>(), |progress| {
            let _ = app.emit(PAGE_PROGRESS, progress);
        })
    })
    .await
    .map_err(|error| format!("the Archive page stopped: {error}"))?
}

/// Write Settings' number into the data folder's `app.toml`, or remove it with `None`. Read-only,
/// nothing.
pub(crate) fn set_days(state: &AppState, days: Option<u16>) -> Result<(), String> {
    state.write_data(|data, _| {
        change_app_toml(&data.dir, |app| app.delete_output_pdfs_after_days = days)
            .map_err(|error| error.to_string())
    })
}

/// Settings' number: `app.toml`'s, or the one a `config.toml` of format 1.x, opened read-only,
/// still holds.
pub(crate) fn days(state: &AppState) -> Result<Option<u16>, String> {
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let app = read_app_toml(&dir).map_err(|error| error.to_string())?;
    match app.delete_output_pdfs_after_days {
        None => settings::older_delete_days(state.program()),
        days => Ok(days),
    }
}

/// Settings' *Delete output PDFs of dates older than*: its number of days; none: off.
#[tauri::command(async)]
pub fn delete_output_pdfs_after_days(state: State<'_, AppState>) -> Result<Option<u16>, String> {
    days(&state)
}

#[tauri::command(async)]
pub fn set_delete_output_pdfs_after_days(
    state: State<'_, AppState>,
    days: Option<u16>,
) -> Result<(), String> {
    set_days(&state, days)
}

#[cfg(test)]
mod tests;
