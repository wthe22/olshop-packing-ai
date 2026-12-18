//! The questions New batch asks after the logos, before the shops: a page that names no
//! Order ID, an order whose tracking ID was not read, and the orders whose courier the clues do not
//! name. An answer gives a value for this batch only, or writes a form into `parser.toml`; the draft
//! is then read again. A value typed is not remembered: a read of the same files asks again. A skip
//! is the screen's own, and nothing is sent for it.

use std::collections::BTreeMap;

use packing_batch::Draft;
use packing_engine::copies::{Copy, Given, PageAt, PageLeftOut, courier_doubt, read_copies};
use packing_engine::ids::{CourierCode, OrderId, TrackingId};
use packing_engine::label::{Caption, find_order_id, guess_order_id, guess_tracking_id};
use packing_engine::orders::PageItem;
use packing_engine::text::PageText;
use packing_engine::workflows::{
    Workflows, add_order_id_form, courier_name, tracking_form_profile,
};
use serde::Serialize;

use crate::settings;
use crate::{AppState, OpenDraft};

use super::logo::{draw_new_pictures, page_picture};
use super::read::read_result;
use super::views::ReadResult;

#[derive(Serialize)]
pub struct QuestionsView {
    order_ids: Vec<OrderIdQuestion>,
    tracking_ids: Vec<TrackingIdQuestion>,
    couriers: Vec<CourierQuestion>,
}

/// A page of an input, as the screen sends it back: the input's place in reading order, the page
/// counted from 1.
#[derive(Clone, Copy, Debug, serde::Deserialize, Serialize)]
pub struct PageView {
    input: usize,
    page: u16,
}

impl From<PageAt> for PageView {
    fn from(at: PageAt) -> Self {
        Self {
            input: at.input,
            page: at.page,
        }
    }
}

impl From<PageView> for PageAt {
    fn from(view: PageView) -> Self {
        Self {
            input: view.input,
            page: view.page,
        }
    }
}

/// A run of pages that names no Order ID, asked about at its first page.
#[derive(Serialize)]
pub struct OrderIdQuestion {
    at: PageView,
    file: String,
    /// The last page of the run.
    last: u16,
    /// The token of the page most like an Order ID, for a form.
    guess: Option<String>,
}

#[derive(Serialize)]
pub struct TrackingIdQuestion {
    order_id: String,
    at: PageView,
    file: String,
    /// The courier the label names (the order's, else the one its logo says), for a form of its own;
    /// none when none is named.
    courier: Option<CourierRef>,
    /// The token of the page most like a tracking ID.
    guess: Option<String>,
}

#[derive(Serialize)]
pub struct CourierRef {
    code: String,
    name: String,
    /// Its tracking-ID form as written; none when it has none.
    form: Option<String>,
    /// The label profile the form is saved in, and whether the form makes it.
    profile: String,
    new_profile: bool,
}

/// The orders whose clues say the same and name no courier.
#[derive(Serialize)]
pub struct CourierQuestion {
    /// What the screen keeps a skip by.
    key: String,
    /// The couriers the header images name (two when they disagree), and those whose tracking-ID
    /// form the ID fits.
    logos: Vec<String>,
    forms: Vec<String>,
    order_ids: Vec<String>,
    /// The first order's label page.
    at: PageView,
    file: String,
    /// The first order's tracking ID, for a new courier's form.
    tracking_id: Option<String>,
}

/// What is still to ask about in the draft; the logos of `skipped` are passed over for this batch.
pub(super) fn questions(draft: &Draft, workflows: &Workflows, skipped: &[String]) -> QuestionsView {
    QuestionsView {
        order_ids: order_id_questions(draft),
        tracking_ids: tracking_id_questions(draft, workflows),
        couriers: courier_questions(draft, workflows, skipped),
    }
}

/// Whether the copy's label carries a header image the rules do not know, other than those passed
/// over for this batch.
pub(super) fn carries_unseen_logo(draft: &Draft, copy: &Copy, skipped: &[String]) -> bool {
    let Some(page) = page_text(draft, copy.first_page()) else {
        return false;
    };
    page.logos.iter().any(|logo| {
        !skipped.contains(&logo.hash)
            && (draft.unseen_logos.iter()).any(|unseen| unseen.hash == logo.hash)
    })
}

fn file_name(draft: &Draft, input: usize) -> String {
    draft
        .files
        .get(input)
        .map_or_else(String::new, |file| file.filename.clone())
}

/// The text of the page `at`.
pub(super) fn page_text(draft: &Draft, at: PageAt) -> Option<&PageText> {
    let index = usize::from(at.page.saturating_sub(1));
    draft
        .pages
        .iter()
        .find(|(input, page, _)| *input == at.input && *page == index)
        .map(|(_, _, text)| text)
}

