//! The New batch, Plan and save commands the window calls, over the modules beside this file.
//! The batch is for the open date (the Day screen's); the draft lives in [`AppState`] until it is
//! saved or discarded.

use std::path::PathBuf;

use jiff::civil::Date;
use packing_batch::{ChosenFile, interrupted, look_at_files};
use packing_engine::ids::BatchId;
use packing_engine::orders::LogoAnswer;
use packing_pdf::worker::Progress;
use packing_store::{CopyIn, OperationKind, newest_batch_rule, reopen_unfinished, sha256_of};
use serde::Serialize;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, State};

use crate::commands::day::{check_newest, date_of};
use crate::commands::in_background;
use crate::{AppState, settings};

mod again;
mod disabled;
pub(crate) mod earlier;
mod input_pdf;
mod inputs;
pub(crate) mod logo;
mod plan_view;
pub(crate) mod questions;
mod read;
mod repeats;
mod report;
mod save;
mod shops;
mod stop;
mod take_off;

mod views;

use self::disabled::{Asked, DisabledFitView};
use self::questions::PageView;
use self::read::{Reading, read_into_draft, read_now};
use self::repeats::Pick;
use self::shops::ShopAnswer;
use self::stop::ReadStop;
pub(crate) use self::views::SaveProgressEvent;
use self::views::{
    AmendStart, FileCheckView, PlanEdit, PlanView, ReadProgress, ReadResult, SaveResultView,
    file_view,
};

/// *Add files* / a drop: each file's page count, size, time, why it does not open and *used in
/// batch n*; on an amend's selection page (`redo`), never the batch being redone. Two paths of
/// the same bytes are both answered: the screen leaves the second out or marks it. `day` is the date on screen, which the
/// batch is for: another may have been opened since, by Search or Reminders.
#[tauri::command(async)]
pub fn check_files(
    state: State<'_, AppState>,
    day: String,
    paths: Vec<String>,
    redo: Option<BatchId>,
) -> Result<Vec<FileCheckView>, String> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    checked(&state, date_of(&day)?, &paths, redo)
}

pub(crate) fn checked(
    state: &AppState,
    date: Date,
    paths: &[PathBuf],
    redo: Option<BatchId>,
) -> Result<Vec<FileCheckView>, String> {
    let (folder, day) = state.with_data(|data| Ok(data.open_day(date)?.copied()))?;
    let checked = state
        .with_worker(|worker| look_at_files(worker, paths, &folder, &day, redo))?
        .map_err(|error| error.to_string())?;
    // In the order chosen, so the list shows a file that does not open where it was put.
    let files: Vec<FileCheckView> = paths
        .iter()
        .filter_map(|path| {
            let found = |list: &[ChosenFile]| list.iter().find(|file| &file.path == path).cloned();
            found(&checked.readable)
                .map(|file| file_view(&file, None))
                .or_else(|| {
                    (checked.unreadable.iter())
                        .find(|unreadable| &unreadable.file.path == path)
                        .map(|unreadable| file_view(&unreadable.file, Some(unreadable.problem)))
                })
        })
        .collect();
    Ok(files)
}

/// The sort rules New batch offers — those that are on, in file order — and the one to preselect:
/// the open draft's rule (the Plan screen's *Back*), else the rule of the newest batch on
/// whichever date, else the first. A rule that is off is never preselected.
#[derive(Serialize)]
pub struct SortRulesView {
    rules: Vec<String>,
    preselected: String,
    /// The rule of the newest batch, on or off; none before the first batch.
    last_used: Option<String>,
}

#[tauri::command(async)]
pub fn sort_rules(state: State<'_, AppState>) -> Result<SortRulesView, String> {
    sort_rules_of(&state)
}

pub(crate) fn sort_rules_of(state: &AppState) -> Result<SortRulesView, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    let rules: Vec<String> = workflows
        .sort_rules
        .iter()
        .filter(|rule| rule.enabled)
        .map(|rule| rule.name.clone())
        .collect();
    let draft = state
        .with_draft(|open| Ok(open.draft.rule_name.clone()))
        .ok();
    let last_used = state
        .with_data(|data| newest_batch_rule(&data.dir).map_err(|error| error.to_string()))
        .ok()
        .flatten();
    let preselected = draft
        .iter()
        .chain(&last_used)
        .find(|name| rules.contains(name))
        .or(rules.first())
        .cloned()
        .unwrap_or_default();
    Ok(SortRulesView {
        rules,
        preselected,
        last_used,
    })
}

