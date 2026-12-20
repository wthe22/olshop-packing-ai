//! **Check** on the New batch file list (duplicates.md): the batch's orders that a live batch of the
//! 7 dates before saved, each with whether the label it printed there is the same. A warning only:
//! the result is kept with the open draft for the Plan screen, and never saved. **Check** on the Day
//! screen does the same for every order the date saved, and only returns what it found.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use packing_batch::Draft;
use packing_engine::copies::Copy;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::{Difference, SavedCopy};
use packing_store::{DateFiles, DateFolder, dates, orders_of};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::super::day::date_of;
use super::read::read_result;
use super::repeats::{DifferenceView, difference_view};
use super::views::ReadResult;
use crate::{AppState, OpenDraft, settings};

/// How many dates before the batch's the check reads.
const DAYS_BEFORE: i64 = 7;

/// An order of the batch saved on an earlier date.
#[derive(Clone, Serialize)]
pub struct EarlierView {
    order_id: String,
    day: String,
    batch: BatchId,
    /// What the label saved there prints otherwise; none: the same label.
    difference: Option<DifferenceView>,
}

/// **Check**: the open draft's read, with the orders found saved on the dates before.
#[tauri::command]
pub async fn check_earlier(app: AppHandle) -> Result<ReadResult, String> {
    tauri::async_runtime::spawn_blocking(move || checked(&app.state::<AppState>()))
        .await
        .map_err(|error| format!("the check stopped: {error}"))?
}

pub(crate) fn checked(state: &AppState) -> Result<ReadResult, String> {
    let (date, wanted) = state.with_draft(|open| Ok((open.date, batch_orders(&open.draft))))?;
    let data_dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let found = found_before(&data_dir, date, |order_id, saved| {
        wanted.get(order_id).map(|copy| saved.difference(copy))
    })?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        let same = |now: &BTreeMap<OrderId, Copy>| now.keys().eq(wanted.keys());
        if open.date != date || !same(&batch_orders(&open.draft)) {
            return Err("The batch changed while it was checked. Check again.".to_string());
        }
        open.earlier = Some(found);
        state.with_data(|data| {
            let day = data.open_day(open.date)?;
            Ok(read_result(open, day.files.day(), &workflows))
        })
    })
}

/// What **Check** found, of the orders still in the batch: after a file was taken off.
pub(super) fn keep_batch_orders(open: &mut OpenDraft) {
    let now = batch_orders(&open.draft);
    if let Some(found) = &mut open.earlier {
        found.retain(|view| now.contains_key(&OrderId::new(view.order_id.as_str())));
    }
}

/// The orders the batch may save, each with the copy it holds now: the orders kept, and each order
/// that waits for the owner's pick with its first copy.
fn batch_orders(draft: &Draft) -> BTreeMap<OrderId, Copy> {
    let kept = draft.orders.kept.iter().copied();
    let waiting = draft.orders.repeats.iter().map(|repeat| repeat.copies[0]);
    kept.chain(waiting)
        .map(|at| {
            let copy = &draft.copies[at];
            (copy.order_id.clone(), copy.clone())
        })
        .collect()
}

/// **Check** on the Day screen: the orders of `day` that a live batch of the 7 dates before saved.
#[tauri::command]
pub async fn check_day_before(app: AppHandle, day: String) -> Result<Vec<EarlierView>, String> {
    tauri::async_runtime::spawn_blocking(move || day_checked(&app.state::<AppState>(), &day))
        .await
        .map_err(|error| format!("the check stopped: {error}"))?
}

pub(crate) fn day_checked(state: &AppState, day: &str) -> Result<Vec<EarlierView>, String> {
    let date = date_of(day)?;
    let data_dir = state.with_data(|data| Ok(data.dir.clone()))?;
    let files =
        DateFiles::read(&DateFolder::new(&data_dir, date)).map_err(|error| error.to_string())?;
    if let Some(damage) = files.damage() {
        return Err(format!("This date cannot be read: {damage}"));
    }
    let saved: BTreeMap<OrderId, SavedCopy> = orders_of(files.day())
        .iter()
        .filter(|order| order.saved_again.is_none())
        .map(|order| {
            let copy = SavedCopy::of(order.batch, &order.order);
            (order.order.order_id.clone(), copy)
        })
        .collect();
    found_before(&data_dir, date, |order_id, earlier| {
        saved
            .get(order_id)
            .map(|later| earlier.difference_from(later))
    })
}

/// Each order a live batch of the dates before `date` saved and `differs` knows, with what it
/// prints otherwise there (`differs` gives none for an order the check does not look for), newest
/// date first; a damaged date is passed over.
fn found_before(
    data_dir: &Path,
    date: Date,
    differs: impl Fn(&OrderId, &SavedCopy) -> Option<Option<Difference>>,
) -> Result<Vec<EarlierView>, String> {
    let from = date.saturating_sub(DAYS_BEFORE.days());
    let before = dates(data_dir).map_err(|error| error.to_string())?;
    let mut views = Vec::new();
    for at in before
        .into_iter()
        .filter(|at| (from..date).contains(at))
        .rev()
    {
        let files =
            DateFiles::read(&DateFolder::new(data_dir, at)).map_err(|error| error.to_string())?;
        if files.damage().is_some() {
            continue;
        }
        for order in orders_of(files.day()) {
            if order.saved_again.is_some() {
                continue;
            }
            let saved = SavedCopy::of(order.batch, &order.order);
            let Some(difference) = differs(&order.order.order_id, &saved) else {
                continue;
            };
            views.push(EarlierView {
                order_id: order.order.order_id.to_string(),
                day: at.to_string(),
                batch: order.batch,
                difference: difference.map(difference_view),
            });
        }
    }
    Ok(views)
}
