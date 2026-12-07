//! The Accounts screen (ui/accounts.md): the accounts of `config.toml`, made, renamed,
//! given their shops and deleted under the data folder's lock.

use packing_engine::accounts::{
    Account, create_account, delete_account, rename_account, set_shops,
};
use tauri::State;

use crate::{AppState, settings};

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
