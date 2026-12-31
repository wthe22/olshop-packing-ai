//! The *Accounts* tab of the Shops page (ui/shops.md): the accounts of `config.toml`, read, and
//! written as the page leaves them under the data folder's lock.

use packing_engine::accounts::{Account, AccountEdit, NameError, edited_accounts};
use tauri::State;

use crate::{AppState, settings};

/// **Save**: every change of the page at once, on the accounts as they are now; nothing is written
/// when a name is refused. Returns the accounts as written.
pub(crate) fn save(
    state: &AppState,
    edits: &[AccountEdit],
    deleted: &[String],
) -> Result<Vec<Account>, String> {
    state.write_data(|_, _| {
        settings::change_accounts(state.program(), |accounts| {
            *accounts = edited_accounts(accounts, edits, deleted)
                .map_err(|(about, error)| refusal(&about, &error))?;
            Ok(())
        })
    })
}

/// Why nothing was written; `about` is the account or the shop refused.
fn refusal(about: &str, error: &NameError) -> String {
    match error {
        NameError::NoAccount => format!(
            "Not saved: {about} was renamed or deleted after Shops was opened. Close Shops and open \
             it again."
        ),
        // The form tells of a shop the page knows another account has. The account the error names may be
        // the one being saved, so none is named here.
        NameError::ShopListed { .. } => format!(
            "Not saved: {about} was added to another account after Shops was opened. Close Shops and \
             open it again."
        ),
        error => format!("Not saved: {error}."),
    }
}

/// The accounts, in the order they were made.
#[tauri::command(async)]
pub fn accounts_list(state: State<'_, AppState>) -> Result<Vec<Account>, String> {
    settings::accounts(state.program())
}

#[tauri::command(async)]
pub fn accounts_save(
    state: State<'_, AppState>,
    edits: Vec<AccountEdit>,
    deleted: Vec<String>,
) -> Result<Vec<Account>, String> {
    save(&state, &edits, &deleted)
}

#[cfg(test)]
mod tests;
