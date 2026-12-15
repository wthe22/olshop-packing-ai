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
use packing_batch::{BatchError, Draft, ReadRequest, amend, look_at_files, read_draft};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::{LeftOutBecause, same_inputs};

use packing_engine::workflows::Workflows;
use packing_pdf::worker::Progress;
use packing_store::Day;

use crate::settings;
use crate::{AppState, OpenDraft};

use super::inputs::{inputs, shop_orders};
use super::logo::{logo_views, read_pictures, tag_views};
use super::plan_view::{entries_of, plan_view};
use super::repeats::{repeats_view, saved_today};
use super::shops::shop_prompt;

use super::views::{ReadResult, ReadStop, ReadWarning};

/// What to read: the files in reading order, the sort rule's name, the batch an amend redoes,
/// and the date the batch is for.
pub(super) struct Reading {
    pub paths: Vec<PathBuf>,
    pub rule: String,
    pub redo: Option<BatchId>,
    pub date: Date,
}

/// Read into a new open draft. The earlier draft goes as the read starts: it was read from another
/// selection, so a read that stops or is cancelled leaves no draft. A stop returns every problem
/// found: a file that does not open as a PDF stops the read, and the other files are read all the
/// same for the problems of their pages. Two files that hold the same orders, every copy printing
/// the same, stop it too: one is taken off first.
pub(super) fn read_into_draft(
    state: &AppState,
    reading: Reading,
    on_progress: impl Fn(Progress) + Send + 'static,
) -> Result<ReadResult, ReadStop> {
    state.clear_draft();
    if reading.paths.is_empty() {
        return Err("Choose at least one label file first.".to_string().into());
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
            let unreadable = checked.unreadable;
            let files = checked.readable;
            if !unreadable.is_empty() && files.is_empty() {
                return Err(ReadStop::unreadable(&unreadable));
            }
            let inputs: Vec<String> = files
                .iter()
                .map(|file| file.path.display().to_string())
                .collect();
            let read = read_draft(ReadRequest {
                worker,
                files,
                workflows: &workflows,
                rule: &rule,
                day: current,
                accounts: &accounts,
                redo: reading.redo,
                cancel,
                progress,
            });
            let mut draft = match (unreadable.is_empty(), read) {
                (true, Err(BatchError::Stop(stop))) => {
                    return Err(ReadStop::pages(stop, &inputs));
                }
                (true, read) => read?,
                (false, Err(BatchError::Stop(stop))) => {
                    let mut both = ReadStop::unreadable(&unreadable);
                    both.add(ReadStop::pages(stop, &inputs));
                    return Err(both);
                }
                (false, Ok(draft)) => {
                    let mut both = ReadStop::unreadable(&unreadable);
                    if let Some(same) = same_orders(&draft, &inputs) {
                        both.add(same);
                    }
                    return Err(both);
                }
                (false, Err(_)) => return Err(ReadStop::unreadable(&unreadable)),
            };
            if let Some(same) = same_orders(&draft, &inputs) {
                return Err(same);
            }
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
        skipped_tags: Vec::new(),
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

/// The read as the screens show it: the counts, the warnings, the logos and shops still to ask
/// about and the plan.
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
        warnings: warnings(draft, day, saved_earlier.len()),
        amend: draft.redo,
        couriers: workflows.couriers.iter().map(|c| c.name.clone()).collect(),
        logos: logo_views(open),
        tags: tag_views(open),
        shops: shop_prompt(draft),
        repeats: repeats_view(draft, &workflows.couriers),
        saved_today: saved_today(draft),
        earlier: open.earlier.clone(),
        plan: plan_view(open, day, workflows),
    }
}

/// The files read that hold the same orders as another, as a stop; `inputs` are their paths in
/// reading order.
fn same_orders(draft: &Draft, inputs: &[String]) -> Option<ReadStop> {
    let mut held: Vec<BTreeSet<&OrderId>> = vec![BTreeSet::new(); inputs.len()];
    for copy in &draft.copies {
        if let Some(orders) = held.get_mut(copy.input) {
            orders.insert(&copy.order_id);
        }
    }
    let orders: Vec<usize> = held.iter().map(BTreeSet::len).collect();
    ReadStop::same_orders(&same_inputs(&draft.copies), &orders, inputs)
}

/// Each order's own warnings under the file it is about, in the files' order; then those about no
/// one file: the orders already saved and the repeats.
fn warnings(draft: &Draft, day: &Day, saved_earlier: usize) -> Vec<ReadWarning> {
    let inputs = draft.inputs(day);
    let mut lines: Vec<(usize, ReadWarning)> = draft
        .findings(day)
        .into_iter()
        .map(|finding| {
            let at = finding
                .pdf
                .and_then(|pdf| inputs.iter().position(|input| input.pdf == pdf))
                .unwrap_or(inputs.len());
            let file = inputs.get(at).map(|input| input.filename.clone());
            (
                at,
                ReadWarning {
                    file,
                    text: finding.text,
                },
            )
        })
        .collect();
    lines.sort_by_key(|(at, _)| *at);
    let mut lines: Vec<ReadWarning> = lines.into_iter().map(|(_, line)| line).collect();
    let unfiled = |text: String| ReadWarning { file: None, text };
    if saved_earlier > 0 {
        lines.push(unfiled(format!(
            "{saved_earlier} orders were already saved today and are left out."
        )));
    }
    let (repeats, extra, pages) = draft.orders.repeat_counts(&draft.copies);
    if repeats > 0 {
        lines.push(unfiled(format!(
            "{repeats} orders are in the files more than once: {extra} copies \
             ({pages} pages) are left out."
        )));
    }
    lines
}
