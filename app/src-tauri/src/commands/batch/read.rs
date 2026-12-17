//! Reading a batch into the open draft through `packing-batch`: the chosen files checked and read
//! on the worker with the sort rule, or an amend's own inputs with the batch's rule and its kept
//! copies; the read's progress carried to the window; and the read result the screens show.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::thread;

use jiff::civil::Date;
use packing_batch::{ReadRequest, amend, look_at_files, read_draft};
use packing_engine::copies::Given;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::LeftOutBecause;

use packing_engine::workflows::Workflows;
use packing_pdf::worker::Progress;
use packing_store::Day;

use crate::settings;
use crate::{AppState, OpenDraft};

use super::inputs::{inputs, shop_orders};
use super::logo::{logo_views, read_pictures};
use super::plan_view::{entries_of, plan_view};
use super::questions::questions;
use super::repeats::{repeats_view, saved_today};
use super::report::report;
use super::shops::shop_prompt;
use super::stop::ReadStop;
use super::views::{ProfileOn, ReadResult};

/// What to read: the files in reading order, the sort rule's name, the batch an amend redoes,
/// and the date the batch is for.
pub(super) struct Reading {
    pub paths: Vec<PathBuf>,
    pub rule: String,
    pub redo: Option<BatchId>,
    pub date: Date,
}

/// Read into a new open draft. The earlier draft goes as the read starts: it was read from another
/// selection, so a read that stops or is cancelled leaves no draft. A page never stops it: one that
/// cannot be placed is left out, and the read result says so. What stops it is a rules file that
/// does not load, and a chosen file it cannot read: one that does not open, the second of the same
/// bytes, or one a saved batch of the date read; every such file is named.
pub(super) fn read_into_draft(
    state: &AppState,
    reading: Reading,
    on_progress: impl Fn(Progress) + Send + 'static,
) -> Result<ReadResult, ReadStop> {
    state.clear_draft();
    if reading.paths.is_empty() {
        return Err("Choose at least one label file first.".to_string().into());
    }
    if let Some(fault) = settings::rules_fault(state.program()) {
        return Err(fault.into());
    }
    let (_, workflows) = settings::workflows(state.program())?;
    let accounts = settings::accounts(state.program())?;

    let cancel = Arc::new(AtomicBool::new(false));
    state.set_cancel(cancel.clone());
    let (progress, received) = mpsc::channel::<Progress>();
    let forwarder = thread::spawn(move || {
        while let Ok(progress) = received.recv() {
            on_progress(progress);
        }
    });
    let read = state.with_data(|data| {
        let day = data.open_day(reading.date)?;
        day.not_archived()?;
        let current = day.files.day();
        let (rule, record) = match reading.redo {
            Some(batch) => {
                let redo = amend(&day.folder, current, &workflows).map_err(|e| e.to_string())?;
                if redo.batch != batch {
                    return Err("The batch to redo is no longer the newest.".to_string());
                }
                (redo.rule, Some(current.live[&batch].saved.clone()))
            }
            None => (
                workflows
                    .sort_rule(&reading.rule)
                    .cloned()
                    .ok_or_else(|| format!("There is no sort rule \"{}\".", reading.rule))?,
                None,
            ),
        };
        state.with_worker(|worker| -> Result<_, ReadStop> {
            let checked =
                look_at_files(worker, &reading.paths, &day.folder, current, reading.redo)?;
            if let Some(stop) = ReadStop::files(&checked.readable, &checked.unreadable) {
                return Err(stop);
            }
            let files = checked.readable;
            let mut draft = read_draft(ReadRequest {
                worker,
                files,
                workflows: &workflows,
                rule: &rule,
                day: current,
                accounts: &accounts,
                redo: reading.redo,
                given: Given::default(),
                cancel,
                progress,
            })?;
            if let Some(record) = &record {
                draft.keep_as_recorded(record)?;
            }
            let pictures = read_pictures(worker, &draft);
            Ok((draft, pictures))
        })
    });
    state.clear_cancel();
    let _ = forwarder.join();
    let (draft, pictures) = read??;

    let mut open = OpenDraft {
        date: reading.date,
        entries: entries_of(&draft.plan.groups),
        draft,
        pictures,
        skipped_logos: Vec::new(),
        custom: false,
        earlier: None,
    };
    open.apply_plan();
    let result = state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(read_result(&open, day.files.day(), &workflows))
    })?;
    state.set_draft(open);
    Ok(result)
}

/// The label profiles that are on, in file order, each with its courier's name.
fn profiles_on(workflows: &Workflows) -> Vec<ProfileOn> {
    (workflows.profiles_on())
        .map(|profile| ProfileOn {
            courier: profile.courier.as_str().to_string(),
            courier_name: (workflows.courier(&profile.courier))
                .map_or_else(String::new, |courier| courier.name.clone()),
            name: profile.name.clone(),
        })
        .collect()
}

/// The read as the screens show it: the counts, what the read could not do, the logos, IDs,
/// couriers and shops still to ask about and the plan.
pub(super) fn read_result(open: &OpenDraft, day: &Day, workflows: &Workflows) -> ReadResult {
    let draft = &open.draft;
    let order_ids: BTreeSet<&OrderId> = draft.copies.iter().map(|c| &c.order_id).collect();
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
        shop_orders: shop_orders(draft),
        pages: draft.files.iter().map(|f| usize::from(f.page_count)).sum(),
        orders: draft.orders.kept.len(),
        total_orders: order_ids.len(),
        already_saved: saved_earlier.len(),
        report: report(draft, workflows),
        questions: questions(draft, workflows),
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
        saved_today: saved_today(draft),
        earlier: open.earlier.clone(),
        plan: plan_view(open, day, workflows),
    }
}
