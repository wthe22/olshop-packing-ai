//! *Try disabled profiles* on the read's questions (new-batch.md): the label profiles that are off, each
//! tried alone on the label pages of the orders a question asks about, as if it were on. A profile
//! that fits is used for those orders in this batch only, or switched on in `parser.toml`, after
//! which the draft is read again.

use packing_batch::Draft;
use packing_engine::copies::{Copy, DisabledFit, PageAt, disabled_fits};
use packing_engine::ids::{CourierCode, TrackingId};
use packing_engine::workflows::{Workflows, courier_name, enable_profile};
use serde::{Deserialize, Serialize};

use crate::settings;
use crate::{AppState, OpenDraft};

use super::questions::{kept, page_text, read_again};
use super::views::ReadResult;

/// The orders a question asks about: those whose label carries an unseen logo, or those listed.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Asked {
    Logo { hash: String },
    Orders { order_ids: Vec<String> },
}

/// A profile that is off which names some of the asked orders.
#[derive(Debug, Serialize)]
pub struct DisabledFitView {
    courier: String,
    courier_name: String,
    name: String,
    /// How many of the asked orders it names, and how many were asked.
    orders: usize,
    asked: usize,
    /// The tracking ID it reads on the one order asked, where that order has none.
    tracking_id: Option<String>,
}

/// What a profile gives one asked order: its courier where the order has none, and the tracking
/// ID it reads where the order has none.
struct Gives {
    at: PageAt,
    courier: Option<CourierCode>,
    tracking_id: Option<TrackingId>,
}

/// The kept orders the question asks about that lack a courier or a tracking ID.
fn asked_copies<'a>(draft: &'a Draft, asked: &Asked) -> Vec<&'a Copy> {
    let carries = |copy: &Copy, hash: &str| {
        page_text(draft, copy.first_page())
            .is_some_and(|page| page.logos.iter().any(|logo| logo.hash == hash))
    };
    kept(draft)
        .filter(|copy| copy.courier.is_none() || copy.tracking_id.is_none())
        .filter(|copy| match asked {
            Asked::Logo { hash } => carries(copy, hash),
            Asked::Orders { order_ids } => order_ids.iter().any(|id| id == copy.order_id.as_str()),
        })
        .collect()
}

/// What `fit` gives `copy`: none when it gives nothing the order lacks.
fn gives(copy: &Copy, fit: DisabledFit) -> Option<Gives> {
    let courier = copy.courier.is_none().then_some(fit.courier.clone());
    let same = courier.is_some() || copy.courier.as_ref() == Some(&fit.courier);
    let tracking_id = fit
        .tracking_id
        .filter(|_| same && copy.tracking_id.is_none());
    (courier.is_some() || tracking_id.is_some()).then_some(Gives {
        at: copy.first_page(),
        courier,
        tracking_id,
    })
}

/// Each profile that is off and fits, in file order, with what it gives each asked order it fits.
fn fits_of(
    draft: &Draft,
    workflows: &Workflows,
    copies: &[&Copy],
) -> Vec<((CourierCode, String), Vec<Gives>)> {
    let mut found: Vec<((CourierCode, String), Vec<Gives>)> = Vec::new();
    for copy in copies {
        let Some(page) = page_text(draft, copy.first_page()) else {
            continue;
        };
        let given = copy.tracking_id.as_ref().filter(|_| copy.given.tracking_id);
        for fit in disabled_fits(workflows, page, &copy.order_ids(), given) {
            let key = (fit.courier.clone(), fit.name.clone());
            let Some(what) = gives(copy, fit) else {
                continue;
            };
            match found.iter_mut().find(|(known, _)| *known == key) {
                Some((_, list)) => list.push(what),
                None => found.push((key, vec![what])),
            }
        }
    }
    found
}

/// *Try disabled profiles*: the profiles that are off which fit the asked orders.
pub(super) fn try_disabled(
    state: &AppState,
    asked: &Asked,
) -> Result<Vec<DisabledFitView>, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        let copies = asked_copies(&open.draft, asked);
        let found = fits_of(&open.draft, &workflows, &copies);
        Ok((found.into_iter())
            .map(|((courier, name), list)| DisabledFitView {
                courier_name: courier_name(&workflows.couriers, courier.as_str()).to_string(),
                courier: courier.as_str().to_string(),
                name,
                orders: list.len(),
                asked: copies.len(),
                tracking_id: match (copies.len(), list.first()) {
                    (1, Some(one)) => one.tracking_id.as_ref().map(ToString::to_string),
                    _ => None,
                },
            })
            .collect())
    })
}

/// *Use*: what the profile `name` of `courier` gives the asked orders, for this batch only; an
/// unseen logo asked about is passed over, as *I don't know* does.
pub(super) fn use_disabled(
    state: &AppState,
    asked: &Asked,
    courier: &str,
    name: &str,
) -> Result<ReadResult, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    let key = (CourierCode::new(courier), name.to_string());
    state.with_draft(|open| {
        let copies = asked_copies(&open.draft, asked);
        let found = fits_of(&open.draft, &workflows, &copies);
        let Some((_, list)) = found.into_iter().find(|(known, _)| *known == key) else {
            return Err(format!(
                "The label profile \"{name}\" matches none of these orders."
            ));
        };
        give(open, list);
        if let Asked::Logo { hash } = asked {
            open.skipped_logos.push(hash.clone());
        }
        read_again(state, open, &workflows)
    })
}

fn give(open: &mut OpenDraft, list: Vec<Gives>) {
    for what in list {
        if let Some(courier) = what.courier {
            open.draft.given.couriers.insert(what.at, courier);
        }
        if let Some(id) = what.tracking_id {
            open.draft.given.tracking_ids.insert(what.at, id);
        }
    }
}

/// *Enable*: the profile `name` of `courier` switched on in `parser.toml`, and the draft read again
/// with it.
pub(super) fn enable(state: &AppState, courier: &str, name: &str) -> Result<ReadResult, String> {
    let program = state.program();
    let code = CourierCode::new(courier);
    let workflows = state.write_data(|_, _| {
        settings::change_parser(program, |parser, config| {
            enable_profile(parser, config, &code, name).map_err(|error| error.to_string())
        })
    })?;
    state.with_draft(|open| read_again(state, open, &workflows))
}
