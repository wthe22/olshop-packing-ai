//! The Day screen (05-after-save.md): the open date from its files, and what changes it — the Sent
//! mark, the Printed tick, revert and restore — each one commit through `packing-batch`; the
//! summaries, read and saved where the owner chooses; and *Open* on an output, which writes a
//! missing one again.

pub mod check;
mod damage;
pub mod edited;
pub mod reprint;
pub mod summary;
mod view;

use std::path::PathBuf;

use jiff::civil::Date;
use packing_batch::{RestoreOutcome, RestoreRequest, RevertedPdfs, restore};
use packing_engine::ids::BatchId;
use packing_engine::text::windows_sentence;
use packing_store::{DateFolder, Day, StoreError, older_data};
use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, State};

use crate::commands::in_background;
use crate::commands::start::open_with_explorer;
use crate::{AppState, settings};

pub use self::edited::FilesNote;
pub use self::view::{BatchView, DayOverview, GroupPdfView, Totals};

pub(crate) fn date_of(day: &str) -> Result<Date, String> {
    day.parse()
        .map_err(|_| format!("{day} is not a date (YYYY-MM-DD)."))
}

/// Open `day` (read and checked unless it is open) and describe it.
pub(crate) fn overview(state: &AppState, day: &str) -> Result<DayOverview, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_data(|data| {
        let older = older_data(&data.dir).map_err(|error| error.to_string())?;
        let older = view::older_views(&data.dir, &older);
        data.open_day(date)?;
        let read_only = data.is_read_only(date);
        let open = data.open_day(date)?;
        let files = edited::note(open, read_only);
        Ok(view::overview(open, older, files, &workflows))
    })
}

/// `batch` must still be the date's newest: another copy of the app may have saved one since the
/// Day screen showed it.
pub(crate) fn check_newest(day: &Day, batch: BatchId) -> Result<(), String> {
    if day.newest_live() == Some(batch) {
        return Ok(());
    }
    Err(format!(
        "Another copy of the app changed this date: batch {batch} is no longer the newest."
    ))
}

/// A group PDF's mark: the **Printed** tick or the *Sent* mark, each a note only.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Mark {
    Printed,
    Sent,
}

/// One mark of one group PDF.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GroupMark<'a> {
    pub(crate) batch: BatchId,
    pub(crate) group: &'a str,
    pub(crate) mark: Mark,
}

pub(crate) fn mark(
    state: &AppState,
    day: &str,
    of: GroupMark<'_>,
    on: bool,
) -> Result<Vec<String>, String> {
    let date = date_of(day)?;
    state.write_day(date, |open| {
        match of.mark {
            Mark::Printed => packing_batch::set_printed(&mut open.files, of.batch, of.group, on),
            Mark::Sent => packing_batch::set_sent(&mut open.files, of.batch, of.group, on),
        }
        .map(|after| after_save(&after))
        .map_err(|error| error.to_string())
    })
}

/// What failed after a change was saved, in the window's words.
pub(crate) fn after_save(after_commit: &[StoreError]) -> Vec<String> {
    let told = |error: &StoreError| match error {
        StoreError::FileInUse { path } => format!(
            "Saved, but {} is open in another program. Close it, then complete the operation.",
            path.display()
        ),
        error => error.to_string(),
    };
    after_commit.iter().map(told).collect()
}

/// A batch reverted.
#[derive(Debug, Serialize)]
pub struct RevertView {
    /// The new folder its PDFs were copied into, when the owner picked one.
    pub(crate) folder: Option<String>,
    after_save: Vec<String>,
}

/// The batch a **Revert** was pressed on, as the Day screen showed it.
#[derive(Clone, Debug, Deserialize)]
pub struct ShownBatch {
    pub(crate) batch: BatchId,
    /// When it was saved: another copy of the app may have amended it since.
    pub(crate) saved_at: String,
}

/// Revert the batch `shown`, its PDFs first copied into a new folder of `save_to` when the owner picked
/// one.
pub(crate) fn revert(
    state: &AppState,
    day: &str,
    shown: &ShownBatch,
    save_to: Option<PathBuf>,
) -> Result<RevertView, String> {
    let batch = shown.batch;
    let date = date_of(day)?;
    let pdfs = save_to.map_or(RevertedPdfs::Discard, RevertedPdfs::Save);
    state.write_day(date, |open| {
        open.not_archived()?;
        check_newest(open.files.day(), batch)?;
        if open.files.day().live[&batch].modify_time.to_string() != shown.saved_at {
            return Err(format!(
                "Batch {batch} was not reverted: another copy of the app changed it. Check the \
                 batch, then try again."
            ));
        }
        let reverted =
            packing_batch::revert(&mut open.files, pdfs).map_err(|error| error.to_string())?;
        open.outputs.retain(|missing| missing.batch != batch);
        state.summaries().refresh(open.files.day());
        Ok(RevertView {
            folder: (reverted.saved_to).map(|folder| folder.display().to_string()),
            after_save: after_save(&reverted.after_commit),
        })
    })
}

/// Whether a restore wrote the file again; the verifier's findings when not, else what failed after.
#[derive(Serialize)]
pub struct RestoreView {
    restored: bool,
    errors: Vec<String>,
}

