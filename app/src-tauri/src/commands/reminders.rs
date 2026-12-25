//! The Reminders page (ui/reminders.md): the reminders of `app.toml`, each with where its order is
//! printed now; one added, noted or deleted under the data folder's lock; and orders looked for on
//! the dates their reminders are for. Everything is read from disk on a thread of its own, the data
//! folder's state free meanwhile. The Sort and Day screens read the kept reminders with [`kept`].

use std::path::Path;

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::OrderId;
use packing_engine::record::Datetime;
use packing_engine::reminders::{
    Reminder, ReminderError, add_reminder, delete_reminder, set_reminder_notes,
};
use packing_engine::workflows::Courier;
use packing_store::{
    DataLock, DateFolder, ReminderPlace, change_app_toml, look_for, places, read_app_toml, settle,
};
use serde::Serialize;
use tauri::{AppHandle, Manager};

use crate::commands::search::{OnDate, OrderRow, data_dir, row};
use crate::{AppState, settings};

/// One line of the page.
#[derive(Debug, Serialize)]
pub struct ReminderView {
    order_id: String,
    /// `2026-10-07T14:26:00+07:00`; none: made by a version that kept none.
    create_time: Option<String>,
    /// The last date its order is looked for on, `2026-10-13`; none with no `create_time`.
    until: Option<String>,
    notes: String,
    place: PlaceView,
}

/// Where a reminder's order is.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlaceView {
    NotFound,
    /// Its date does not print it any more: the page looks for it.
    NotThere,
    Found {
        day: String,
        /// None: the date's files cannot be read as they are now.
        order: Option<Box<ReminderOrder>>,
    },
}

/// A found order: what Search shows of it, and whether its group PDF is ticked *Printed*.
#[derive(Debug, Serialize)]
pub struct ReminderOrder {
    #[serde(flatten)]
    row: OrderRow,
    printed: bool,
}

/// The reminders that are for `date`; none when `app.toml` does not read, which the Reminders page
/// says.
pub(crate) fn kept(data_dir: &Path, date: Date) -> Vec<Reminder> {
    let mut kept = read_app_toml(data_dir).map_or_else(|_| Vec::new(), |app| app.reminders);
    kept.retain(|one| one.is_for(date));
    kept
}

/// The couriers' names and the accounts, as Search reads them: from the rules files.
struct Named {
    couriers: Vec<Courier>,
    accounts: Vec<Account>,
}

/// The lines in the order they were added, each with where its order is.
fn views(dir: &Path, reminders: Vec<Reminder>, named: &Named) -> Result<Vec<ReminderView>, String> {
    let places = places(dir, &reminders).map_err(|error| error.to_string())?;
    Ok((reminders.into_iter().zip(places))
        .map(|(one, place)| ReminderView {
            until: one.last_date().map(|date| date.to_string()),
            order_id: one.order_id.to_string(),
            create_time: one.create_time.map(|made| made.to_string()),
            notes: one.notes,
            place: match place {
                ReminderPlace::NotFound => PlaceView::NotFound,
                ReminderPlace::NotThere => PlaceView::NotThere,
                ReminderPlace::Found {
                    date,
                    order,
                    archived,
                } => PlaceView::Found {
                    day: date.to_string(),
                    order: order.map(|order| {
                        let folder = DateFolder::new(dir, date);
                        let on = OnDate {
                            archived,
                            dir: folder.dir(),
                        };
                        Box::new(ReminderOrder {
                            row: row(&order, &named.couriers, &named.accounts, &on),
                            printed: order.ticked,
                        })
                    }),
                },
            },
        })
        .collect())
}

pub(crate) fn listed(state: &AppState) -> Result<Vec<ReminderView>, String> {
    let dir = data_dir(state)?;
    let app = read_app_toml(&dir).map_err(|error| error.to_string())?;
    views(&dir, app.reminders, &named(state)?)
}

fn named(state: &AppState) -> Result<Named, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    Ok(Named {
        couriers: workflows.couriers,
        accounts: workflows.accounts,
    })
}

