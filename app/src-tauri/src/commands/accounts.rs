//! The Accounts screen (ui/accounts.md): the accounts of `config.toml`, made, renamed,
//! given their shops and deleted under the data folder's lock, and one account's dates, newest first,
//! from each date's orders by shop as counted once when the data folder opened.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use packing_engine::accounts::{
    Account, create_account, delete_account, rename_account, set_shops,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::search::STOPPED;
use crate::summaries::Progress;
use crate::{AppState, settings, today};

/// The event that tells how many dates have been read and counted, while an account's dates wait.
const ACCOUNT_DATES_PROGRESS: &str = "account-dates-progress";

/// One account's dates, newest first.
#[derive(Debug, Serialize)]
pub struct AccountDatesView {
    dates: Vec<AccountDateRow>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct AccountDateRow {
    date: String,
    today: bool,
    orders: usize,
    batches: usize,
}

/// The dates with saved orders of `account`, newest first, from the dates' summaries; while they are
/// still read and counted, `read` is told how far, a tenth of a second apart. A damaged date is passed
/// over. Once `stop` is set it ends with an error.
pub(crate) fn account_dates_of(
    state: &AppState,
    account: &str,
    stop: &AtomicBool,
    mut read: impl FnMut(Progress),
) -> Result<AccountDatesView, String> {
    let today = today();
    let accounts = settings::accounts(state.program())?;
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(STOPPED.to_string());
        }
        if let Some(progress) = state.summaries().counting() {
            read(progress);
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        let found = state
            .summaries()
            .with(|summaries| summaries.account_dates(account, &accounts))?;
        let Some(found) = found else { continue };
        let dates = found
            .into_iter()
            .map(|day| AccountDateRow {
                date: day.date.to_string(),
                today: day.date == today,
                orders: day.orders,
                batches: day.batches,
            })
            .collect();
        return Ok(AccountDatesView { dates });
    }
}

/// Change the accounts under the data folder's lock and return them as written.
pub(crate) fn change(
    state: &AppState,
    change: impl FnOnce(&mut Vec<Account>) -> Result<(), String>,
) -> Result<Vec<Account>, String> {
    state.write_data(|_, _| settings::change_accounts(state.program(), change))
}

fn told(error: impl std::fmt::Display) -> String {
    let text = error.to_string();
    let mut chars = text.chars();
    let first = chars.next().map(|c| c.to_uppercase().to_string());
    format!("{}{}.", first.unwrap_or_default(), chars.as_str())
}

/// The accounts, in the order they were made.
#[tauri::command]
pub fn accounts_list(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    settings::accounts(state.program())
}

/// An account's dates, on its own thread: it may wait for the dates to be counted. Another account's
/// dates asked for stop it.
#[tauri::command]
pub async fn account_dates(app: AppHandle, account: String) -> Result<AccountDatesView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let stop = state.account_stop().start();
        account_dates_of(&state, &account, &stop, |progress| {
            let _ = app.emit(ACCOUNT_DATES_PROGRESS, progress);
        })
    })
    .await
    .map_err(|error| format!("the account's dates stopped: {error}"))?
}

/// The Accounts screen closed: the dates being read stop.
#[tauri::command]
pub fn account_dates_stop(state: State<'_, AppState>) {
    state.account_stop().stop();
}

/// **+ New account**: an account with no shop.
#[tauri::command]
pub fn account_new(state: State<'_, AppState>, name: String) -> Result<Vec<Account>, String> {
    change(&state, |accounts| {
        create_account(accounts, &name).map_err(told)
    })
}

/// **Rename…**: the saved orders of its shops show the new name too.
#[tauri::command]
pub fn account_rename(
    state: State<'_, AppState>,
    from: String,
    to: String,
) -> Result<Vec<Account>, String> {
    change(&state, |accounts| {
        rename_account(accounts, &from, &to).map_err(told)
    })
}

/// **Save**: the account's shops as the fields list them; a refused one is named.
#[tauri::command]
pub fn account_set_shops(
    state: State<'_, AppState>,
    account: String,
    shops: Vec<String>,
) -> Result<Vec<Account>, String> {
    change(&state, |accounts| {
        set_shops(accounts, &account, &shops).map_err(|(at, error)| match shops.get(at) {
            Some(shop) => format!("{shop}: {error}."),
            None => told(error),
        })
    })
}

/// **Delete account**: its shops are asked about again, its saved orders are under *No account*.
#[tauri::command]
pub fn account_delete(state: State<'_, AppState>, name: String) -> Result<Vec<Account>, String> {
    change(&state, |accounts| {
        delete_account(accounts, &name).map_err(told)
    })
}

#[cfg(test)]
mod tests;