pub(crate) fn restore_file(state: &AppState, day: &str, file: &str) -> Result<RestoreView, String> {
    let date = date_of(day)?;
    state.write_day(date, |open| {
        open.not_archived()?;
        let outcome = state
            .with_worker(|worker| restore(&RestoreRequest { worker, file }, &mut open.files))?
            .map_err(|error| error.to_string())?;
        Ok(match outcome {
            RestoreOutcome::Restored(after) => {
                open.outputs.retain(|missing| missing.file != file);
                RestoreView {
                    restored: true,
                    errors: after_save(&after),
                }
            }
            RestoreOutcome::Findings(findings) => RestoreView {
                restored: false,
                errors: [findings.error_texts(), findings.warning_texts()].concat(),
            },
        })
    })
}

/// What *Open* on a group PDF or summary PDF did.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OpenView {
    Opened,
    /// It was not there: written again first, then opened.
    WrittenAgain {
        after_save: Vec<String>,
    },
    /// It was not there, and the file written again did not pass the check: nothing was kept.
    NotKept {
        errors: Vec<String>,
    },
}

/// Where output `file` of `day` is; `file` must be a name only.
fn output_path(state: &AppState, day: &str, file: &str) -> Result<PathBuf, String> {
    if file.contains(['/', '\\']) {
        return Err(format!("{file} is not a file name."));
    }
    let date = date_of(day)?;
    state.with_data(|data| Ok(DateFolder::new(&data.dir, date).dir().join(file)))
}

pub(crate) fn output_bytes(state: &AppState, day: &str, file: &str) -> Result<Vec<u8>, String> {
    let path = output_path(state, day, file)?;
    std::fs::read(&path).map_err(|error| {
        format!(
            "Cannot open {}: {}.",
            path.display(),
            windows_sentence(&error)
        )
    })
}

/// A group PDF or summary PDF of `day` made ready to open, and its path: one that is not there
/// any more is written again and checked, as **Restore** does, so an old batch's summary PDF comes
/// back in today's layout.
pub(crate) fn ready_to_open(
    state: &AppState,
    day: &str,
    file: &str,
) -> Result<(PathBuf, OpenView), String> {
    let path = output_path(state, day, file)?;
    if path.is_file() {
        return Ok((path, OpenView::Opened));
    }
    let restored = restore_file(state, day, file).map_err(|reason| {
        format!("{file} is not in the data folder and could not be created again. {reason}")
    })?;
    let view = if restored.restored {
        OpenView::WrittenAgain {
            after_save: restored.errors,
        }
    } else {
        OpenView::NotKept {
            errors: restored.errors,
        }
    };
    Ok((path, view))
}

#[tauri::command(async)]
pub fn day_overview(state: State<'_, AppState>, day: String) -> Result<DayOverview, String> {
    overview(&state, &day)
}

/// The **Printed** tick of a group PDF: a note only. On its own thread, as each write: it may wait
/// for another copy of the app to finish writing.
#[tauri::command]
pub async fn set_printed(
    app: AppHandle,
    day: String,
    batch: BatchId,
    group: String,
    printed: bool,
) -> Result<Vec<String>, String> {
    in_background(app, "the Printed task", move |_, state| {
        let of = GroupMark {
            batch,
            group: &group,
            mark: Mark::Printed,
        };
        mark(state, &day, of, printed)
    })
    .await
}

/// *Revert* the batch `shown`, which must still be the newest and as it was shown, its PDFs saved into a folder the owner picked or
/// discarded. A file open in a PDF viewer stops it with the file named, and the date is as before.
#[tauri::command]
pub async fn revert_last(
    app: AppHandle,
    day: String,
    shown: ShownBatch,
    save_to: Option<PathBuf>,
) -> Result<RevertView, String> {
    in_background(app, "the revert task", move |_, state| {
        revert(state, &day, &shown, save_to)
    })
    .await
}

/// *Open* a group PDF or summary PDF in the PC's default PDF viewer, on its own thread: one that is
/// not there any more is written again first.
#[tauri::command]
pub async fn open_output(app: AppHandle, day: String, file: String) -> Result<OpenView, String> {
    in_background(app, "the open task", move |_, state| {
        let (path, view) = ready_to_open(state, &day, &file)?;
        if !matches!(view, OpenView::NotKept { .. }) {
            open_with_explorer(&path.display().to_string())?;
        }
        Ok(view)
    })
    .await
}

/// **Print** a group PDF or summary PDF, on its own thread: one that is not there any more
/// is written again first. The print preview is the front end's, over its PDF bytes.
#[tauri::command]
pub async fn print_output(app: AppHandle, day: String, file: String) -> Result<OpenView, String> {
    in_background(app, "the print task", move |_, state| {
        ready_to_open(state, &day, &file).map(|(_, view)| view)
    })
    .await
}

/// The bytes of an output of `day` that is there, for the print preview.
#[tauri::command]
pub async fn output_pdf(app: AppHandle, day: String, file: String) -> Result<Response, String> {
    in_background(app, "the print task", move |_, state| {
        output_bytes(state, &day, &file).map(Response::new)
    })
    .await
}

/// The **Sent** mark of a group PDF: set as its print preview opens, taken back by its ✕.
#[tauri::command]
pub async fn set_sent(
    app: AppHandle,
    day: String,
    batch: BatchId,
    group: String,
    sent: bool,
) -> Result<Vec<String>, String> {
    in_background(app, "the Sent task", move |_, state| {
        let of = GroupMark {
            batch,
            group: &group,
            mark: Mark::Sent,
        };
        mark(state, &day, of, sent)
    })
    .await
}

#[cfg(test)]
mod tests;
