//! Reading a batch into the open draft through `packing-batch`: the chosen files checked and read
//! on the worker with the sort rule, or an amend's own inputs with the batch's rule and its kept
//! copies; a batch read again takes its files with problems first and keeps what the owner gave; the
//! read's progress and its early result carried to the window; and the read result the screens show.

use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::mpsc;
use std::thread;

use jiff::civil::Date;
use packing_batch::{
    BatchError, ChosenFile, Draft, FirstRead, Interrupted, ReadRequest, amend, look_at_files,
    read_draft_first,
};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::orders::PageItem;
use packing_engine::record::BatchSaved;
use packing_engine::repeats::Choices;
use packing_engine::repeats::LeftOutBecause;
use packing_engine::sorting::is_custom_rule_name;

use packing_engine::workflows::{SortRule, Workflows, tracking_form_profile};
use packing_pdf::PdfError;
use packing_pdf::worker::Progress;
use packing_store::{DateFolder, Day};

use crate::settings;
use crate::{AppState, OpenDraft, Pictures};

use super::again::{choices_for, given_for, pages_of};
use super::earlier::earlier_views;
use super::inputs::{batch_shops, inputs};
use super::logo::{logo_views, read_pictures};
use super::plan_view::{entries_of, plan_view};
use super::questions::questions;
use super::repeats::repeats_view;
use super::report::report;
use super::shops::shop_prompt;
use super::stop::ReadStop;
use super::views::{ProfileOn, ReadResult};

/// What to read: the files in reading order, those read first (the files with problems of the read
/// that stood), the sort rule's name, the batch an amend redoes, and the date the batch is for.
pub(super) struct Reading {
    pub paths: Vec<PathBuf>,
    pub first: Vec<PathBuf>,
    pub rule: String,
    pub redo: Option<BatchId>,
    pub date: Date,
    /// The save that did not finish, whose Sort screen is built again; none for any other read.
    pub left: Option<Interrupted>,
}

/// Read into a new open draft, with what the draft that stood leaves to it; a read that stops or is
/// cancelled leaves that draft as it was, and one let go meanwhile opens none. A page never stops
/// it: one that cannot be placed is left out, and the read result says so. What stops it is a rules
/// file that does not load, and a chosen file it cannot read: one that does not open, the second of
/// the same bytes, or one a saved batch of the date read; every such file is named. `on_early` gets
/// the read once the files read first are read.
pub(super) fn read_into_draft(
    state: &AppState,
    reading: Reading,
    on_progress: impl Fn(Progress) + Send + 'static,
    on_early: &dyn Fn(ReadResult),
) -> Result<ReadResult, ReadStop> {
    let cancel = state.read_stop().start();
    if reading.paths.is_empty() {
        return Err("Choose at least one label file first.".to_string().into());
    }
    if let Some(fault) = settings::rules_fault(state.program()) {
        return Err(fault.into());
    }
    let (_, workflows) = settings::workflows(state.program())?;
    let stood = state.with_draft(|open| Ok(open.clone())).ok();
    let (folder, day) = state.with_data(|data| {
        let day = data.open_day(reading.date)?;
        day.not_archived()?;
        Ok(day.copied())
    })?;
    let (rule, record) = rule_of(&reading, &folder, &day, &workflows)?;
    let custom = is_custom_rule_name(&rule.name);
    let skipped = (stood.as_ref()).map_or_else(Vec::new, |open| open.skipped_logos.clone());

    let (progress, received) = mpsc::channel::<Progress>();
    let forwarder = thread::spawn(move || {
        while let Ok(progress) = received.recv() {
            on_progress(progress);
        }
    });
    let read = state.with_worker(|worker| -> Result<_, ReadStop> {
        let checked = look_at_files(worker, &reading.paths, &folder, &day, reading.redo)?;
        if let Some(stop) = ReadStop::files(&checked.readable, &checked.unreadable) {
            return Err(stop);
        }
        let files = checked.readable;
        let mut early = |draft: &Draft| {
            let open = opened(reading.date, draft.clone(), HashMap::new(), skipped.clone());
            on_early(read_result(&open, &folder, &day, &workflows));
        };
        let (first, earlier, choices) = first_of(&files, &reading.first, stood.as_ref());
        let mut draft = read_draft_first(
            ReadRequest {
                worker,
                given: match (&reading.left, &stood) {
                    (Some(left), _) => left.given.clone(),
                    (None, Some(open)) => given_for(open, &files),
                    (None, None) => Default::default(),
                },
                files,
                workflows: &workflows,
                rule: &rule,
                day: &day,
                accounts: &workflows.accounts,
                redo: reading.redo,
                cancel: cancel.clone(),
                progress,
            },
            FirstRead {
                first,
                earlier,
                choices,
                early: &mut early,
            },
        )?;
        if let Some(record) = &record {
            draft.keep_as_recorded(record)?;
        }
        let pictures = read_pictures(worker, &draft);
        Ok((draft, pictures))
    });
    let _ = forwarder.join();
    let (draft, pictures) = read??;

    let mut open = opened(reading.date, draft, pictures, skipped);
    open.custom = custom && reading.left.is_some();
    let result = read_now(state, &open, &workflows)?;
    match state.set_draft(open, &cancel) {
        true => Ok(result),
        false => Err(BatchError::Pdf(PdfError::Cancelled).into()),
    }
}

