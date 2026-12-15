//! **Check** on the New batch file list (duplicates.md): the batch's orders that a live batch of the
//! 7 dates before saved, each with whether the label it printed there is the same. A warning only:
//! the result is kept with the open draft for the Plan screen, and never saved.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use packing_batch::Draft;
use packing_engine::copies::Copy;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::SavedCopy;
use packing_store::{DateFiles, DateFolder, dates, orders_of};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::read::read_result;
use super::repeats::{DifferenceView, difference_view};
use super::views::ReadResult;
use crate::{AppState, settings};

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
    let found = found_before(&data_dir, date, &wanted)?;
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

/// Each order of `wanted` that a live batch of the dates before `date` saved, newest date first; a
/// damaged date is passed over.
fn found_before(
    data_dir: &Path,
    date: Date,
    wanted: &BTreeMap<OrderId, Copy>,
) -> Result<Vec<EarlierView>, String> {
    let from = date.saturating_sub(DAYS_BEFORE.days());
    let before = dates(data_dir).map_err(|error| error.to_string())?;
    let mut views = Vec::new();
    for at in before
        .into_iter()
        .filter(|at| (from..date).contains(at))
        .rev()
    {
        let files = DateFiles::read(&DateFolder::new(data_dir, at), false)
            .map_err(|error| error.to_string())?;
        if files.damage().is_some() {
            continue;
        }
        for order in orders_of(files.day()) {
            let Some(copy) = wanted.get(&order.order.order_id) else {
                continue;
            };
            if order.saved_again.is_none() {
                let saved = SavedCopy::of(order.batch, &order.order);
                views.push(EarlierView {
                    order_id: order.order.order_id.to_string(),
                    day: at.to_string(),
                    batch: order.batch,
                    difference: saved.difference(copy).map(difference_view),
                });
            }
        }
    }
    Ok(views)
}
