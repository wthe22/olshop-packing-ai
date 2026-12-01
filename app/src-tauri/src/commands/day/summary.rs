//! The Summary screen (ui/summary.md): a batch's or the date's summary as its parts, read from the
//! open date, and **Save to PDF**, which saves it where the owner chooses and never into the data
//! folder: like Search's export it writes only the file chosen, so it works in read-only mode, on a
//! date made read only and on an archived date.

use std::path::{Path, PathBuf};

use packing_batch::{SummaryOutcome, SummaryRequest, save_summary, summary_parts};
use packing_engine::ids::BatchId;
use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::summary_view::SummaryView;
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use super::date_of;
use crate::{APP_VERSION, AppState, settings};

/// The summary of `batch`, or of the date when none, of all accounts or of `account`, its picks and
/// order contents in `order`.
pub(crate) fn summary_of(
    state: &AppState,
    day: &str,
    (batch, account): (Option<BatchId>, Option<&str>),
    order: SummaryOrder,
) -> Result<SummaryView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_data(|data| {
        let day = data.open_day(date)?.files.day();
        summary_parts(&SummaryRequest {
            day,
            batch,
            account,
            couriers: &workflows.couriers,
            accounts: &workflows.accounts,
            app: APP_VERSION,
            order,
        })
        .map_err(|error| error.to_string())
    })
}

/// Save that summary as a PDF at `target`; the verifier's findings on a batch's summary come back
/// (none: saved).
pub(crate) fn save_pdf(
    state: &AppState,
    day: &str,
    (batch, account): (Option<BatchId>, Option<&str>),
    order: SummaryOrder,
    target: &Path,
) -> Result<Vec<String>, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_data(|data| {
        let open = data.open_day(date)?;
        let request = SummaryRequest {
            day: open.files.day(),
            batch,
            account,
            couriers: &workflows.couriers,
            accounts: &workflows.accounts,
            app: APP_VERSION,
            order,
        };
        let outcome = state
            .with_worker(|worker| save_summary(worker, open.folder.dir(), &request, target))?
            .map_err(|error| error.to_string())?;
        Ok(match outcome {
            SummaryOutcome::Written => Vec::new(),
            SummaryOutcome::Findings(findings) => findings
                .errors
                .into_iter()
                .chain(findings.warnings)
                .collect(),
        })
    })
}

/// The summary the screen shows: of `batch` (none: the date), of `account` (none: every account),
/// in `order`.
#[derive(Debug, Deserialize)]
pub struct SummaryChoice {
    batch: Option<BatchId>,
    account: Option<String>,
    order: SummaryOrder,
}

/// **Summary** and **Day summary**: the summary to show, read on its own thread.
#[tauri::command]
pub async fn summary_view(
    app: AppHandle,
    day: String,
    summary: SummaryChoice,
) -> Result<SummaryView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let SummaryChoice {
            batch,
            account,
            order,
        } = summary;
        summary_of(&state, &day, (batch, account.as_deref()), order)
    })
    .await
    .map_err(|error| format!("the summary task stopped: {error}"))?
}

/// **Save to PDF**: the summary saved at the path the owner chose, written and checked on its own
/// thread; the verifier's findings come back when it kept nothing.
#[tauri::command]
pub async fn save_summary_pdf(
    app: AppHandle,
    day: String,
    summary: SummaryChoice,
    path: PathBuf,
) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let SummaryChoice {
            batch,
            account,
            order,
        } = summary;
        save_pdf(&state, &day, (batch, account.as_deref()), order, &path)
    })
    .await
    .map_err(|error| format!("the summary task stopped: {error}"))?
}