/// Change the reminders as they are now; one `change` refuses writes nothing. Read-only, nothing.
fn changed(
    state: &AppState,
    change: impl FnOnce(&mut Vec<Reminder>) -> Result<(), ReminderError>,
) -> Result<Vec<ReminderView>, String> {
    state.write_data(|data, _| {
        change_app_toml(&data.dir, |app| change(&mut app.reminders))
            .map_err(|error| error.to_string())?
            .map_err(|refused| refused.to_string())
    })?;
    listed(state)
}

/// **Add** at `now`: written at once; its order is looked for after.
pub(crate) fn add(
    state: &AppState,
    order_id: &str,
    notes: &str,
    now: Datetime,
) -> Result<Vec<ReminderView>, String> {
    changed(state, |list| add_reminder(list, order_id, notes, now))
}

/// The notes typed in a line.
pub(crate) fn set_notes(
    state: &AppState,
    order_id: &str,
    notes: &str,
) -> Result<Vec<ReminderView>, String> {
    changed(state, |list| {
        set_reminder_notes(list, &OrderId::new(order_id), notes)
    })
}

/// **Delete**, one reminder or the ticked ones, written once.
pub(crate) fn delete(state: &AppState, order_ids: &[&str]) -> Result<Vec<ReminderView>, String> {
    changed(state, |list| {
        for order_id in order_ids {
            delete_reminder(list, &OrderId::new(*order_id));
        }
        Ok(())
    })
}

/// Look for the orders of the reminders `order_ids` on the dates each is for, and write where each is.
/// Read-only, the lines say it and nothing is written.
pub(crate) fn look(state: &AppState, order_ids: &[String]) -> Result<Vec<ReminderView>, String> {
    let (dir, read_only) = state.with_data(|data| Ok((data.dir.clone(), data.read_only)))?;
    let told = |error: packing_store::StoreError| error.to_string();
    let mut app = read_app_toml(&dir).map_err(told)?;
    let asked: Vec<Reminder> = (app.reminders.iter())
        .filter(|one| (order_ids.iter()).any(|id| one.order_id.same_as(&OrderId::new(id))))
        .cloned()
        .collect();
    let looked = look_for(&dir, &asked).map_err(told)?;
    if read_only {
        settle(&mut app, &looked);
    } else {
        let _lock = DataLock::acquire(&dir).map_err(told)?;
        app = change_app_toml(&dir, |app| {
            settle(app, &looked);
            app.clone()
        })
        .map_err(told)?;
    }
    views(&dir, app.reminders, &named(state)?)
}

/// Run `work` on a thread of its own: it reads dates from disk, and a write may wait for another
/// copy of the app.
async fn on_thread(
    app: AppHandle,
    work: impl FnOnce(&AppState) -> Result<Vec<ReminderView>, String> + Send + 'static,
) -> Result<Vec<ReminderView>, String> {
    tauri::async_runtime::spawn_blocking(move || work(&app.state::<AppState>()))
        .await
        .map_err(|error| format!("the reminders task stopped: {error}"))?
}

#[tauri::command]
pub async fn reminders_list(app: AppHandle) -> Result<Vec<ReminderView>, String> {
    on_thread(app, listed).await
}

#[tauri::command]
pub async fn reminder_add(
    app: AppHandle,
    order_id: String,
    notes: String,
) -> Result<Vec<ReminderView>, String> {
    on_thread(app, move |state| {
        add(state, &order_id, &notes, Datetime::now())
    })
    .await
}

#[tauri::command]
pub async fn reminder_set_notes(
    app: AppHandle,
    order_id: String,
    notes: String,
) -> Result<Vec<ReminderView>, String> {
    on_thread(app, move |state| set_notes(state, &order_id, &notes)).await
}

#[tauri::command]
pub async fn reminder_delete(
    app: AppHandle,
    order_ids: Vec<String>,
) -> Result<Vec<ReminderView>, String> {
    on_thread(app, move |state| {
        let order_ids: Vec<&str> = order_ids.iter().map(String::as_str).collect();
        delete(state, &order_ids)
    })
    .await
}

#[tauri::command]
pub async fn reminders_look(
    app: AppHandle,
    order_ids: Vec<String>,
) -> Result<Vec<ReminderView>, String> {
    on_thread(app, move |state| look(state, &order_ids)).await
}

#[cfg(test)]
mod tests;
