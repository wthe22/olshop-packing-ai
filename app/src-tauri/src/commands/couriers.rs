//! The couriers of `parser.toml` (parse-rules.md, new-batch.md): made by the logo prompt's *New
//! courier* and the Parse rules page's **Add**, changed, their logos forgotten and deleted there, and
//! a form set by a read's tracking-ID question, under the data folder's lock. A batch already read
//! keeps the couriers it was read with until it is read again; the next read uses the change.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    CourierEdit, Workflows, add_courier, change_courier, delete_courier, forget_logos, rule_picking,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::parse_rules::{ParseRulesView, write};
use crate::{AppState, settings};

/// One courier as the Parse rules page and the logo prompt show it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CourierView {
    code: String,
    name: String,
    /// Its tracking-ID form as written; none when it has none.
    tracking_id: Option<String>,
    /// The caption its tracking ID is read after, as written; none when it has none.
    tracking_caption: Option<String>,
    /// The words the label prints that name it.
    text: Vec<String>,
    /// How many logos and shapes name it.
    logos: usize,
    /// The sort rule that picks it, so it cannot be deleted; none when no rule does.
    picked_by: Option<String>,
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
                    text: classifier.map_or_else(Vec::new, |classifier| classifier.text.clone()),
                    logos: classifier.map_or(0, |classifier| {
                        classifier.logos.len() + classifier.shapes.len()
                    }),
                    picked_by: rule_picking(workflows, &courier.code).map(str::to_string),
                }
            })
            .collect()
    }
}

/// A courier as the courier form sends it.
#[derive(Debug, Deserialize)]
pub struct CourierEditView {
    name: String,
    tracking_id: Option<String>,
    tracking_caption: Option<String>,
    text: Vec<String>,
}

impl From<CourierEditView> for CourierEdit {
    fn from(edit: CourierEditView) -> Self {
        CourierEdit {
            name: edit.name,
            tracking_id: edit.tracking_id,
            tracking_caption: edit.tracking_caption,
            text: edit.text,
        }
    }
}

pub(crate) fn add(state: &AppState, edit: &CourierEdit) -> Result<Vec<CourierView>, String> {
    let workflows = write(state, |parser, config| {
        add_courier(parser, config, edit)
            .map(|(text, workflows, _)| (text, workflows))
            .map_err(|error| error.to_string())
    })?;
    Ok(CourierView::all(&workflows))
}

pub(crate) fn change(
    state: &AppState,
    code: &CourierCode,
    edit: &CourierEdit,
) -> Result<Vec<CourierView>, String> {
    let workflows = write(state, |parser, config| {
        change_courier(parser, config, code, edit).map_err(|error| error.to_string())
    })?;
    Ok(CourierView::all(&workflows))
}

/// The courier `code` given the form `tracking_id`; its name, caption and words stay.
pub(crate) fn set_form(
    state: &AppState,
    code: &CourierCode,
    tracking_id: String,
) -> Result<Vec<CourierView>, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    let now = CourierView::all(&workflows)
        .into_iter()
        .find(|courier| courier.code == code.as_str())
        .ok_or_else(|| format!("There is no courier {:?}.", code.as_str()))?;
    let edit = CourierEdit {
        name: now.name,
        tracking_id: Some(tracking_id),
        tracking_caption: now.tracking_caption,
        text: now.text,
    };
    change(state, code, &edit)
}

/// A courier added after the others; its code is made from its name.
#[tauri::command]
pub fn courier_add(
    state: State<'_, AppState>,
    edit: CourierEditView,
) -> Result<Vec<CourierView>, String> {
    add(&state, &edit.into())
}

/// The courier `code` as the Parse rules page's courier form leaves it.
#[tauri::command]
pub fn courier_change(
    state: State<'_, AppState>,
    code: String,
    edit: CourierEditView,
) -> Result<Vec<CourierView>, String> {
    change(&state, &CourierCode::new(&code), &edit.into())
}

/// A read's tracking-ID question: the courier `code` given a form.
#[tauri::command]
pub fn courier_form(
    state: State<'_, AppState>,
    code: String,
    tracking_id: String,
) -> Result<Vec<CourierView>, String> {
    set_form(&state, &CourierCode::new(&code), tracking_id)
}

/// The courier `code` without its logos: the next read asks about them again.
#[tauri::command]
pub fn courier_forget_logos(
    state: State<'_, AppState>,
    code: String,
) -> Result<ParseRulesView, String> {
    let code = CourierCode::new(&code);
    let workflows = write(&state, |parser, config| {
        forget_logos(parser, config, &code).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

/// The courier `code` taken out of the file with its rules.
#[tauri::command]
pub fn courier_delete(state: State<'_, AppState>, code: String) -> Result<ParseRulesView, String> {
    let code = CourierCode::new(&code);
    let workflows = write(&state, |parser, config| {
        delete_courier(parser, config, &code).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

#[cfg(test)]
mod tests;
