//! The couriers of `parser.toml` (settings.md, new-batch.md): listed with their tracking-ID forms
//! and captions, made by the logo prompt's *New courier* and Settings' **Add**, changed by
//! Settings' **Change**, under the data folder's lock. A batch already read keeps the couriers it
//! was read with until a logo answer reads it again; the next read uses the change.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{CourierEdit, Workflows, add_courier, change_courier};
use serde::Serialize;
use tauri::State;

use crate::{AppState, settings};

/// One courier as Settings and the Sort rules screen show it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CourierView {
    code: String,
    name: String,
    /// Its tracking-ID form as written; none when it has none.
    tracking_id: Option<String>,
    /// The caption its instant label's tracking ID is read after, as written; none when it has none.
    tracking_caption: Option<String>,
}

impl CourierView {
    /// The couriers of `workflows`, in file order.
    pub(crate) fn all(workflows: &Workflows) -> Vec<Self> {
        workflows
            .couriers
            .iter()
            .map(|courier| {
                let classifier = workflows
                    .classifiers
                    .iter()
                    .find(|classifier| classifier.courier == courier.code);
                CourierView {
                    code: courier.code.as_str().to_string(),
                    name: courier.name.clone(),
                    tracking_id: classifier
                        .and_then(|classifier| classifier.tracking_id.as_ref())
                        .map(|form| form.source.clone()),
                    tracking_caption: classifier
                        .and_then(|classifier| classifier.tracking_caption.as_ref())
                        .map(|caption| caption.words.clone()),
                }
            })
            .collect()
    }
}

/// Write `parser.toml` as `edit` makes it from the two files as they are now, and return the
/// couriers as written.
fn write(
    state: &AppState,
    edit: impl FnOnce(&str, &str) -> Result<(String, Workflows), String>,
) -> Result<Vec<CourierView>, String> {
    let workflows = state.write_data(|_, _| settings::change_parser(state.program(), edit))?;
    Ok(CourierView::all(&workflows))
}

pub(crate) fn add(state: &AppState, edit: &CourierEdit) -> Result<Vec<CourierView>, String> {
    write(state, |parser, config| {
        add_courier(parser, config, edit)
            .map(|(text, workflows, _)| (text, workflows))
            .map_err(|error| error.to_string())
    })
}

pub(crate) fn change(
    state: &AppState,
    code: &CourierCode,
    edit: &CourierEdit,
) -> Result<Vec<CourierView>, String> {
    write(state, |parser, config| {
        change_courier(parser, config, code, edit).map_err(|error| error.to_string())
    })
}

/// The couriers, in file order.
#[tauri::command]
pub fn couriers_list(state: State<'_, AppState>) -> Result<Vec<CourierView>, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    Ok(CourierView::all(&workflows))
}

/// A courier added after the others; its code is made from its name.
#[tauri::command]
pub fn courier_add(
    state: State<'_, AppState>,
    name: String,
    tracking_id: Option<String>,
) -> Result<Vec<CourierView>, String> {
    add(&state, &CourierEdit { name, tracking_id })
}

/// The courier `code` renamed and given the tracking-ID form (none: taken out).
#[tauri::command]
pub fn courier_change(
    state: State<'_, AppState>,
    code: String,
    name: String,
    tracking_id: Option<String>,
) -> Result<Vec<CourierView>, String> {
    change(
        &state,
        &CourierCode::new(&code),
        &CourierEdit { name, tracking_id },
    )
}

#[cfg(test)]
mod tests;
