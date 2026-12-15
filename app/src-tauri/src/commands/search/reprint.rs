//! Reprint (reprint.md): one PDF of the chosen orders' pages written into today's date. The chosen
//! orders are the ticked cards, or under **Select all** every order the search finds but the ones
//! unticked, gathered by walking the search's dates again. A reprint's orders as Search shows them
//! are found by reading the dates before it, newest first, until each is found.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use jiff::civil::Date;
use packing_batch::{ReprintOutcome, ReprintRequest, reprint as write_reprint};
use packing_engine::ids::OrderId;
use packing_store::{DateFiles, DateFolder, dates, is_archived, live_inputs, orders_of};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager};

use super::{OnDate, OrderRow, data_dir, marks_of, on_thread, row, shown_query};
use crate::commands::day::date_of;
use crate::summaries::Progress;
use crate::{ARCHIVED, AppState, settings, today};

/// One ticked row: the order and the date it was saved on.
#[derive(Deserialize)]
pub struct ReprintChoice {
    pub(crate) day: String,
    pub(crate) order_id: String,
}

/// The orders a reprint prints: the ones ticked, or every order the search shown finds that a tick
/// can take, but the ones unticked.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Selection {
    Orders { orders: Vec<ReprintChoice> },
    All { except: Vec<ReprintChoice> },
}

/// How many orders **Select all** takes, and how many of them were printed again before.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SelectionView {
    orders: usize,
    reprinted_before: usize,
}

fn chosen(choices: &[ReprintChoice]) -> Result<Vec<(Date, OrderId)>, String> {
    choices
        .iter()
        .map(|choice| Ok((date_of(&choice.day)?, OrderId::new(&choice.order_id))))
        .collect()
}

/// Every order of the search shown that a tick can take, but `except`, each given to `each` with
/// whether it was printed again before; `read` is told after each date.
fn every_ticked(
    state: &AppState,
    except: &[ReprintChoice],
    stop: &AtomicBool,
    mut read: impl FnMut(Progress),
    mut each: impl FnMut((Date, OrderId), bool),
) -> Result<(), String> {
    let query = shown_query(state)?;
    let except: BTreeSet<(Date, OrderId)> = chosen(except)?.into_iter().collect();
    query.each(stop, |found, progress| {
        if !found.archived {
            let marks = marks_of(state, &found.orders)?;
            for (order, marks) in found.orders.iter().zip(marks) {
                let key = (found.date, order.order.order_id.clone());
                if order.saved_again.is_none() && !except.contains(&key) {
                    each(key, !marks.is_empty());
                }
            }
        }
        read(progress);
        Ok(())
    })
}

/// What **Select all** takes, but `except`.
pub(crate) fn selection(
    state: &AppState,
    except: &[ReprintChoice],
    stop: &AtomicBool,
    read: impl FnMut(Progress),
) -> Result<SelectionView, String> {
    let mut view = SelectionView {
        orders: 0,
        reprinted_before: 0,
    };
    every_ticked(state, except, stop, read, |_, before| {
        view.orders += 1;
        view.reprinted_before += usize::from(before);
    })?;
    Ok(view)
}

/// Refuse a reprint of an order of an archived date: its input is gone.
fn refuse_archived(
    state: &AppState,
    data_dir: &Path,
    orders: &[(Date, OrderId)],
) -> Result<(), String> {
    let dates: Vec<Date> = orders.iter().map(|(date, _)| *date).collect();
    state
        .summaries()
        .read(&dates)
        .map_err(|error| error.to_string())?;
    let archived = state
        .summaries()
        .with(|summaries| dates.iter().any(|date| summaries.archived(data_dir, *date)));
    match archived {
        true => Err(ARCHIVED.to_string()),
        false => Ok(()),
    }
}

#[derive(Serialize)]
pub struct ReprintView {
    made: Option<MadeView>,
    /// The verifier's findings: nothing was kept.
    errors: Vec<String>,
}

#[derive(Serialize)]
pub struct MadeView {
    number: u8,
    /// The date it was written into, for **Open**.
    day: String,
    file: String,
    orders: usize,
}

pub(crate) fn reprint_orders(
    state: &AppState,
    orders: &[(Date, OrderId)],
) -> Result<ReprintView, String> {
    state.write_data(|data, lock| {
        let data_dir = data.dir.clone();
        refuse_archived(state, &data_dir, orders)?;
        let day = data.day_to_write(today(), lock)?;
        let outcome = state
            .with_worker(|worker| {
                write_reprint(
                    &ReprintRequest {
                        worker,
                        data_dir: &data_dir,
                        orders,
                    },
                    &mut day.files,
                )
            })?
            .map_err(|error| error.to_string())?;
        state.summaries().refresh(day.files.day());
        Ok(match outcome {
            ReprintOutcome::Made(made) => ReprintView {
                made: Some(MadeView {
                    number: made.number,
                    day: day.files.day().date.to_string(),
                    file: made.file,
                    orders: made.order_ids.len(),
                }),
                errors: Vec::new(),
            },
            ReprintOutcome::Findings(findings) => ReprintView {
                made: None,
                errors: findings
                    .errors
                    .into_iter()
                    .chain(findings.warnings)
                    .collect(),
            },
        })
    })
}

