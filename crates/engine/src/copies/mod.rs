//! Step 5 of the workflow (02-read.md, duplicates.md): a batch's pages, in reading order, become
//! copies. A page with an Order ID and a label part — a tracking ID or a header image — starts a
//! copy; a page with neither continues the copy right before it, in the same input. Two copies
//! of one Order ID are a repeat, never one longer order.

mod courier;
mod fingerprint;
mod stop;

use jiff::civil::Date;

use crate::accounts::OrderAccount;
use crate::ids::{CourierCode, OrderId, TrackingId};
use crate::label::{
    Form, Sender, find_area, find_order_id, find_sender, find_ship_by, find_tracking_id,
    find_weight,
};
use crate::orders::{PageItem, UnseenLogo, UnseenTag};
use crate::record::{Area, CourierClue, CourierClueKind, Weight};
use crate::rules::{FilterFields, FilterLine};
use crate::slip::{SlipLine, read_slip};
use crate::text::PageText;
use crate::workflows::Workflows;

pub use self::fingerprint::page_fingerprint;
pub use self::stop::{CopiesStop, PageFault, PageProblem, page_list};

/// One appearance of an order's label: its first page and the continuation pages right after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy {
    pub order_id: OrderId,
    /// The input, by its place in the batch's reading order.
    pub input: usize,
    /// Its pages in the input, counted from 1.
    pub page_start: u16,
    pub page_end: u16,
    pub tracking_id: Option<TrackingId>,
    pub courier: Option<CourierCode>,
    pub courier_clue: CourierClue,
    pub ship_by_date: Option<Date>,
    pub pickup_code: Option<String>,
    /// The receiver's area its first page prints.
    pub area: Area,
    /// The weight its first page prints.
    pub weight: Weight,
    /// The item lines of every slip table of its pages, in page order.
    pub lines: Vec<SlipLine>,
    /// The `Qty Total` of its last slip that prints one.
    pub total_quantity: Option<i64>,
    /// One page fingerprint per page, in page order.
    pub fingerprints: Vec<u64>,
    /// The sender its first page prints with the `Pengirim` caption; none without the caption.
    pub sender: Option<Sender>,
    /// Its account and shop, once its label or the shop prompt names them.
    pub account: Option<OrderAccount>,
}

impl Copy {
    /// Whether the printed `Qty Total` differs from the sum of the copy's lines.
    pub fn total_differs(&self) -> Option<(i64, i64)> {
        let printed = self.total_quantity?;
        let sum: i64 = self.lines.iter().map(|line| line.quantity).sum();
        (printed != sum).then_some((printed, sum))
    }
}

/// The copies of a batch, and the header images the owner must be asked about.
#[derive(Clone, Debug, PartialEq)]
pub struct Copies {
    pub copies: Vec<Copy>,
    pub unseen_logos: Vec<UnseenLogo>,
    pub unseen_tags: Vec<UnseenTag>,
    pub pages: usize,
}

/// The tracking ID forms of the rules' classifiers.
fn forms(workflows: &Workflows) -> Vec<Form<'_>> {
    workflows
        .classifiers
        .iter()
        .filter_map(|c| c.tracking_id.as_ref().map(|form| form.form()))
        .collect()
}

/// The tracking ID, the courier and its clue of one label page, read as a batch reads them: for an
/// order saved before they could be read.
pub fn label_courier(
    workflows: &Workflows,
    page: &PageText,
    order_id: &OrderId,
) -> (Option<TrackingId>, Option<CourierCode>, CourierClue) {
    let tracking_id = find_tracking_id(&page.text, order_id, &forms(workflows));
    let (courier, clue) = courier::name_courier(workflows, page, tracking_id.as_ref());
    let tracking_id =
        tracking_id.or_else(|| courier::pickup_code(page).as_deref().map(TrackingId::new));
    (tracking_id, courier, clue)
}

