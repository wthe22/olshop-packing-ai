//! The couriers of `parser.toml` (parse-rules.md, new-batch.md): made by the logo prompt's *New
//! courier*, with a label profile named Default, and the Parse rules page's **New courier**, alone;
//! renamed and deleted there, and a tracking-ID pattern set by a read's question, under the data folder's lock.
//! A batch already read keeps the couriers it was read with until it is read again; the next read
//! uses the change.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    NewCourier, Workflows, add_courier, delete_courier, rename_courier, rule_picking,
    set_tracking_form,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::batch::questions::{not_after, order_pages, reads_tracking_id};
use super::parse_rules::{ParseRulesView, write};
use crate::AppState;

/// One courier as the Parse rules page, the sort rules and the questions show it.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CourierView {
    code: String,
    name: String,
    /// The sort rule that picks it, so it cannot be deleted; none when no rule does.
    picked_by: Option<String>,
}

impl CourierView {
    /// The couriers of `workflows`, in file order.
    pub(crate) fn all(workflows: &Workflows) -> Vec<Self> {
        (workflows.couriers.iter())
            .map(|courier| CourierView {
                code: courier.code.as_str().to_string(),
                name: courier.name.clone(),
                picked_by: rule_picking(workflows, &courier.code).map(str::to_string),
            })
            .collect()
    }
}

/// A new courier as *New courier* sends it: its ID, its name and the pattern its tracking ID fits,
/// none from the Parse rules page.
#[derive(Debug, Deserialize)]
pub struct NewCourierView {
    code: String,
    name: String,
    tracking_id: Option<String>,
}

impl From<NewCourierView> for NewCourier {
    fn from(edit: NewCourierView) -> Self {
        NewCourier {
            code: CourierCode::new(edit.code),
            name: edit.name,
            tracking_id: edit.tracking_id,
        }
    }
}

pub(crate) fn add(state: &AppState, edit: &NewCourier) -> Result<ParseRulesView, String> {
    let workflows = write(state, |parser, config| {
        add_courier(parser, config, edit).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

pub(crate) fn rename(state: &AppState, code: &str, name: &str) -> Result<ParseRulesView, String> {
    let workflows = write(state, |parser, config| {
        rename_courier(parser, config, &CourierCode::new(code), name)
            .map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

pub(crate) fn delete(state: &AppState, code: &str) -> Result<ParseRulesView, String> {
    let workflows = write(state, |parser, config| {
        delete_courier(parser, config, &CourierCode::new(code)).map_err(|error| error.to_string())
    })?;
    Ok(ParseRulesView::of(&workflows))
}

/// A read's tracking-ID question: the courier's first label profile that is on reads its tracking
/// ID by `tracking_id` after `caption`, anywhere when it is empty. With a caption, it must read a
/// tracking ID on the label of the order `order_id`, the one asked about.
pub(crate) fn set_form(
    state: &AppState,
    code: &CourierCode,
    caption: &str,
    tracking_id: &str,
    order_id: &str,
) -> Result<ParseRulesView, String> {
    let pages = match caption.trim().is_empty() {
        true => Vec::new(),
        false => order_pages(state, order_id)?,
    };
    let workflows = write(state, |parser, config| {
        let (written, workflows) = set_tracking_form(parser, config, code, caption, tracking_id)
            .map_err(|error| error.to_string())?;
        if !pages.is_empty() && !reads_tracking_id(pages.clone(), &workflows) {
            return Err(not_after(caption, &pages));
        }
        Ok((written, workflows))
    })?;
    Ok(ParseRulesView::of(&workflows))
}

/// A courier added after the others under the ID it is given, with a label profile named Default
/// when a tracking ID's pattern comes with it.
#[tauri::command(async)]
pub fn courier_add(
    state: State<'_, AppState>,
    edit: NewCourierView,
) -> Result<ParseRulesView, String> {
    add(&state, &edit.into())
}

/// The courier `code` given another name; its code stays, so saved orders and sort rules keep it.
#[tauri::command(async)]
pub fn courier_rename(
    state: State<'_, AppState>,
    code: String,
    name: String,
) -> Result<ParseRulesView, String> {
    rename(&state, &code, &name)
}

/// A read's tracking-ID question: the courier `code` given a pattern, read after `caption` (anywhere
/// when it is empty).
#[tauri::command(async)]
pub fn courier_form(
    state: State<'_, AppState>,
    code: String,
    caption: String,
    tracking_id: String,
    order_id: String,
) -> Result<ParseRulesView, String> {
    let code = CourierCode::new(&code);
    set_form(&state, &code, &caption, &tracking_id, &order_id)
}

/// The courier `code` taken out of the file with its label profiles.
#[tauri::command(async)]
pub fn courier_delete(state: State<'_, AppState>, code: String) -> Result<ParseRulesView, String> {
    delete(&state, &code)
}

#[cfg(test)]
mod tests;
