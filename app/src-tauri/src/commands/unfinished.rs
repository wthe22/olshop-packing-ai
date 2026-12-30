//! The changes that did not finish (save.md, *A change that did not finish*): at start, when the
//! data folder is changed and after an error, each change left in `working/` is named with the state it
//! was left in, which says what the window does. They are looked at only while this copy holds the
//! data folder's lock, so a change another copy is making is never taken for one; read-only, none.

use packing_batch::{BatchError, ResumeRequest, Resumed, discard, resume};
use packing_store::{CannotResume, Code, DataLock, Unfinished, unfinished};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::AppState;
use crate::commands::batch::SaveProgressEvent;
use crate::commands::day::after_save;
use crate::commands::in_background;

/// The progress event of a resume, as the save's.
const PROGRESS: &str = "resume-progress";

/// A change that did not finish, as the window asks about it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UnfinishedChange {
    /// Its folder in `working/`.
    pub name: String,
    /// `2026-11-23`.
    pub date: String,
    pub batch: Option<u8>,
    /// What it was doing, as `progress.txt` names it first; none when that line is gone.
    pub operation: Option<String>,
    /// The PDF a *make again* writes.
    pub file: Option<String>,
    pub state: LeftState,
    /// The change can be taken away: the kept copy of the date's files is whole.
    pub can_discard: bool,
}

/// How a change was left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LeftState {
    /// It stopped before `operation.toml` was whole, so before anything of the date was touched.
    NothingChanged,
    /// It stopped before its switch: it is tried again, or cancelled.
    Interrupted,
    /// It is saved: only its files wait to be moved in, which needs no question.
    Saved,
    /// `operation.toml` is damaged or gone after it was whole: not by Packing.
    OperationDamaged,
    /// The date's files are no longer the ones it began from: not by Packing.
    DateChanged,
}

impl From<Unfinished> for UnfinishedChange {
    fn from(left: Unfinished) -> Self {
        UnfinishedChange {
            name: left.name.clone(),
            date: left.date.to_string(),
            batch: left.batch.map(|batch| batch.get()),
            operation: (left.steps.iter())
                .find(|step| step.code == Code::Started)
                .and_then(|step| step.fields.first().cloned()),
            file: left.operation.as_ref().and_then(|op| op.file.clone()),
            state: state_of(&left),
            can_discard: left.discard.is_ok(),
        }
    }
}

fn state_of(left: &Unfinished) -> LeftState {
    let written = (left.steps.iter()).any(|step| step.code == Code::OperationWritten);
    match left.resume {
        Ok(()) if left.switched => LeftState::Saved,
        Ok(()) => LeftState::Interrupted,
        Err(CannotResume::NoOperation) if !written && !left.switched => LeftState::NothingChanged,
        Err(CannotResume::NoOperation) => LeftState::OperationDamaged,
        Err(CannotResume::DateChanged) => LeftState::DateChanged,
    }
}

/// The unfinished changes of the data folder in use; none read-only, and none while another copy
/// holds the lock.
pub(crate) fn pending(state: &AppState) -> Result<Vec<UnfinishedChange>, String> {
    let (dir, read_only) = state.with_data(|data| Ok((data.dir.clone(), data.read_only)))?;
    if read_only {
        return Ok(Vec::new());
    }
    let Some(_lock) = DataLock::try_acquire(&dir).map_err(|error| error.to_string())? else {
        return Ok(Vec::new());
    };
    let left = unfinished(&dir).map_err(|error| error.to_string())?;
    Ok(left.into_iter().map(UnfinishedChange::from).collect())
}

/// What became of a change carried out again, and the changes still unfinished.
#[derive(Debug, Serialize)]
pub struct ResumeResult {
    /// The check found something: the change was cancelled.
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    /// PDFs the change made that could not be proven whole: the date shows them missing, to make
    /// again.
    pub left_out: Vec<String>,
    /// What failed after the change was saved.
    pub after_save: Vec<String>,
    pub unfinished: Vec<UnfinishedChange>,
}

/// The change in `name` carried out again, or finished when it is saved already, under the lock;
/// progress told to `progress`. One whose check finds something is cancelled, as when it first ran. The
/// date open is read again after it.
pub(crate) fn resume_change(
    state: &AppState,
    name: &str,
    progress: &dyn Fn(SaveProgressEvent),
) -> Result<ResumeResult, String> {
    let resumed = state.write_data(|data, _lock| {
        data.day = None;
        let dir = data.dir.clone();
        let resumed = state.with_any_worker(|worker| {
            resume(&ResumeRequest {
                worker,
                data_dir: &dir,
                name,
                progress: &|step| progress(SaveProgressEvent::of(step)),
            })
        });
        resumed.map_err(|error: BatchError| error.to_string())
    })?;
    let mut result = ResumeResult {
        errors: Vec::new(),
        warnings: Vec::new(),
        left_out: Vec::new(),
        after_save: Vec::new(),
        unfinished: Vec::new(),
    };
    match resumed {
        Resumed::Done {
            after_commit,
            left_out,
        } => {
            result.left_out = left_out;
            result.after_save = after_save(&after_commit);
        }
        Resumed::Findings(findings) => {
            result.errors = findings.error_texts();
            result.warnings = findings.warning_texts();
            discard_change(state, name)?;
        }
    }
    result.unfinished = pending(state)?;
    Ok(result)
}

/// The change in `name` cancelled, under the lock: its date as it was before; the changes still
/// unfinished.
pub(crate) fn discard_change(
    state: &AppState,
    name: &str,
) -> Result<Vec<UnfinishedChange>, String> {
    state.write_data(|data, _lock| {
        data.day = None;
        discard(&data.dir, name).map_err(|error| error.to_string())
    })?;
    pending(state)
}

/// The changes left unfinished now: looked at after an error, so one is asked about at once.
#[tauri::command(async)]
pub fn unfinished_changes(state: State<'_, AppState>) -> Result<Vec<UnfinishedChange>, String> {
    pending(&state)
}

/// **Yes** on an interrupted operation, on its own thread; progress as `resume-progress` events.
#[tauri::command]
pub async fn resume_unfinished(app: AppHandle, name: String) -> Result<ResumeResult, String> {
    in_background(app, "the resume", move |app, state| {
        let window = app.clone();
        resume_change(state, &name, &|event| {
            let _ = window.emit(PROGRESS, event);
        })
    })
    .await
}

#[tauri::command]
pub async fn discard_unfinished(
    app: AppHandle,
    name: String,
) -> Result<Vec<UnfinishedChange>, String> {
    in_background(app, "the discard", move |_, state| {
        discard_change(state, &name)
    })
    .await
}

#[cfg(test)]
mod tests;