/// *Read labels*: read on a blocking thread, emitting `read-progress {page, pages}`, and
/// `read-early` with the read once the files of `first` are read, before the others. A read that
/// goes through replaces the open draft. A new batch reads with the preselected sort rule (the Sort
/// screen chooses another); `redo` is the batch an amend redoes, which reads with that batch's rule. `day`
/// is the date on screen, which the batch is read for and saved into.
#[tauri::command]
pub async fn read_labels(
    app: AppHandle,
    day: String,
    paths: Vec<String>,
    first: Vec<String>,
    redo: Option<BatchId>,
) -> Result<ReadResult, ReadStop> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    let first: Vec<PathBuf> = first.into_iter().map(PathBuf::from).collect();
    in_background(app, "the reading task", move |app, state| {
        // The sort rules are read from the rules files: a mistake there is named with its line.
        if let Some(fault) = settings::rules_fault(state.program()) {
            return Err(fault.into());
        }
        let reading = Reading {
            paths,
            first,
            rule: sort_rules_of(state)?.preselected,
            redo,
            date: date_of(&day)?,
            left: None,
        };
        let early = |result: ReadResult| {
            let _ = app.emit("read-early", &result);
        };
        read_into_draft(state, reading, progress_to(app.clone()), &early)
    })
    .await
}

/// The Plan screen's **Sort rule**: the plan built again from another rule.
#[tauri::command(async)]
pub fn choose_rule(state: State<'_, AppState>, name: String) -> Result<PlanView, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        plan_view::choose_rule(open, &workflows, &name)?;
        plan_view::plan_now(&state, open, &workflows)
    })
}

fn progress_to(app: AppHandle) -> impl Fn(Progress) + Send + 'static {
    move |progress: Progress| {
        let _ = app.emit(
            "read-progress",
            ReadProgress {
                page: progress.page,
                pages: progress.pages,
            },
        );
    }
}

/// *Cancel* while reading: nothing is written.
#[tauri::command]
pub fn cancel_read(state: State<'_, AppState>) {
    state.read_stop().stop();
}

/// The logo prompt's answer about one unseen logo; the read as it now is.
#[tauri::command(async)]
pub fn answer_logo(
    state: State<'_, AppState>,
    hash: String,
    answer: LogoAnswer,
) -> Result<ReadResult, String> {
    logo::answer_logo(&state, &hash, &answer)
}

/// Check data's answer about a courier logo met reading a date again: written into
/// `parser.toml`; the page checks the dates that carry it again.
#[tauri::command(async)]
pub fn answer_check_logo(
    state: State<'_, AppState>,
    hash: String,
    answer: LogoAnswer,
) -> Result<(), String> {
    logo::remember_logo_answer(&state, &hash, &answer).map(|_| ())
}

/// The Order ID question's *Use*: the ID typed for the page `at`, for this batch only; the read as
/// it now is.
#[tauri::command(async)]
pub fn give_order_id(
    state: State<'_, AppState>,
    at: PageView,
    order_id: String,
) -> Result<ReadResult, String> {
    questions::give_order_id(&state, at, &order_id)
}

/// The Order ID question's form, read after `caption` (anywhere when it is empty), written into
/// `parser.toml`; the read as it now is.
#[tauri::command(async)]
pub fn add_order_id_form(
    state: State<'_, AppState>,
    at: questions::PageView,
    caption: String,
    form: String,
) -> Result<ReadResult, String> {
    questions::add_order_form(&state, at, &caption, &form)
}

/// The tracking-ID question's *Use*: the ID typed for the order, for this batch only.
#[tauri::command(async)]
pub fn give_tracking_id(
    state: State<'_, AppState>,
    order_id: String,
    tracking_id: String,
) -> Result<ReadResult, String> {
    questions::give_tracking_id(&state, &order_id, &tracking_id)
}

