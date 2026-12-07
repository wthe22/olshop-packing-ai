//! The Summary page (range-summary.md): the summary of several dates, their files read date by
//! date on a thread of its own with its progress and **Cancel**, and **Save to PDF**, which saves it
//! where the owner chooses and never into the data folder. The summary last read is kept while the
//! page is open, so a sort or a save reads no date again; closing the page drops it.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use packing_batch::{BatchError, RangeRequest, RangeSummary, range_summary, save_range_summary};
use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::summary_view::SummaryView;
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

use crate::commands::search::DateRange;
use crate::summaries::Progress;
use crate::{AppState, settings};

/// What the page asks for: the dates (every date when none), of every account or of `account`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RangeChoice {
    pub(crate) range: Option<DateRange>,
    pub(crate) account: Option<String>,
}

/// The summary the page shows, of the data folder it was read from.
pub(crate) struct ShownRange {
    data_dir: PathBuf,
    choice: RangeChoice,
    summary: RangeSummary,
}

/// The summary as the page shows it: its parts, the first and the last date it covers
/// (`2026-10-07`), and the accounts its account list offers.
#[derive(Debug, Serialize)]
pub struct RangeView {
    pub(crate) view: SummaryView,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) accounts: Vec<String>,
}

/// The summary of `choice`: the one kept when it is the same, else its dates read and it kept;
/// `None` once `stop` is set.
pub(crate) fn summary_of(
    state: &AppState,
    choice: &RangeChoice,
    stop: &AtomicBool,
    read: impl FnMut(usize, usize),
) -> Result<Option<RangeSummary>, String> {
    let data_dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let kept = state.range().lock().unwrap().as_ref().and_then(|shown| {
        (shown.data_dir == data_dir && shown.choice == *choice).then(|| shown.summary.clone())
    });
    if kept.is_some() {
        return Ok(kept);
    }
    let (_, workflows) = settings::workflows(state.program())?;
    let request = RangeRequest {
        data_dir: &data_dir,
        dates: choice.range.as_ref().map(DateRange::dates).transpose()?,
        account: choice.account.as_deref(),
        couriers: &workflows.couriers,
        accounts: &workflows.accounts,
    };
    let summary = range_summary(&request, stop, read).map_err(text)?;
    if let Some(summary) = &summary {
        *state.range().lock().unwrap() = Some(ShownRange {
            data_dir,
            choice: choice.clone(),
            summary: summary.clone(),
        });
    }
    Ok(summary)
}

pub(crate) fn view_of(summary: RangeSummary, order: SummaryOrder) -> RangeView {
    RangeView {
        view: summary.view.sorted(order),
        from: summary.from.to_string(),
        to: summary.to.to_string(),
        accounts: summary.accounts,
    }
}

/// Save the summary of `choice` in `order` as a PDF at `target`.
pub(crate) fn save_pdf(
    state: &AppState,
    choice: &RangeChoice,
    order: SummaryOrder,
    target: &std::path::Path,
) -> Result<(), String> {
    let summary = summary_of(state, choice, &AtomicBool::new(false), |_, _| {})?
        .ok_or("The summary was stopped.")?;
    let view = summary.view.sorted(order);
    state
        .with_worker(|worker| save_range_summary(worker, &view, target))?
        .map_err(text)
}

fn text(error: BatchError) -> String {
    error.to_string()
}

/// The summary to show, its dates' progress told to `told`: a new reading stops the one before.
/// `None` when **Cancel**, or a newer reading, stopped it.
pub(crate) fn read_view(
    state: &AppState,
    choice: &RangeChoice,
    order: SummaryOrder,
    mut told: impl FnMut(Progress),
) -> Result<Option<RangeView>, String> {
    let stop = state.range_stop().start();
    let summary = summary_of(state, choice, &stop, |done, all| {
        told(Progress { done, all })
    })?;
    Ok(summary.map(|summary| view_of(summary, order)))
}

/// **Cancel**: the reading under way stops.
pub(crate) fn cancel(state: &AppState) {
    state.range_stop().stop();
}

/// The page closed: a reading under way stops and the summary kept is dropped.
pub(crate) fn close(state: &AppState) {
    cancel(state);
    *state.range().lock().unwrap() = None;
}

/// The thread of a summary's work ended without an answer.
pub(crate) fn stopped(error: impl std::fmt::Display) -> String {
    format!("the summary task stopped: {error}")
}

#[tauri::command]
pub async fn range_summary_view(
    app: AppHandle,
    choice: RangeChoice,
    order: SummaryOrder,
    progress: Channel<Progress>,
) -> Result<Option<RangeView>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        read_view(&app.state::<AppState>(), &choice, order, |told| {
            let _ = progress.send(told);
        })
    })
    .await
    .map_err(stopped)?
}

#[tauri::command]
pub fn range_summary_cancel(state: State<'_, AppState>) {
    cancel(&state);
}

#[tauri::command]
pub fn range_summary_close(state: State<'_, AppState>) {
    close(&state);
}

/// **Save to PDF**: the summary shown saved at the path the owner chose, on a thread of its own as
/// the reading is, so the window never waits on it.
#[tauri::command]
pub async fn save_range_summary_pdf(
    app: AppHandle,
    choice: RangeChoice,
    order: SummaryOrder,
    path: PathBuf,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        save_pdf(&app.state::<AppState>(), &choice, order, &path)
    })
    .await
    .map_err(stopped)?
}
