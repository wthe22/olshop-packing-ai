//! **Check data** and **Read labels again** on the Day screen: the
//! empty cells the date's labels would fill, and the date's files written again from its stored
//! label PDFs, with its progress.

use std::sync::mpsc::{self, Sender};
use std::thread;

use packing_batch::{
    Column, EmptyCell, ReadAgainOutcome, ReadAgainRequest, ReadAgainStep, commit_read_again,
    empty_cells, read_labels_again,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use super::date_of;
use crate::{AppState, settings};

/// What **Check data** found: the cells reading the labels again fills, or, when the date's label
/// PDFs are not all there, the empty cells, which cannot be filled.
#[derive(Debug, Serialize)]
pub struct CheckDataView {
    recoverable: bool,
    cells: Vec<CellView>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CellView {
    batch: u8,
    order_id: String,
    column: &'static str,
}

impl From<EmptyCell> for CellView {
    fn from(cell: EmptyCell) -> Self {
        CellView {
            batch: cell.batch.get(),
            order_id: cell.order_id.to_string(),
            column: match cell.column {
                Column::Shop => "shop",
                Column::Area => "area",
                Column::Weight => "weight",
            },
        }
    }
}

/// How far a read is, as the `read-again-step` event sends it.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepEvent {
    Batch { batch: u8, number: usize, of: usize },
    Page { page: usize, pages: usize },
}

impl From<ReadAgainStep> for StepEvent {
    fn from(step: ReadAgainStep) -> Self {
        match step {
            ReadAgainStep::Batch { batch, number, of } => StepEvent::Batch {
                batch: batch.get(),
                number,
                of,
            },
            ReadAgainStep::Page(page) => StepEvent::Page {
                page: page.page,
                pages: page.pages,
            },
        }
    }
}

pub(crate) fn check_data(
    state: &AppState,
    day: &str,
    steps: Sender<ReadAgainStep>,
) -> Result<CheckDataView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let accounts = settings::accounts(state.program())?;
    state.with_data(|data| {
        let open = data.open_day(date)?;
        if open.archived || !open.inputs.is_empty() {
            let cells = empty_cells(open.files.day());
            return Ok(CheckDataView {
                recoverable: false,
                cells: cells.into_iter().map(CellView::from).collect(),
            });
        }
        let read = state.with_worker(|worker| {
            let request = ReadAgainRequest {
                worker,
                workflows: &workflows,
                accounts: &accounts,
                progress: steps,
            };
            read_labels_again(&request, &open.files)
        })?;
        let read = read.map_err(|error| error.to_string())?;
        Ok(CheckDataView {
            recoverable: true,
            cells: read.filled.into_iter().map(CellView::from).collect(),
        })
    })
}

/// What **Read labels again** did: the files written, or the verifier's findings (nothing kept).
#[derive(Debug, Serialize)]
pub struct ReadAgainView {
    written: bool,
    errors: Vec<String>,
}

pub(crate) fn read_again(
    state: &AppState,
    day: &str,
    steps: Sender<ReadAgainStep>,
) -> Result<ReadAgainView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let accounts = settings::accounts(state.program())?;
    state.write_data(|data, lock| {
        let open = data.day_to_write(date, lock)?;
        open.not_archived()?;
        let read = state.with_worker(|worker| {
            let request = ReadAgainRequest {
                worker,
                workflows: &workflows,
                accounts: &accounts,
                progress: steps,
            };
            read_labels_again(&request, &open.files)
        })?;
        let read = read.map_err(|error| error.to_string())?;
        let outcome =
            commit_read_again(&mut open.files, read.next).map_err(|error| error.to_string())?;
        let view = match outcome {
            ReadAgainOutcome::Committed { .. } => ReadAgainView {
                written: true,
                errors: Vec::new(),
            },
            ReadAgainOutcome::Findings(findings) => ReadAgainView {
                written: false,
                errors: findings
                    .errors
                    .into_iter()
                    .chain(findings.warnings)
                    .collect(),
            },
        };
        if view.written {
            state.summaries().refresh(open.files.day());
            data.file_choices.remove(&date);
        }
        Ok(view)
    })
}

/// Run `work` on its own thread, each step it sends emitted as `read-again-step`.
async fn with_steps<R: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppState, Sender<ReadAgainStep>) -> Result<R, String> + Send + 'static,
) -> Result<R, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (steps, sent) = mpsc::channel::<ReadAgainStep>();
        let window = app.clone();
        let forwarder = thread::spawn(move || {
            for step in sent {
                let _ = window.emit("read-again-step", StepEvent::from(step));
            }
        });
        let done = work(&app.state::<AppState>(), steps);
        let _ = forwarder.join();
        done
    })
    .await
    .map_err(|error| format!("the read stopped: {error}"))?
}

#[tauri::command]
pub async fn check_date_data(app: AppHandle, day: String) -> Result<CheckDataView, String> {
    with_steps(app, move |state, steps| check_data(state, &day, steps)).await
}

#[tauri::command]
pub async fn read_labels_again_of(app: AppHandle, day: String) -> Result<ReadAgainView, String> {
    with_steps(app, move |state, steps| read_again(state, &day, steps)).await
}
