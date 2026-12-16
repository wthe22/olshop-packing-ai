//! The Parse rules page (parse-rules.md): every part of the data folder's `parser.toml` as the page
//! shows it, and its lists and the images that are not couriers written there, under the data
//! folder's lock. The couriers' own edits are in `couriers.rs`, the label profiles' in
//! `profiles.rs`.

use packing_engine::workflows::{
    IdRuleEdit, ListEdit, ShipByEdit, Workflows, forget_not_couriers, write_list,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::couriers::CourierView;
use super::profiles::ProfileView;
use crate::{AppState, settings};

/// Every part of `parser.toml`, as the Parse rules page shows it.
#[derive(Debug, Serialize)]
pub struct ParseRulesView {
    pub(crate) couriers: Vec<CourierView>,
    pub(crate) profiles: Vec<ProfileView>,
    /// How many images were answered *Not a courier*.
    pub(crate) not_couriers: usize,
    /// How the Order ID is read, in order.
    pub(crate) order_ids: Vec<IdRuleView>,
    pub(crate) ship_by: Vec<ShipByView>,
    pub(crate) packing_list: Vec<String>,
}

/// An ID rule as written: an empty caption reads the ID anywhere. `origin`: its place in the list
/// as read, which a row sent back keeps; none for a new row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdRuleView {
    #[serde(default)]
    pub(crate) origin: Option<usize>,
    pub(crate) caption: String,
    pub(crate) pattern: String,
    #[serde(default)]
    pub(crate) description: String,
}

/// A ship-by rule as written: the caption and the strptime format of the date after it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipByView {
    #[serde(default)]
    pub(crate) origin: Option<usize>,
    pub(crate) caption: String,
    pub(crate) format: String,
    #[serde(default)]
    pub(crate) description: String,
}

impl IdRuleView {
    pub(crate) fn all(rules: &[packing_engine::workflows::IdRule]) -> Vec<Self> {
        (rules.iter().enumerate())
            .map(|(at, rule)| IdRuleView {
                origin: Some(at),
                caption: (rule.caption.as_ref()).map_or_else(String::new, |c| c.words.clone()),
                pattern: rule.form.source.clone(),
                description: rule.description.clone(),
            })
            .collect()
    }
}

impl ParseRulesView {
    pub(crate) fn of(workflows: &Workflows) -> Self {
        ParseRulesView {
            couriers: CourierView::all(workflows),
            profiles: ProfileView::all(workflows),
            not_couriers: workflows.not_courier_logos.len(),
            order_ids: IdRuleView::all(&workflows.order_ids),
            ship_by: (workflows.ship_by.iter().enumerate())
                .map(|(at, by)| ShipByView {
                    origin: Some(at),
                    caption: by.caption.words.clone(),
                    format: by.format.source.clone(),
                    description: by.description.clone(),
                })
                .collect(),
            packing_list: workflows.packing_list_text.clone(),
        }
    }
}

/// A list as a list form sends it, whole.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", content = "entries", rename_all = "snake_case")]
pub enum ListEditView {
    OrderId(Vec<IdRuleView>),
    ShipBy(Vec<ShipByView>),
    PackingList(Vec<String>),
}

impl From<IdRuleView> for IdRuleEdit {
    fn from(rule: IdRuleView) -> Self {
        IdRuleEdit {
            origin: rule.origin,
            caption: rule.caption,
            pattern: rule.pattern,
            description: rule.description,
        }
    }
}

impl From<ListEditView> for ListEdit {
    fn from(edit: ListEditView) -> Self {
        match edit {
            ListEditView::OrderId(rules) => {
                ListEdit::OrderId(rules.into_iter().map(IdRuleEdit::from).collect())
            }
            ListEditView::ShipBy(rules) => ListEdit::ShipBy(
                (rules.into_iter())
                    .map(|rule| ShipByEdit {
                        origin: rule.origin,
                        caption: rule.caption,
                        format: rule.format,
                        description: rule.description,
                    })
                    .collect(),
            ),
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
