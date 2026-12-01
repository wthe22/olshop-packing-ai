//! The Archive page (ui/archive.md): every date with its orders, its size and what archiving it
//! would delete; a date's PDFs deleted and its data kept, for the ticked dates or the dates older
//! than `archive_after_days` (Automatic, and at start); what that would delete, asked first.

use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use packing_store::{
    ArchivePlan, DateFolder, NotArchivable, StoreError, archive, dates, folder_size, holds_pdf,
    plan_archive,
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
    /// The ticked dates.
    Dates { dates: Vec<String> },
    /// The dates more than `days` days before today.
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
            ArchiveScope::Dates { dates } => {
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
    /// The dates archived now.
    archived: Vec<String>,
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
        if !holds_pdf(folder.dir()).map_err(|error| error.to_string())? {
            continue;
        }
        match plan_archive(&folder, today) {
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
            archived: Vec::new(),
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
            if done.archived {
                outcome.archived.push(date.to_string());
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

/// One date of the Archive page.
#[derive(Debug, Serialize)]
pub struct ArchiveRow {
    date: String,
    today: bool,
    /// Its saved orders, from its summary; none while the summaries are being read.
    orders: Option<usize>,
    /// Every file of its folder together.
    size_bytes: u64,
    archived: bool,
    /// What archiving it would delete; none: it cannot be archived (today, nothing saved, damaged,
    /// archived, or an operation waiting in `.partial/`).
    archive: Option<PdfsView>,
}

#[derive(Debug, Serialize)]
pub struct ArchivePage {
    /// The dates' summaries are still being read: no orders yet.
    loading: bool,
    /// The data folder's size.
    total_bytes: u64,
    /// Newest first.
    dates: Vec<ArchiveRow>,
}

/// The page, reading each date's files; `read` is told after each date.
pub(crate) fn page(
    state: &AppState,
    mut read: impl FnMut(Progress),
) -> Result<ArchivePage, String> {
    let dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let counts = state.summaries().with(|summaries| summaries.counts())?;
    let today = today();
    let all = dates(&dir).map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    for (done, date) in all.iter().copied().rev().enumerate() {
        let folder = DateFolder::new(&dir, date);
        let (archived, archive) = match plan_archive(&folder, today) {
            Ok(plan) => (
                false,
                Some(PdfsView {
                    pdfs: plan.pdfs.len(),
                    bytes: plan.bytes(),
                }),
            ),
            Err(StoreError::NotArchivable(reason)) => (reason == NotArchivable::Archived, None),
            Err(error) => return Err(error.to_string()),
        };
        rows.push(ArchiveRow {
            date: date.to_string(),
            today: date == today,
            orders: counts
                .as_ref()
                .map(|counts| counts.get(&date).copied().unwrap_or(0)),
            size_bytes: folder_size(folder.dir()).map_err(|error| error.to_string())?,
            archived,
            archive,
        });
        read(Progress {
            done: done + 1,
            all: all.len(),
        });
    }
    Ok(ArchivePage {
        loading: counts.is_none(),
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

/// The Archive page's *Automatic*: its number of days; none: off.
#[tauri::command]
pub fn archive_after_days(state: State<'_, AppState>) -> Result<Option<u16>, String> {
    settings::archive_after_days(state.program())
}

#[tauri::command]
pub fn set_archive_after_days(state: State<'_, AppState>, days: Option<u16>) -> Result<(), String> {
    if days == Some(0) {
        return Err("Automatic archiving takes at least 1 day.".to_string());
    }
    settings::set_archive_after_days(state.program(), days)
}

#[cfg(test)]
mod tests;
