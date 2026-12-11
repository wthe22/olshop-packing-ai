//! The changes that did not finish (save.md, *A change that did not finish*): at start, and when the
//! data folder is changed, each change left in `working/` is named, and the window asks: **Resume**
//! or **Discard**, whatever state it stopped in. They are looked at only while this copy holds the
//! data folder's lock, so a change another copy is making is never taken for one; read-only, none.

use packing_batch::{BatchError, ResumeRequest, Resumed, discard, resume};
use packing_store::{CannotDiscard, CannotResume, Code, DataLock, Step, Unfinished, unfinished};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::AppState;
use crate::commands::batch::SaveProgressEvent;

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
    /// What it was doing, as `operation.toml` writes it; none when that file is damaged.
    pub operation: Option<String>,
    /// The PDF a reprint or a *make again* writes.
    pub file: Option<String>,
    /// The date's files are already the change's: what is left is moving its files in.
    pub switched: bool,
    /// Why **Resume** is not offered; none when it is.
    pub cannot_resume: Option<String>,
    /// Why **Discard** is not offered; none when it is.
    pub cannot_discard: Option<String>,
    /// The lines of its `progress.txt`, for Details.
    pub steps: Vec<String>,
}

impl From<Unfinished> for UnfinishedChange {
    fn from(left: Unfinished) -> Self {
        UnfinishedChange {
            name: left.name,
            date: left.date.to_string(),
            batch: left.batch.map(|batch| batch.get()),
            operation: left
                .operation
                .as_ref()
                .map(|op| op.operation.code().to_string()),
            file: left.operation.as_ref().and_then(|op| op.file.clone()),
            switched: left.switched,
            cannot_resume: left.resume.err().map(resume_reason),
            cannot_discard: left.discard.err().map(discard_reason),
            steps: left.steps.iter().map(step_line).collect(),
        }
    }
}

/// A step for Details: its date and time without the offset, its code, and the file of a PDF
/// step; a SHA-256 is left out.
fn step_line(step: &Step) -> String {
    let time = step
        .time
        .get(..19)
        .unwrap_or(&step.time)
        .replacen('T', " ", 1);
    let shown = match step.code {
        Code::OperationWritten => &[][..],
        Code::PdfChecked => step.fields.get(1..).unwrap_or_default(),
        _ => &step.fields[..],
    };
    let mut line = format!("{time} {}", step.code.as_str());
    for field in shown {
        line.push(' ');
        line.push_str(field);
    }
    line
}

fn resume_reason(why: CannotResume) -> String {
    match why {
        CannotResume::NoOperation => "its record of what it was doing is missing or damaged".into(),
        CannotResume::DateChanged => "the date was changed after it began".into(),
        CannotResume::RecordsGone(file) => format!("the date's {file} is missing or damaged"),
    }
}

fn discard_reason(why: CannotDiscard) -> String {
    match why {
        CannotDiscard::KeptRecordsDamaged(file) => {
            format!("the copy of the date's {file} from before it is missing or damaged")
        }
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

/// What became of a **Resume** or a **Discard**, and the changes still unfinished.
#[derive(Debug, Serialize)]
pub struct ResumeResult {
    /// The check of a resumed change found something: it waits, for *Save anyway* or *Discard*.
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    /// PDFs the change made that could not be proven whole: the date shows them missing, to make
    /// again.
    pub left_out: Vec<String>,
    /// What failed after the change was saved.
    pub after_save: Vec<String>,
    pub unfinished: Vec<UnfinishedChange>,
}

/// **Resume** (or *Save anyway*) of the change in `name`, under the lock; progress told to
/// `progress`. The date open is read again after it.
pub(crate) fn resume_change(
    state: &AppState,
    name: &str,
    save_anyway: bool,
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
                save_anyway,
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
            result.after_save = after_commit.iter().map(ToString::to_string).collect();
        }
        Resumed::Findings(findings) => {
            result.errors = findings.errors;
            result.warnings = findings.warnings;
        }
    }
    result.unfinished = pending(state)?;
    Ok(result)
}

/// **Discard** of the change in `name`, under the lock: the changes still unfinished.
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

/// **Resume** and *Save anyway*, on their own thread; progress as `resume-progress` events.
#[tauri::command]
pub async fn resume_unfinished(
    app: AppHandle,
    name: String,
    save_anyway: bool,
) -> Result<ResumeResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let window = app.clone();
        resume_change(&app.state::<AppState>(), &name, save_anyway, &|event| {
            let _ = window.emit(PROGRESS, event);
        })
    })
    .await
    .map_err(|error| format!("the resume stopped: {error}"))?
}

#[tauri::command]
pub async fn discard_unfinished(
    app: AppHandle,
    name: String,
) -> Result<Vec<UnfinishedChange>, String> {
    tauri::async_runtime::spawn_blocking(move || discard_change(&app.state::<AppState>(), &name))
        .await
        .map_err(|error| format!("the discard stopped: {error}"))?
}

#[cfg(test)]
mod tests;
