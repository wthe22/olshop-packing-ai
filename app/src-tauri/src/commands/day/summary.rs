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
use tauri::AppHandle;

use super::date_of;
use crate::commands::in_background;
use crate::{APP_VERSION, AppState, settings};

/// The summary chosen, as the screen shows it.
pub(crate) fn summary_of(
    state: &AppState,
    day: &str,
    summary: &SummaryChoice,
) -> Result<SummaryView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_data(|data| {
        let day = data.open_day(date)?.files.day();
        summary_parts(&SummaryRequest {
            day,
            batch: summary.batch,
            account: summary.account.as_deref(),
            names: workflows.names(),
            accounts: &workflows.accounts,
            app: APP_VERSION,
            order: summary.order,
        })
        .map_err(|error| error.to_string())
    })
}

/// Save that summary as a PDF at `target`; the verifier's findings on a batch's summary come back
/// (none: saved).
pub(crate) fn save_pdf(
    state: &AppState,
    day: &str,
    summary: &SummaryChoice,
    target: &Path,
) -> Result<Vec<String>, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_data(|data| {
        let open = data.open_day(date)?;
        let request = SummaryRequest {
            day: open.files.day(),
            batch: summary.batch,
            account: summary.account.as_deref(),
            names: workflows.names(),
            accounts: &workflows.accounts,
            app: APP_VERSION,
            order: summary.order,
        };
        let outcome = state
            .with_worker(|worker| save_summary(worker, open.folder.dir(), &request, target))?
            .map_err(|error| error.to_string())?;
        Ok(match outcome {
            SummaryOutcome::Written => Vec::new(),
            SummaryOutcome::Findings(findings) => {
                [findings.error_texts(), findings.warning_texts()].concat()
            }
        })
    })
}

/// The summary the screen shows: of `batch` (none: the date), of `account` (none: every account),
/// in `order`.
#[derive(Debug, Deserialize)]
pub struct SummaryChoice {
    pub(crate) batch: Option<BatchId>,
    pub(crate) account: Option<String>,
    pub(crate) order: SummaryOrder,
}

/// **Summary** and **Day summary**: the summary to show, read on its own thread.
#[tauri::command]
pub async fn summary_view(
    app: AppHandle,
    day: String,
    summary: SummaryChoice,
) -> Result<SummaryView, String> {
    in_background(app, "the summary task", move |_, state| {
        summary_of(state, &day, &summary)
    })
    .await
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
    in_background(app, "the summary task", move |_, state| {
        save_pdf(state, &day, &summary, &path)
    })
    .await
}