/// The orders `selection` takes, gathered from the search shown under **Select all**.
pub(crate) fn selected(
    state: &AppState,
    selection: &Selection,
    stop: &AtomicBool,
    read: impl FnMut(Progress),
) -> Result<Vec<(Date, OrderId)>, String> {
    match selection {
        Selection::Orders { orders } => chosen(orders),
        Selection::All { except } => {
            let mut orders = Vec::new();
            every_ticked(state, except, stop, read, |key, _| orders.push(key))?;
            Ok(orders)
        }
    }
}

/// **Select all**'s count before a reprint, each date read told on `progress`.
#[tauri::command]
pub async fn search_selection(
    app: AppHandle,
    except: Vec<ReprintChoice>,
    progress: Channel<Progress>,
) -> Result<SelectionView, String> {
    on_thread(app, AppState::search_stop, move |state, stop| {
        selection(state, &except, stop, |told| {
            let _ = progress.send(told);
        })
    })
    .await
}

/// **Reprint**, on its own thread.
#[tauri::command]
pub async fn reprint(
    app: AppHandle,
    selection: Selection,
    progress: Channel<Progress>,
) -> Result<ReprintView, String> {
    on_thread(app, AppState::search_stop, move |state, stop| {
        let orders = selected(state, &selection, stop, |told| {
            let _ = progress.send(told);
        })?;
        reprint_orders(state, &orders)
    })
    .await
}

/// One order of a reprint: where it was saved, and the order as Search shows it.
#[derive(Serialize)]
pub struct ReprintedView {
    order_id: String,
    /// The newest live order of that ID on the reprint's date or before; none once no live batch
    /// holds it (its batch was reverted since).
    found: Option<OrderRow>,
}

#[derive(Serialize)]
pub struct ReprintedOrdersView {
    /// In printing order.
    orders: Vec<ReprintedView>,
}

/// The orders `printed` (a reprint of `date`) with the dates they were saved on: each the newest
/// live order of its ID on `date` or before. An order no live batch holds any more is left out.
pub(crate) fn reprint_order_dates(
    data_dir: &Path,
    date: Date,
    printed: &[OrderId],
) -> Result<Vec<(Date, OrderId)>, String> {
    let mut found: BTreeMap<OrderId, Date> = BTreeMap::new();
    let before = dates(data_dir).map_err(|error| error.to_string())?;
    for at in before.into_iter().filter(|at| *at <= date).rev() {
        if printed.iter().all(|id| found.contains_key(id)) {
            break;
        }
        let files = DateFiles::read(&DateFolder::new(data_dir, at), false)
            .map_err(|error| error.to_string())?;
        if files.damage().is_some() {
            continue;
        }
        for order in orders_of(files.day()) {
            if printed.contains(&order.order.order_id) {
                found.entry(order.order.order_id).or_insert(at);
            }
        }
    }
    Ok(printed
        .iter()
        .filter_map(|id| Some((*found.get(id)?, id.clone())))
        .collect())
}

pub(crate) fn reprinted_orders(
    state: &AppState,
    day: &str,
    number: u8,
) -> Result<ReprintedOrdersView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let printed = state.with_data(|data| {
        let open = data.open_day(date)?;
        open.files
            .day()
            .reprints
            .iter()
            .find(|reprint| reprint.number == number)
            .map(|reprint| reprint.order_ids.clone())
            .ok_or_else(|| format!("{day} has no reprint {number}."))
    })?;
    let data_dir = data_dir(state)?;
    let mut found: BTreeMap<OrderId, OrderRow> = BTreeMap::new();
    let before = dates(&data_dir).map_err(|error| error.to_string())?;
    for at in before.into_iter().filter(|at| *at <= date).rev() {
        if printed.iter().all(|id| found.contains_key(id)) {
            break;
        }
        let folder = DateFolder::new(&data_dir, at);
        let files = DateFiles::read(&folder, false).map_err(|error| error.to_string())?;
        if files.damage().is_some() {
            continue;
        }
        let archived = is_archived(folder.dir(), &live_inputs(files.day()));
        let orders: Vec<_> = orders_of(files.day())
            .into_iter()
            .filter(|order| printed.contains(&order.order.order_id) && order.saved_again.is_none())
            .filter(|order| !found.contains_key(&order.order.order_id))
            .collect();
        for (order, marks) in orders.iter().zip(marks_of(state, &orders)?) {
            let row = row(
                order,
                marks,
                &workflows.couriers,
                &workflows.accounts,
                &OnDate {
                    archived,
                    dir: folder.dir(),
                },
            );
            found.insert(order.order.order_id.clone(), row);
        }
    }
    Ok(ReprintedOrdersView {
        orders: printed
            .iter()
            .map(|order_id| ReprintedView {
                order_id: order_id.to_string(),
                found: found.remove(order_id),
            })
            .collect(),
    })
}

/// The orders of reprint `number` of `day`, for the Day screen's *Orders ▸*, on a thread of its own:
/// it reads the dates before the reprint.
#[tauri::command]
pub async fn reprint_orders_of(
    app: AppHandle,
    day: String,
    number: u8,
) -> Result<ReprintedOrdersView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        reprinted_orders(&app.state::<AppState>(), &day, number)
    })
    .await
    .map_err(|error| format!("the reprint's orders stopped: {error}"))?
}
