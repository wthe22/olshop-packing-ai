//! The label profiles of `parser.toml` (parse-rules.md): added, changed (a logo left out is
//! forgotten), switched off and deleted on the Parse rules page, and a logo moved to another
//! profile or to the images that are not couriers, under the data folder's lock. A batch already read
//! keeps the rules it was read with until it is read again; the next read uses the change.

use packing_engine::ids::CourierCode;
use packing_engine::orders::LogoAnswer;
use packing_engine::workflows::{
    Logo, LogoEdit, LogoIs, ProfileEdit, TrackingEdit, Workflows, add_profile, change_profile,
    delete_profile, move_logo,
};
use serde::{Deserialize, Serialize};
use tauri::State;

use super::parse_rules::{IdRuleView, ParseRulesView, write};
use crate::AppState;

/// One label profile as the Parse rules page shows it and its form sends it back.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileView {
    pub(crate) name: String,
    pub(crate) courier_code: String,
    /// False: read as if it were not written.
    pub(crate) enabled: bool,
    pub(crate) logos: Vec<LogoView>,
    pub(crate) tracking_ids: Vec<IdRuleView>,
    pub(crate) keywords: Vec<String>,
}

/// A logo of a profile, or an image that is not a courier: its hash and the owner's description.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogoView {
    pub(crate) hash: String,
    pub(crate) description: String,
}

impl LogoView {
    pub(crate) fn all(logos: &[Logo]) -> Vec<Self> {
        (logos.iter())
            .map(|logo| LogoView {
                hash: logo.hash.clone(),
                description: logo.description.clone(),
            })
            .collect()
    }
}

impl From<LogoView> for LogoEdit {
    fn from(view: LogoView) -> Self {
        LogoEdit {
            hash: view.hash,
            description: view.description,
        }
    }
}

impl ProfileView {
    /// The profiles of `workflows`, in file order.
    pub(crate) fn all(workflows: &Workflows) -> Vec<Self> {
        (workflows.profiles.iter())
            .map(|profile| ProfileView {
                name: profile.name.clone(),
                courier_code: profile.courier.as_str().to_string(),
                enabled: profile.enabled,
                logos: LogoView::all(&profile.logos),
                tracking_ids: IdRuleView::all(&profile.tracking_ids),
                keywords: profile.keywords.clone(),
            })
            .collect()
    }
}

impl From<ProfileView> for ProfileEdit {
    fn from(view: ProfileView) -> Self {
        ProfileEdit {
            name: view.name,
            courier: CourierCode::new(&view.courier_code),
            logos: view.logos.into_iter().map(LogoEdit::from).collect(),
            tracking_ids: (view.tracking_ids.into_iter())
                .map(|rule| TrackingEdit {
                    origin: rule.origin,
                    caption: rule.caption,
                    pattern: rule.pattern,
                    description: rule.description,
                })
                .collect(),
            keywords: view.keywords,
            enabled: view.enabled,
        }
    }
}

/// Write `parser.toml` as `edit` makes it and return the page as written.
fn written(
    state: &AppState,
    edit: impl FnOnce(&str, &str) -> Result<(String, Workflows), String>,
) -> Result<ParseRulesView, String> {
    Ok(ParseRulesView::of(&write(state, edit)?))
}

pub(crate) fn add(state: &AppState, edit: ProfileView) -> Result<ParseRulesView, String> {
    let edit = ProfileEdit::from(edit);
    written(state, |parser, config| {
        add_profile(parser, config, &edit).map_err(|error| error.to_string())
    })
}

pub(crate) fn change(
    state: &AppState,
    courier: &str,
    name: &str,
    edit: ProfileView,
) -> Result<ParseRulesView, String> {
    let edit = ProfileEdit::from(edit);
    written(state, |parser, config| {
        change_profile(parser, config, &CourierCode::new(courier), name, &edit)
            .map_err(|error| error.to_string())
    })
}

pub(crate) fn move_to(
    state: &AppState,
    hash: &str,
    to: LogoAnswer,
) -> Result<ParseRulesView, String> {
    let to = match to {
        LogoAnswer::Profile { courier, name } => LogoIs::Profile {
            courier: CourierCode::new(&courier),
            name,
        },
        LogoAnswer::NotCourier => LogoIs::NotCourier,
        LogoAnswer::Skip => return Err("A logo moves to a profile or to Not couriers.".into()),
    };
    written(state, |parser, config| {
        move_logo(parser, config, hash, &to).map_err(|error| error.to_string())
    })
}

pub(crate) fn delete(
    state: &AppState,
    courier: &str,
    name: &str,
) -> Result<ParseRulesView, String> {
    written(state, |parser, config| {
        delete_profile(parser, config, &CourierCode::new(courier), name)
            .map_err(|error| error.to_string())
    })
}

/// A profile added after the others.
#[tauri::command(async)]
pub fn profile_add(
    state: State<'_, AppState>,
    edit: ProfileView,
) -> Result<ParseRulesView, String> {
    add(&state, edit)
}

/// The profile `name` of the courier with the code `courier`, as its form leaves it.
#[tauri::command(async)]
pub fn profile_change(
    state: State<'_, AppState>,
    courier: String,
    name: String,
    edit: ProfileView,
) -> Result<ParseRulesView, String> {
    change(&state, &courier, &name, edit)
}

/// The logo `hash` moved, with its note, to the profile or the images that are not couriers `to`
/// names (the logo question's answers).
#[tauri::command(async)]
pub fn logo_move(
    state: State<'_, AppState>,
    hash: String,
    to: LogoAnswer,
) -> Result<ParseRulesView, String> {
    move_to(&state, &hash, to)
}

/// The profile `name` of the courier with the code `courier` taken out of the file; its courier
/// stays.
#[tauri::command(async)]
pub fn profile_delete(
    state: State<'_, AppState>,
    courier: String,
    name: String,
) -> Result<ParseRulesView, String> {
    delete(&state, &courier, &name)
}

#[cfg(test)]
mod tests;