fn order_id_questions(draft: &Draft) -> Vec<OrderIdQuestion> {
    let mut asked: Vec<OrderIdQuestion> = Vec::new();
    for left in &draft.left_out_pages {
        if left.reason != PageLeftOut::NoOrderId {
            continue;
        }
        if let Some(last) = asked.last_mut()
            && last.at.input == left.at.input
            && last.last + 1 == left.at.page
        {
            last.last = left.at.page;
            continue;
        }
        let guess = page_text(draft, left.at).and_then(|page| {
            let tracking_id = guess_tracking_id(page, None).map(TrackingId::new);
            guess_order_id(page, tracking_id.as_ref())
        });
        asked.push(OrderIdQuestion {
            at: left.at.into(),
            file: file_name(draft, left.at.input),
            last: left.at.page,
            guess,
        });
    }
    asked
}

pub(super) fn kept(draft: &Draft) -> impl Iterator<Item = &Copy> {
    draft.orders.kept.iter().map(|&at| &draft.copies[at])
}

fn tracking_id_questions(draft: &Draft, workflows: &Workflows) -> Vec<TrackingIdQuestion> {
    kept(draft)
        .filter(|copy| copy.tracking_id.is_none())
        .map(|copy| {
            // The order's courier, else the one its logo says: an ID that fits no form names none,
            // and the form to put right is that courier's. Two logos that disagree name none.
            let named = copy.courier.clone().or_else(|| {
                let page = page_text(draft, copy.first_page())?;
                match courier_doubt(workflows, page, &TrackingId::new(""))
                    .logos
                    .as_slice()
                {
                    [one] => Some(one.clone()),
                    _ => None,
                }
            });
            let courier = named.as_ref().and_then(|code| {
                let courier = workflows.courier(code)?;
                // The pattern the question sets: the first read anywhere of the courier's first
                // profile that is on.
                let form = (workflows.profiles_on())
                    .find(|profile| &profile.courier == code)
                    .and_then(|profile| profile.tracking_ids.iter().find(|r| r.caption.is_none()))
                    .map(|rule| rule.form.source.clone());
                let (profile, new_profile) = tracking_form_profile(workflows, code);
                Some(CourierRef {
                    code: code.as_str().to_string(),
                    name: courier.name.clone(),
                    form,
                    profile,
                    new_profile,
                })
            });
            TrackingIdQuestion {
                order_id: copy.order_id.to_string(),
                at: copy.first_page().into(),
                file: file_name(draft, copy.input),
                courier,
                guess: page_text(draft, copy.first_page())
                    .and_then(|page| guess_tracking_id(page, Some(&copy.order_id))),
            }
        })
        .collect()
}

/// The kept orders with no courier, grouped by what their clues say; an order whose label carries a
/// logo the rules do not know is the logo question's.
fn courier_questions(
    draft: &Draft,
    workflows: &Workflows,
    skipped: &[String],
) -> Vec<CourierQuestion> {
    let name = |code: &CourierCode| courier_name(&workflows.couriers, code.as_str()).to_string();
    let mut groups: BTreeMap<String, CourierQuestion> = BTreeMap::new();
    for copy in kept(draft).filter(|copy| copy.courier.is_none()) {
        let Some(page) = page_text(draft, copy.first_page()) else {
            continue;
        };
        if carries_unseen_logo(draft, copy, skipped) {
            continue;
        }
        // With no tracking ID no form is fitted: an empty ID fits none.
        let none = TrackingId::new("");
        let doubt = courier_doubt(workflows, page, copy.tracking_id.as_ref().unwrap_or(&none));
        let logos: Vec<String> = doubt.logos.iter().map(name).collect();
        let forms: Vec<String> = doubt.forms.iter().map(name).collect();
        let key = format!("{}|{}", logos.join(","), forms.join(","));
        groups
            .entry(key.clone())
            .or_insert_with(|| CourierQuestion {
                key,
                logos,
                forms,
                order_ids: Vec::new(),
                at: copy.first_page().into(),
                file: file_name(draft, copy.input),
                tracking_id: copy.tracking_id.as_ref().map(ToString::to_string),
            })
            .order_ids
            .push(copy.order_id.to_string());
    }
    let mut asked: Vec<CourierQuestion> = groups.into_values().collect();
    asked.sort_by_key(|question| (question.at.input, question.at.page));
    asked
}

/// An ID as typed: trimmed, letters, digits and dashes only.
fn typed(value: &str, what: &str) -> Result<String, String> {
    let id = value.trim();
    if id.is_empty() {
        return Err(format!("Type the {what}."));
    }
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("A {what} holds only letters, digits and -."));
    }
    Ok(id.to_string())
}

/// The draft read again with `workflows`, and the read as it now is.
pub(super) fn read_again(
    state: &AppState,
    open: &mut OpenDraft,
    workflows: &Workflows,
) -> Result<ReadResult, String> {
    open.draft
        .reclassify(workflows)
        .map_err(|error| error.to_string())?;
    draw_new_pictures(state, open);
    open.apply_plan();
    state.with_data(|data| {
        let day = data.open_day(open.date)?;
        Ok(read_result(open, day.files.day(), workflows))
    })
}

/// The draft read again with the rules as they now are: after a courier's form was changed.
pub(super) fn read_with_rules(state: &AppState) -> Result<ReadResult, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| read_again(state, open, &workflows))
}