/// Read a batch's pages into copies. `pages` come in reading order; `inputs` names each input.
/// A page that cannot be placed is noted and passed over, with the pages that continue it, so the
/// stop names every such page.
pub fn read_copies<P>(
    pages: P,
    inputs: &[&str],
    workflows: &Workflows,
) -> Result<Copies, CopiesStop>
where
    P: IntoIterator<Item = PageItem>,
{
    let forms = forms(workflows);
    let name = |input: usize| {
        inputs
            .get(input)
            .map_or_else(|| format!("file {input}"), |n| n.to_string())
    };
    let mut copies: Vec<Copy> = Vec::new();
    let mut unseen: Vec<UnseenLogo> = Vec::new();
    let mut unseen_tags: Vec<UnseenTag> = Vec::new();
    let mut no_slip: Vec<(usize, usize)> = Vec::new();
    let mut current: Option<usize> = None;
    let mut stop = CopiesStop::default();
    // The input whose pages without a label part continue a page that was not placed.
    let mut passing: Option<usize> = None;
    let mut pages_read = 0usize;
    for (input, index, page) in pages {
        pages_read += 1;
        let number = index as u16 + 1;
        if is_packing_list(&page) {
            stop.note(input, name(input), PageFault::PackingList, number);
            (current, passing) = (None, Some(input));
            continue;
        }
        let order_id = find_order_id(&page.text);
        let no_id = OrderId::new("");
        let tracking_id = find_tracking_id(&page.text, order_id.as_ref().unwrap_or(&no_id), &forms);
        let slip = read_slip(&page);
        let split_slip = current.map(|at| &copies[at]).is_some_and(|copy| {
            is_split_slip(copy, (input, &page), (&order_id, &tracking_id), &no_slip)
                && slip.is_some()
        });
        let has_label_part = (tracking_id.is_some() || !page.logos.is_empty()) && !split_slip;
        if has_label_part {
            let Some(order_id) = order_id else {
                stop.note(input, name(input), PageFault::NoOrderId, number);
                (current, passing) = (None, Some(input));
                continue;
            };
            passing = None;
            if slip.is_none() {
                no_slip.push((input, index));
            }
            let (courier, courier_clue) =
                courier::name_courier(workflows, &page, tracking_id.as_ref());
            // An instant label's header images are the buying channel's strips: its tag names
            // the courier, and a strip named as a courier would unname every such label.
            if tracking_id.is_some() || !crate::label::is_instant(&page.text) {
                note_unseen(&mut unseen, workflows, &page, &order_id);
            } else if courier_clue.kind != CourierClueKind::Tag
                && let Some(tag) = courier::instant_tag(&page)
            {
                note_unseen_tag(&mut unseen_tags, tag, &order_id);
            }
            let pickup_code = courier::pickup_code(&page);
            // An instant label prints no tracking ID: its pickup code is the one the courier uses.
            let tracking_id = tracking_id.or_else(|| pickup_code.as_deref().map(TrackingId::new));
            copies.push(Copy {
                order_id,
                input,
                page_start: number,
                page_end: number,
                tracking_id,
                courier,
                courier_clue,
                ship_by_date: find_ship_by(&page.text).map(|time| time.date()),
                pickup_code,
                area: find_area(&page),
                weight: find_weight(&page),
                lines: slip.as_ref().map(|s| s.lines.clone()).unwrap_or_default(),
                total_quantity: slip.as_ref().and_then(|s| s.qty_total),
                fingerprints: vec![page_fingerprint(&page)],
                sender: find_sender(&page),
                account: None,
            });
            current = Some(copies.len() - 1);
            continue;
        }
        let open = current.filter(|&at| copies[at].input == input);
        let Some(at) = open else {
            if passing != Some(input) {
                stop.note(input, name(input), PageFault::ContinuesNothing, number);
            }
            continue;
        };
        let copy = &mut copies[at];
        if let Some(order_id) = order_id
            && order_id != copy.order_id
        {
            let fault = PageFault::ContinuesAnother {
                order_id,
                copy_of: copy.order_id.clone(),
            };
            stop.note(input, name(input), fault, number);
            continue;
        }
        copy.page_end = number;
        copy.fingerprints.push(page_fingerprint(&page));
        if copy.ship_by_date.is_none() {
            copy.ship_by_date = find_ship_by(&page.text).map(|time| time.date());
        }
        if let Some(slip) = slip {
            let label_page = (copy.input, usize::from(copy.page_start) - 1);
            no_slip.retain(|&page| page != label_page);
            copy.lines.extend(slip.lines);
            if slip.qty_total.is_some() {
                copy.total_quantity = slip.qty_total;
            }
        }
    }
    for &(input, index) in &no_slip {
        stop.note(input, name(input), PageFault::NoSlip, index as u16 + 1);
    }
    stop.into_result(Copies {
        copies,
        unseen_logos: unseen,
        unseen_tags,
        pages: pages_read,
    })
}