/// The sort rule a read uses, and the batch as it was saved when an amend redoes it.
fn rule_of(
    reading: &Reading,
    folder: &DateFolder,
    day: &Day,
    workflows: &Workflows,
) -> Result<(SortRule, Option<BatchSaved>), String> {
    if let Some(left) = &reading.left {
        return Ok((left.rule.clone(), Some(left.record.clone())));
    }
    let Some(batch) = reading.redo else {
        let rule = workflows.sort_rule(&reading.rule).cloned();
        return rule
            .map(|rule| (rule, None))
            .ok_or_else(|| format!("There is no sort rule \"{}\".", reading.rule));
    };
    let redo = amend(folder, day, workflows).map_err(|error| error.to_string())?;
    if redo.batch != batch {
        return Err("The batch to redo is no longer the newest.".to_string());
    }
    Ok((redo.rule, Some(day.live[&batch].saved.clone())))
}

/// A draft read, opened with its plan: the pictures the prompts show and the logos passed over.
fn opened(
    date: Date,
    draft: Draft,
    pictures: HashMap<String, Pictures>,
    skipped_logos: Vec<String>,
) -> OpenDraft {
    let mut open = OpenDraft {
        date,
        entries: entries_of(&draft.plan.groups),
        draft,
        pictures,
        skipped_logos,
        custom: false,
        earlier: None,
    };
    open.apply_plan();
    open
}

/// What to read first and what the draft that stood leaves for it: the places of `first` in
/// `files`, that draft's pages of the others, and its picks.
fn first_of(
    files: &[ChosenFile],
    first: &[PathBuf],
    stood: Option<&OpenDraft>,
) -> (Vec<usize>, Option<Vec<PageItem>>, Choices) {
    let first: Vec<usize> = (files.iter().enumerate())
        .filter(|(_, file)| first.contains(&file.path))
        .map(|(at, _)| at)
        .collect();
    let rest: Vec<usize> = (0..files.len()).filter(|at| !first.contains(at)).collect();
    let earlier = stood.and_then(|open| pages_of(open, files, &rest));
    let choices = stood
        .map(|open| choices_for(open, files))
        .unwrap_or_default();
    (first, earlier, choices)
}

/// The label profiles that are on, in file order, each with its courier's name; then each courier
/// with no profile at all, under the name the profile an answer makes for it gets (one whose
/// profiles are off is found by **Try disabled**).
fn profiles_on(workflows: &Workflows) -> Vec<ProfileOn> {
    let on = (workflows.profiles_on()).map(|profile| ProfileOn {
        courier: profile.courier.as_str().to_string(),
        courier_name: (workflows.courier(&profile.courier))
            .map_or_else(String::new, |courier| courier.name.clone()),
        name: profile.name.clone(),
    });
    let has_one = |code| (workflows.profiles.iter()).any(|profile| &profile.courier == code);
    let none_on = (workflows.couriers.iter()).filter_map(|courier| {
        let (name, made) = tracking_form_profile(workflows, &courier.code);
        (made && !has_one(&courier.code)).then(|| ProfileOn {
            courier: courier.code.as_str().to_string(),
            courier_name: courier.name.clone(),
            name,
        })
    });
    on.chain(none_on).collect()
}

/// The read of the open draft as it now is, on its date.
pub(super) fn read_now(
    state: &AppState,
    open: &OpenDraft,
    workflows: &Workflows,
) -> Result<ReadResult, String> {
    state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(read_result(open, &day.folder, day.files.day(), workflows))
    })
}

/// The read as the screens show it: the counts, what the read could not do, the logos, IDs,
/// couriers and shops still to ask about and the plan.
pub(super) fn read_result(
    open: &OpenDraft,
    folder: &DateFolder,
    day: &Day,
    workflows: &Workflows,
) -> ReadResult {
    let draft = &open.draft;
    let saved_earlier: BTreeSet<&OrderId> = draft
        .orders
        .left_out
        .iter()
        .filter(|left| matches!(left.because, LeftOutBecause::SavedEarlier { .. }))
        .map(|left| &draft.copies[left.copy].order_id)
        .collect();
    ReadResult {
        files: draft.files.len(),
        inputs: inputs(draft),
        batch_shops: batch_shops(draft),
        pages: draft.files.iter().map(|f| usize::from(f.page_count)).sum(),
        orders: draft.orders.kept.len(),
        already_saved: saved_earlier.len(),
        report: report(draft, workflows, &open.skipped_logos),
        questions: questions(draft, workflows, &open.skipped_logos),
        amend: draft.redo,
        couriers: workflows.couriers.iter().map(|c| c.name.clone()).collect(),
        courier_codes: (workflows.couriers.iter())
            .map(|c| c.code.as_str().to_string())
            .collect(),
        profiles: profiles_on(workflows),
        any_disabled: workflows.profiles.iter().any(|profile| !profile.enabled),
        logos: logo_views(open),
        shops: shop_prompt(draft),
        repeats: repeats_view(draft, &workflows.couriers),
        earlier: earlier_views(open),
        plan: plan_view(open, folder, day, workflows),
    }
}