/// The Order ID of the page `at`, typed: for this batch only.
pub(super) fn give_order_id(
    state: &AppState,
    at: PageView,
    order_id: &str,
) -> Result<ReadResult, String> {
    let order_id = OrderId::new(typed(order_id, "Order ID")?);
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        open.draft.given.order_ids.insert(at.into(), order_id);
        read_again(state, open, &workflows)
    })
}

/// What **Save** says when a form read after `caption` reads no ID on the label of `pages`, the one
/// it was made on: the words are not printed there, or no ID of the form follows them. Nothing is
/// written.
pub(crate) fn not_after(caption: &str, pages: &[PageItem]) -> String {
    let words = caption.trim();
    let caption = Caption::new(words);
    match pages.iter().any(|(_, _, page)| caption.on(page)) {
        true => format!("No ID of this form comes right after \"{words}\" on this label."),
        false => format!("\"{words}\" is not printed on this label."),
    }
}

/// An Order ID form read after `caption` (anywhere when it is empty), written into `parser.toml`.
/// With a caption, it must read an Order ID on the page `at` it was made on.
pub(super) fn add_order_form(
    state: &AppState,
    at: PageView,
    caption: &str,
    form: &str,
) -> Result<ReadResult, String> {
    let program = state.program();
    let pages = state.with_draft(|open| Ok(pages_of(&open.draft, at.into(), at.into())))?;
    let workflows = state.write_data(|_, _| {
        settings::change_parser(program, |parser, config| {
            let (written, workflows) = add_order_id_form(parser, config, caption, form)
                .map_err(|error| error.to_string())?;
            let rules = workflows.order_id_rules();
            let reads = |(_, _, page): &PageItem| find_order_id(page, &rules).is_some();
            if !caption.trim().is_empty() && !pages.iter().any(reads) {
                return Err(not_after(caption, &pages));
            }
            Ok((written, workflows))
        })
    })?;
    state.with_draft(|open| read_again(state, open, &workflows))
}

/// The pages of the draft from `first` to `last`, of one input, as the read reads them.
fn pages_of(draft: &Draft, first: PageAt, last: PageAt) -> Vec<PageItem> {
    let within =
        |page: usize| (usize::from(first.page)..=usize::from(last.page)).contains(&(page + 1));
    (draft.pages.iter())
        .filter(|(input, page, _)| *input == first.input && within(*page))
        .cloned()
        .collect()
}

/// The pages of the kept order `order_id` of the open draft, none when it holds no such order.
pub(crate) fn order_pages(state: &AppState, order_id: &str) -> Result<Vec<PageItem>, String> {
    state.with_draft(|open| {
        let copy = kept(&open.draft).find(|copy| copy.order_id.as_str() == order_id);
        Ok(copy.map_or_else(Vec::new, |copy| {
            let at = |page| PageAt {
                input: copy.input,
                page,
            };
            pages_of(&open.draft, at(copy.page_start), at(copy.page_end))
        }))
    })
}

/// Whether `workflows` read a tracking ID on the label of `pages`, one order's.
pub(crate) fn reads_tracking_id(pages: Vec<PageItem>, workflows: &Workflows) -> bool {
    let read = read_copies(pages, workflows, &Given::default());
    read.copies
        .first()
        .is_some_and(|copy| copy.tracking_id.is_some())
}

/// The tracking ID of the order `order_id`, typed: for this batch only.
pub(super) fn give_tracking_id(
    state: &AppState,
    order_id: &str,
    tracking_id: &str,
) -> Result<ReadResult, String> {
    let tracking_id = TrackingId::new(typed(tracking_id, "tracking ID")?);
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open| {
        let at = kept(&open.draft)
            .find(|copy| copy.order_id.as_str() == order_id)
            .map(Copy::first_page)
            .ok_or_else(|| format!("Order {order_id} is not in this batch."))?;
        open.draft.given.tracking_ids.insert(at, tracking_id);
        read_again(state, open, &workflows)
    })
}

/// The courier named `courier` for the orders `order_ids`: for this batch only.
pub(super) fn give_courier(
    state: &AppState,
    order_ids: &[String],
    courier: &str,
) -> Result<ReadResult, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    let code = (workflows.couriers.iter())
        .find(|known| known.name == courier)
        .map(|known| known.code.clone())
        .ok_or_else(|| format!("There is no courier \"{courier}\"."))?;
    state.with_draft(|open| {
        let pages: Vec<PageAt> = kept(&open.draft)
            .filter(|copy| order_ids.iter().any(|id| id == copy.order_id.as_str()))
            .map(Copy::first_page)
            .collect();
        for at in pages {
            open.draft.given.couriers.insert(at, code.clone());
        }
        read_again(state, open, &workflows)
    })
}

/// The label page `at` drawn whole, for a question; none when it cannot be drawn.
pub(super) fn question_page(state: &AppState, at: PageView) -> Result<Option<String>, String> {
    let path = state
        .with_draft(|open| Ok(open.draft.files.get(at.input).map(|file| file.path.clone())))?;
    let Some(path) = path else {
        return Ok(None);
    };
    let index = usize::from(at.page.saturating_sub(1));
    state.with_worker(|worker| page_picture(worker, path, index, None))
}