/// A packing list is the shop's own page: it prints no tracking ID and no courier, and it must
/// never join a copy as a slip.
fn is_packing_list(page: &PageText) -> bool {
    page.text.contains("Packing List")
}

/// The slip half of a split label: a page right after a label page that had no slip, in the same
/// input, with the same Order ID, no header image and no tracking ID but the label's. It prints the
/// tracking ID beside the slip, so it would otherwise start a second copy of the order.
fn is_split_slip(
    copy: &Copy,
    (input, page): (usize, &crate::text::PageText),
    (order_id, tracking_id): (&Option<OrderId>, &Option<TrackingId>),
    no_slip: &[(usize, usize)],
) -> bool {
    let label_page = (copy.input, usize::from(copy.page_start) - 1);
    copy.input == input
        && copy.page_end == copy.page_start
        && no_slip.last() == Some(&label_page)
        && page.logos.is_empty()
        && order_id.as_ref() == Some(&copy.order_id)
        && (tracking_id.is_none() || *tracking_id == copy.tracking_id)
}

/// Count a header image no list knows, for the logo prompt.
fn note_unseen(
    unseen: &mut Vec<UnseenLogo>,
    workflows: &Workflows,
    page: &crate::text::PageText,
    order_id: &OrderId,
) {
    for image in &page.logos {
        let known = |hash: &String| {
            workflows.not_courier_logos.contains(hash)
                || workflows
                    .classifiers
                    .iter()
                    .any(|c| c.logos.contains(hash) || c.shapes.contains(hash))
        };
        if known(&image.hash) || image.appearance.as_ref().is_some_and(known) {
            continue;
        }
        match unseen.iter_mut().find(|entry| entry.hash == image.hash) {
            Some(entry) => {
                entry.pages += 1;
                if !entry.order_ids.contains(order_id) {
                    entry.order_ids.push(order_id.clone());
                }
            }
            None => unseen.push(UnseenLogo {
                hash: image.hash.clone(),
                appearance: image.appearance.clone(),
                pages: 1,
                order_ids: vec![order_id.clone()],
            }),
        }
    }
}

/// Count an instant tag no courier's `instant_tags` hold, for the logo prompt.
fn note_unseen_tag(unseen: &mut Vec<UnseenTag>, tag: String, order_id: &OrderId) {
    match unseen.iter_mut().find(|entry| entry.tag == tag) {
        Some(entry) => {
            entry.pages += 1;
            if !entry.order_ids.contains(order_id) {
                entry.order_ids.push(order_id.clone());
            }
        }
        None => unseen.push(UnseenTag {
            tag,
            pages: 1,
            order_ids: vec![order_id.clone()],
        }),
    }
}

impl FilterFields for Copy {
    fn lines(&self) -> Vec<FilterLine<'_>> {
        self.lines
            .iter()
            .map(|line| FilterLine {
                name: &line.name,
                variation: &line.variation,
                seller_sku: &line.seller_sku,
                quantity: line.quantity,
            })
            .collect()
    }

    fn courier(&self) -> &str {
        self.courier.as_ref().map_or("", CourierCode::as_str)
    }

    fn order_id(&self) -> &str {
        self.order_id.as_str()
    }

    fn tracking_id(&self) -> &str {
        self.tracking_id.as_ref().map_or("", TrackingId::as_str)
    }

    fn ship_by(&self) -> Option<Date> {
        self.ship_by_date
    }

    fn account(&self) -> &str {
        self.account.as_ref().map_or("", |found| &found.account)
    }

    fn shop(&self) -> &str {
        self.account
            .as_ref()
            .and_then(|found| found.shop.as_deref())
            .unwrap_or_default()
    }

    fn address(&self) -> String {
        self.area.joined()
    }
}
