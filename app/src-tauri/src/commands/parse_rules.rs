//! The Parse rules page (parse-rules.md): every part of the data folder's `parser.toml` as the page
//! shows it, and its lists and the images that are not couriers written there, under the data
//! folder's lock. The couriers' own edits are in `couriers.rs`.

use packing_engine::workflows::{
    CaptionedEdit, ListEdit, Workflows, forget_not_couriers, write_list,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::couriers::CourierView;
use crate::{AppState, settings};

/// Every part of `parser.toml`, as the Parse rules page shows it.
#[derive(Debug, Serialize)]
pub struct ParseRulesView {
    couriers: Vec<CourierView>,
    /// How many images were answered *Not a courier*.
    not_couriers: usize,
    /// The Order ID forms a token fits anywhere on the page, as written.
    order_id_forms: Vec<String>,
    order_id_captioned: Vec<CaptionedView>,
    ship_by: Vec<String>,
    packing_list: Vec<String>,
}

/// A caption and the form of the ID printed after it, as written.
#[derive(Debug, Serialize, Deserialize)]
pub struct CaptionedView {
    caption: String,
    form: String,
}

impl ParseRulesView {
    pub(crate) fn of(workflows: &Workflows) -> Self {
        ParseRulesView {
            couriers: CourierView::all(workflows),
            not_couriers: workflows.not_courier_logos.len(),
            order_id_forms: workflows
                .order_id_forms
                .iter()
                .map(|form| form.source.clone())
                .collect(),
            order_id_captioned: workflows
                .order_id_captioned
                .iter()
                .map(|captioned| CaptionedView {
                    caption: captioned.caption.words.clone(),
                    form: captioned.form.source.clone(),
                })
                .collect(),
            ship_by: workflows
                .ship_by_captions
                .iter()
                .map(|caption| caption.words.clone())
                .collect(),
            packing_list: workflows.packing_list_text.clone(),
        }
    }
}

/// A list as a list form sends it, whole.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", content = "entries", rename_all = "snake_case")]
pub enum ListEditView {
    OrderIdForms(Vec<String>),
    OrderIdCaptioned(Vec<CaptionedView>),
    ShipBy(Vec<String>),
    PackingList(Vec<String>),
}

impl From<ListEditView> for ListEdit {
    fn from(edit: ListEditView) -> Self {
        match edit {
            ListEditView::OrderIdForms(forms) => ListEdit::OrderIdForms(forms),
            ListEditView::OrderIdCaptioned(pairs) => ListEdit::OrderIdCaptioned(
                pairs
                    .into_iter()
                    .map(|pair| CaptionedEdit {
                        caption: pair.caption,
                        form: pair.form,
                    })
                    .collect(),
            ),
            ListEditView::ShipBy(captions) => ListEdit::ShipBy(captions),
            ListEditView::PackingList(text) => ListEdit::PackingList(text),
        }
    }
}

/// Write `parser.toml` as `edit` makes it from the two files as they are now, and return the
/// rules as written.
pub(crate) fn write(
    state: &AppState,
    edit: impl FnOnce(&str, &str) -> Result<(String, Workflows), String>,
) -> Result<Workflows, String> {
    state.write_data(|_, _| settings::change_parser(state.program(), edit))
}

pub(crate) fn write_one_list(state: &AppState, edit: &ListEdit) -> Result<ParseRulesView, String> {
    let workflows = write(state, |parser, config| {
        write_list(parser, config, edit).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

/// Every part of `parser.toml`, read each time the page opens.
#[tauri::command]
pub fn parse_rules(state: State<'_, AppState>) -> Result<ParseRulesView, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    Ok(ParseRulesView::of(&workflows))
}

/// One list written whole.
#[tauri::command]
pub fn parse_list_write(
    state: State<'_, AppState>,
    edit: ListEditView,
) -> Result<ParseRulesView, String> {
    write_one_list(&state, &edit.into())
}

/// The images answered *Not a courier* forgotten: the next read asks about them again.
#[tauri::command]
pub fn not_couriers_forget(state: State<'_, AppState>) -> Result<ParseRulesView, String> {
    let workflows = write(&state, |parser, config| {
        forget_not_couriers(parser, config).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

#[cfg(test)]
mod tests;
