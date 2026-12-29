//! The *Item names* tab of the Shops page (ui/shops.md): the texts an item's name is cut at where it is
//! shown, read from `config.toml` and written there under the data folder's lock.

use packing_engine::workflows::write_separators;
use tauri::State;

use crate::{AppState, settings};

pub(crate) fn shown(state: &AppState) -> Result<Vec<String>, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    Ok(workflows.item_name_separators.texts().to_vec())
}

/// Write the list and return it as written; an open draft's names follow. Nothing is
/// written when it is refused.
pub(crate) fn write(state: &AppState, separators: Vec<String>) -> Result<Vec<String>, String> {
    let (_, after) = state.write_data(|_, _| {
        settings::change_config(state.program(), |parser, config| {
            write_separators(parser, config, separators).map_err(|error| error.to_string())
        })
    })?;
    let separators = after.item_name_separators;
    let texts = separators.texts().to_vec();
    // No open draft is no failure.
    let _ = state.with_draft(|open| {
        open.draft.separators = separators;
        Ok(())
    });
    Ok(texts)
}

/// The separators as `config.toml` lists them.
#[tauri::command(async)]
pub fn item_name_separators(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    shown(&state)
}

#[tauri::command(async)]
pub fn set_item_name_separators(
    state: State<'_, AppState>,
    separators: Vec<String>,
) -> Result<Vec<String>, String> {
    write(&state, separators)
}

#[cfg(test)]
mod tests;