/// The courier question's answer: the courier named for these orders, for this batch only.
#[tauri::command(async)]
pub fn give_courier(
    state: State<'_, AppState>,
    order_ids: Vec<String>,
    courier: String,
) -> Result<ReadResult, String> {
    questions::give_courier(&state, &order_ids, &courier)
}

/// *Try disabled profiles* on a question: the label profiles that are off which, each switched on alone,
/// fit the orders asked about.
#[tauri::command(async)]
pub fn try_disabled(
    state: State<'_, AppState>,
    asked: Asked,
) -> Result<Vec<DisabledFitView>, String> {
    disabled::try_disabled(&state, &asked)
}

/// *Use* on a disabled profile that fits: what it gives the orders asked about, for this batch
/// only; the read as it now is.
#[tauri::command(async)]
pub fn use_disabled(
    state: State<'_, AppState>,
    asked: Asked,
    courier: String,
    name: String,
) -> Result<ReadResult, String> {
    disabled::use_disabled(&state, &asked, &courier, &name)
}

/// *Enable* on a disabled profile that fits: switched on in `parser.toml`; the read as it now is.
#[tauri::command(async)]
pub fn enable_disabled(
    state: State<'_, AppState>,
    courier: String,
    name: String,
) -> Result<ReadResult, String> {
    disabled::enable(&state, &courier, &name)
}

/// The draft read again with the rules as they now are: after a courier's form was set from a
/// question.
#[tauri::command(async)]
pub fn read_draft_again(state: State<'_, AppState>) -> Result<ReadResult, String> {
    questions::read_with_rules(&state)
}

/// × on a file of the read: the file taken out of the batch, what was given on its pages and the
/// copies picked in it with it, and the batch worked out again from the pages already read; the
/// read as it now is.
#[tauri::command(async)]
pub fn take_off_file(state: State<'_, AppState>, path: String) -> Result<ReadResult, String> {
    take_off::take_off(&state, &PathBuf::from(path))
}

/// New batch's **Open**: a listed input PDF's bytes for the app's viewer, read on its own thread.
#[tauri::command]
pub async fn input_pdf(app: AppHandle, path: String) -> Result<Response, String> {
    in_background(app, "the open task", move |_, _| {
        input_pdf::input_bytes(&path).map(Response::new)
    })
    .await
}

/// The viewer's **Open with default app** on an input PDF: the file in the PC's PDF viewer.
#[tauri::command(async)]
pub fn open_input(path: String) -> Result<(), String> {
    input_pdf::open_input(&path)
}

/// A question's label page, drawn whole; none when it cannot be drawn.
#[tauri::command(async)]
pub fn question_page(state: State<'_, AppState>, at: PageView) -> Result<Option<String>, String> {
    questions::question_page(&state, at)
}

/// The shop prompt's *Continue*: the shops written into `config.toml` and every order
/// given its account; the read as it now is.
#[tauri::command(async)]
pub fn answer_shop(state: State<'_, AppState>, answer: ShopAnswer) -> Result<ReadResult, String> {
    shops::answer_shop(&state, &answer)
}

/// A repeated order's copy picked on the file list, or none: the read as it now is. A pick that
/// cannot apply changes nothing.
#[tauri::command(async)]
pub fn pick_copy(state: State<'_, AppState>, pick: Pick) -> Result<ReadResult, String> {
    picked(&state, &pick)
}

pub(crate) fn picked(state: &AppState, pick: &Pick) -> Result<ReadResult, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        let choices = pick.applied_to(&open.draft)?;
        open.draft
            .choose(choices)
            .map_err(|error| error.to_string())?;
        read_now(state, open, &workflows)
    })
}

/// Apply the plan edits and sort again.
#[tauri::command(async)]
pub fn plan(state: State<'_, AppState>, edits: Vec<PlanEdit>) -> Result<PlanView, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        plan_view::apply_edits(open, &edits)?;
        plan_view::plan_now(&state, open, &workflows)
    })
}

