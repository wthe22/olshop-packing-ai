//! Settings' *Item name separators* (ui/settings.md): the texts an item's name is cut at where it is
//! shown, read from `config.toml` and written there under the data folder's lock.

use packing_engine::workflows::{separators_text, write_separators};
use tauri::State;

use crate::{AppState, settings};

pub(crate) fn shown(state: &AppState) -> Result<String, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    Ok(separators_text(&workflows.item_name_separators))
}

/// Write `typed` and return it as the box shows it; an open draft's names follow. Nothing is
/// written when it is refused.
pub(crate) fn write(state: &AppState, typed: &str) -> Result<String, String> {
    let (_, after) = state.write_data(|_, _| {
        settings::change_config(state.program(), |parser, config| {
            write_separators(parser, config, typed).map_err(|error| error.to_string())
        })
    })?;
    let separators = after.item_name_separators;
    let text = separators_text(&separators);
    // No open draft is no failure.
    let _ = state.with_draft(|open| {
        open.draft.separators = separators;
        Ok(())
    });
    Ok(text)
}

/// The separators as `config.toml` lists them: `" | ", " / "`.
#[tauri::command]
pub fn item_name_separators(state: State<'_, AppState>) -> Result<String, String> {
    shown(&state)
}

#[tauri::command]
pub fn set_item_name_separators(
    state: State<'_, AppState>,
    typed: String,
) -> Result<String, String> {
    write(&state, &typed)
}

#[cfg(test)]
mod tests;
