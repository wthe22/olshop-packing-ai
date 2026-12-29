//! **Check** on the New batch file list (duplicates.md): the batch's orders that a live batch of the
//! 7 dates before saved, each with whether the label it printed there is the same and the input PDF
//! that holds it now. A warning only: the result is kept with the open draft for the Plan screen, and
//! never saved. **Check** on the Day screen does the same for every order the date saved, and only
//! returns what it found.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::ToSpan;
use jiff::civil::Date;
use packing_batch::Draft;
use packing_engine::copies::Copy;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::{Difference, SavedCopy};
use packing_store::{DateFiles, DateFolder, FoundOrder, dates, orders_of};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::super::day::date_of;
use super::read::read_result;
use super::repeats::{DifferenceView, difference_view};
use super::views::ReadResult;
use crate::{AppState, OpenDraft, settings};

/// How many dates before the batch's the check reads.
const DAYS_BEFORE: i64 = 7;

/// A copy of an order that a live batch of an earlier date saved, as a check found it. Which file
/// of the batch holds the order is never kept here: a file taken off or a fix changes it.
#[derive(Clone)]
pub struct SavedBefore {
    order_id: OrderId,
    day: Date,
    copy: SavedCopy,
}

/// An order saved on an earlier date, with where this batch, or the date checked, has it.
#[derive(Serialize)]
pub struct EarlierView {
    order_id: String,
    day: String,
    batch: BatchId,
    /// What the label saved there prints otherwise; none: the same label.
    difference: Option<DifferenceView>,
    /// The input PDF that holds the order's copy, and that copy's pages in it.
    file: FileView,
    page_start: u16,
    page_end: u16,
}

#[derive(Serialize)]
pub struct FileView {
    path: String,
    name: String,
}

impl EarlierView {
    fn new(before: &SavedBefore, difference: Option<Difference>, at: Place) -> Self {
        Self {
            order_id: before.order_id.to_string(),
            day: before.day.to_string(),
            batch: before.copy.batch,
            difference: difference.map(difference_view),
            file: at.file,
            page_start: at.pages.0,
            page_end: at.pages.1,
        }
    }
}

/// Where an order's copy is: its input PDF and its first and last page there.
struct Place {
    file: FileView,
    pages: (u16, u16),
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
    let found = found_before(&data_dir, date, |order_id| wanted.contains_key(order_id))?;
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        let same = |now: &BTreeMap<OrderId, Copy>| now.keys().eq(wanted.keys());
        if open.date != date || !same(&batch_orders(&open.draft)) {
            return Err("The batch changed while it was checked. Check again.".to_string());
        }
        open.earlier = Some(found);
        state.with_data(|data| {
            let day = data.open_day(open.date)?;
            Ok(read_result(
                open,
                (&day.folder, day.files.day()),
                &workflows,
            ))
        })
    })
}

/// What **Check** found, of the orders in the batch as it now is, each at the copy it holds now;
/// none before a check.
pub(super) fn earlier_views(open: &OpenDraft) -> Option<Vec<EarlierView>> {
    let found = open.earlier.as_ref()?;
    let now = batch_orders(&open.draft);
    let views = found.iter().filter_map(|before| {
        let copy = now.get(&before.order_id)?;
        let file = &open.draft.files[copy.input];
        let at = Place {
            file: FileView {
                path: file.path.display().to_string(),
                name: file.filename.clone(),
            },
            pages: (copy.page_start, copy.page_end),
        };
        Some(EarlierView::new(before, before.copy.difference(copy), at))
    });
    Some(views.collect())
}

/// The orders the batch may save, each with the copy it holds now: the orders kept, and each order
/// that waits for the owner's pick with its first copy. An order the owner left out is not one.
fn batch_orders(draft: &Draft) -> BTreeMap<OrderId, Copy> {
    let kept = draft.orders.kept.iter().copied();
    let waiting = (draft.orders.repeats.iter())
        .filter(|repeat| !draft.choices.by_hand.contains_key(&repeat.order_id))
        .map(|repeat| repeat.copies[0]);
    waiting
        .chain(kept)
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
    let saved: BTreeMap<OrderId, FoundOrder> = orders_of(files.day())
        .into_iter()
        .filter(|order| order.saved_again.is_none())
        .map(|order| (order.order.order_id.clone(), order))
        .collect();
    let found = found_before(&data_dir, date, |order_id| saved.contains_key(order_id))?;
    let folder = DateFolder::new(&data_dir, date);
    let views = found.iter().map(|before| {
        let now = &saved[&before.order_id];
        let later = SavedCopy::of(now.batch, &now.order);
        let at = Place {
            file: FileView {
                path: folder.dir().join(&now.stored_input).display().to_string(),
                name: now.input.clone(),
            },
            pages: (now.order.page_start, now.order.page_end),
        };
        EarlierView::new(before, before.copy.difference_from(&later), at)
    });
    Ok(views.collect())
}

/// Each copy a live batch of the dates before `date` saved of an order `wanted` names, newest date
/// first; a damaged date is passed over.
fn found_before(
    data_dir: &Path,
    date: Date,
    wanted: impl Fn(&OrderId) -> bool,
) -> Result<Vec<SavedBefore>, String> {
    let from = date.saturating_sub(DAYS_BEFORE.days());
    let before = dates(data_dir).map_err(|error| error.to_string())?;
    let mut found = Vec::new();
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
            if order.saved_again.is_none() && wanted(&order.order.order_id) {
                found.push(SavedBefore {
                    copy: SavedCopy::of(order.batch, &order.order),
                    order_id: order.order.order_id,
                    day: at,
                });
            }
        }
    }
    Ok(found)
}