/// *Save batch* on its own thread, emitting `save-progress {stage, page, pages}`. `save_anyway`
/// is the findings dialog's *Save anyway*.
#[tauri::command]
pub async fn save_batch(
    app: AppHandle,
    save_anyway: Option<bool>,
) -> Result<SaveResultView, String> {
    in_background(app, "the save task", move |app, state| {
        let progress = |progress| {
            let _ = app.emit("save-progress", SaveProgressEvent::of(progress));
        };
        save::save_draft(state, save_anyway.unwrap_or(false), &progress)
    })
    .await
}

/// *Cancel* on the file list, or *Cancel amend*: the draft is forgotten; nothing was saved.
#[tauri::command(async)]
pub fn discard_draft(state: State<'_, AppState>) {
    state.clear_draft();
}

/// *Amend* `batch`, which must still be the newest: its inputs from `input/` read again with its
/// rule and its kept copies, the draft open; the file list comes back for the amend's *Back*.
#[tauri::command]
pub async fn start_amend(
    app: AppHandle,
    day: String,
    batch: BatchId,
) -> Result<AmendStart, String> {
    let date = date_of(&day)?;
    in_background(app, "the amend task", move |app, state| {
        amend_start(state, date, batch, progress_to(app.clone()))
    })
    .await
}

pub(crate) fn amend_start(
    state: &AppState,
    date: Date,
    batch: BatchId,
    on_progress: impl Fn(Progress) + Send + 'static,
) -> Result<AmendStart, String> {
    let files = state.with_data(|data| {
        let open = data.open_day(date)?;
        open.not_archived()?;
        check_newest(open.files.day(), batch)?;
        let (_, workflows) = settings::workflows(state.program())?;
        let redo = packing_batch::amend(&open.folder, open.files.day(), &workflows)
            .map_err(|error| error.to_string())?;
        Ok(redo.files)
    })?;
    let reading = Reading {
        paths: files.iter().map(|file| file.path.clone()).collect(),
        first: Vec::new(),
        rule: String::new(),
        redo: Some(batch),
        date,
        left: None,
    };
    let read =
        read_into_draft(state, reading, on_progress, &|_| {}).map_err(|stop| stop.message)?;
    Ok(AmendStart {
        batch,
        files: files.iter().map(|file| file_view(file, None)).collect(),
        read,
    })
}

/// **View** on a save or an amend that did not finish: its date put back as it was, and its labels read
/// again into the Sort screen as it was left. The change stays in `working/` until the owner answers.
/// None when an input PDF is gone or was changed: the page cannot be built again.
#[tauri::command]
pub async fn view_interrupted(app: AppHandle, name: String) -> Result<Option<AmendStart>, String> {
    in_background(app, "the interrupted save", move |app, state| {
        interrupted_start(state, &name, progress_to(app.clone()))
    })
    .await
}

pub(crate) fn interrupted_start(
    state: &AppState,
    name: &str,
    on_progress: impl Fn(Progress) + Send + 'static,
) -> Result<Option<AmendStart>, String> {
    let operation = state.write_data(|data, _lock| {
        data.day = None;
        let (_, operation) =
            reopen_unfinished(&data.dir, name).map_err(|error| error.to_string())?;
        Ok(operation)
    })?;
    let left = interrupted(&operation).map_err(|error| error.to_string())?;
    let (Some(batch), Some(left)) = (operation.batch, left) else {
        return Err(format!("{name} is not a save."));
    };
    let whole = |copy: &CopyIn| sha256_of(&copy.source).is_ok_and(|sha| sha == copy.sha256);
    if !operation.copy.iter().all(whole) {
        return Ok(None);
    }
    let paths: Vec<PathBuf> = operation
        .copy
        .iter()
        .map(|copy| copy.source.clone())
        .collect();
    let redo = (operation.operation == OperationKind::Amend).then_some(batch);
    let reading = Reading {
        paths: paths.clone(),
        first: Vec::new(),
        rule: String::new(),
        redo,
        date: operation.date,
        left: Some(left),
    };
    let read =
        read_into_draft(state, reading, on_progress, &|_| {}).map_err(|stop| stop.message)?;
    Ok(Some(AmendStart {
        batch,
        files: checked(state, operation.date, &paths, redo)?,
        read,
    }))
}

#[cfg(test)]
mod tests;
