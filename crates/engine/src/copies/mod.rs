//! Step 5 of the workflow (02-read.md, duplicates.md): a batch's pages, in reading order, become
//! copies. A page with an Order ID and a label part — a tracking ID, a header image, the
//! receiver's area or the sender — starts a copy; a page with none continues the copy right before
//! it, in the same input. Two copies of one Order ID are a repeat, never one longer order. A label
//! for two orders is one copy, with both Order IDs. A page that cannot be placed is left out with its
//! reason and never stops the read.

mod courier;
mod fingerprint;
mod left_out;

use jiff::civil::Date;

use crate::accounts::{NO_ACCOUNT, OrderAccount};
use crate::ids::{CourierCode, OrderId, TrackingId};
use crate::label::{
    Caption, LabelPart, Sender, find_area, find_order_ids, find_sender, find_ship_by, find_weight,
};
use crate::orders::{PageItem, UnseenLogo};
use crate::record::{Area, CourierClue, OtherOrderIds, Weight};
use crate::rules::{FilterFields, FilterLine};
use crate::slip::{SlipLine, read_slip};
use crate::text::{LogoImage, PageText};
use crate::workflows::Workflows;

pub use self::courier::{CourierDoubt, CourierProblem, DisabledFit, courier_doubt, disabled_fits};
pub use self::fingerprint::page_fingerprint;
pub use self::left_out::{Given, GivenFields, LeftOutPage, PageAt, PageLeftOut, page_list};

/// One appearance of an order's label: its first page and the continuation pages right after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy {
    /// The main one of a label for two orders.
    pub order_id: OrderId,
    pub other_ids: OtherOrderIds,
    /// The input, by its place in the batch's reading order.
    pub input: usize,
    /// Its pages in the input, counted from 1.
    pub page_start: u16,
    pub page_end: u16,
    pub tracking_id: Option<TrackingId>,
    pub courier: Option<CourierCode>,
    pub courier_clue: CourierClue,
    /// The header images of its first page the rules do not know, by hash; none on a label whose
    /// tracking ID is read after a caption, whose images are the buying channel's strips.
    pub unknown_logos: Vec<String>,
    /// The couriers its first page's clues point to when they name none; empty when they name one.
    pub doubt: CourierDoubt,
    pub ship_by_date: Option<Date>,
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
    /// Its account and shop, once its label or the shop prompt names them; none while a sender no
    /// account lists is not answered, and then it is under No account.
    pub account: Option<OrderAccount>,
    /// The values the owner gave, not read.
    pub given: GivenFields,
    /// No page of it carries a packing slip: it has no item lines.
    pub slip_missing: bool,
    /// Its slip is on the page after its label (a split label).
    pub split: bool,
    /// Its pages after the first that show no label and no items, such as a shop's packing list
    /// whose heading no rule names: kept with it, and warned about.
    pub unknown_pages: Vec<u16>,
}

impl Copy {
    /// The shop its saved order keeps: the listed shop its account names, else the sender's name as
    /// read (a shop no account lists); none for a label with no sender.
    pub fn saved_shop(&self) -> Option<&str> {
        match &self.account {
            Some(found) => found.shop.as_deref(),
            None => self.sender.as_ref().map(|sender| sender.name.as_str()),
        }
        .filter(|shop| !shop.is_empty())
    }

    /// Every Order ID of its label, the main one first.
    pub fn order_ids(&self) -> Vec<OrderId> {
        self.other_ids.with_main(&self.order_id)
    }

    /// Whether its label is `id`'s, as its main order or another.
    pub fn is_of(&self, id: &OrderId) -> bool {
        self.order_ids().iter().any(|other| other.same_as(id))
    }

    /// Whether the printed `Qty Total` differs from the sum of the copy's lines.
    pub fn total_differs(&self) -> Option<(i64, i64)> {
        let printed = self.total_quantity?;
        let sum: i64 = self.lines.iter().map(|line| line.quantity).sum();
        (printed != sum).then_some((printed, sum))
    }

    /// Its first page.
    pub fn first_page(&self) -> PageAt {
        PageAt {
            input: self.input,
            page: self.page_start,
        }
    }

    /// What its label leaves open about its courier, by what the label prints: a courier the owner
    /// picked leaves the problem as it was. None when the clues name the courier. `passed_over`:
    /// the header images the owner passed over for this batch, which say nothing.
    pub fn courier_problem(&self, passed_over: &[String]) -> Option<CourierProblem> {
        if (self.unknown_logos.iter()).any(|hash| !passed_over.contains(hash)) {
            return Some(CourierProblem::UnknownLogo);
        }
        if self.courier.is_some() && !self.given.courier {
            return None;
        }
        let mut named: Vec<&CourierCode> =
            self.doubt.logos.iter().chain(&self.doubt.forms).collect();
        named.sort();
        named.dedup();
        match named.len() {
            0 | 1 => Some(CourierProblem::Unknown),
            _ => Some(CourierProblem::Conflict),
        }
    }
}

/// The copies of a batch, the pages in none, and the header images the owner must be asked about.
#[derive(Clone, Debug, PartialEq)]
pub struct Copies {
    pub copies: Vec<Copy>,
    /// In reading order.
    pub left_out: Vec<LeftOutPage>,
    pub unseen_logos: Vec<UnseenLogo>,
    pub pages: usize,
}

/// A label's Order ID, its others, and whether the owner typed it.
struct Named {
    order_id: OrderId,
    others: Vec<OrderId>,
    given: bool,
}

/// A page and what it gives before it is placed.
struct Found<'a> {
    at: PageAt,
    page: &'a PageText,
    label: &'a LabelPart,
    /// The main one first; empty when it prints none.
    order_ids: Vec<OrderId>,
    tracking_id: Option<TrackingId>,
    /// The caption its tracking ID was read after.
    caption: Option<&'a Caption>,
    slip: Option<crate::slip::Slip>,
    area: Area,
    sender: Option<Sender>,
}

/// Read a batch's pages into copies, in reading order. `given` fills what a label prints none of.
pub fn read_copies<P>(pages: P, workflows: &Workflows, given: &Given) -> Copies
where
    P: IntoIterator<Item = PageItem>,
{
    let tracking_forms = courier::TrackingForms::of(workflows);
    let order_rules = workflows.order_id_rules();
    let mut read = Copies {
        copies: Vec::new(),
        left_out: Vec::new(),
        unseen_logos: Vec::new(),
        pages: 0,
    };
    let mut no_slip: Vec<(usize, usize)> = Vec::new();
    let mut current: Option<usize> = None;
    // The input whose pages without a label part go with a page left out, and its reason.
    let mut passing: Option<(usize, PageLeftOut)> = None;
    for (input, index, page) in pages {
        read.pages += 1;
        let at = PageAt {
            input,
            page: index as u16 + 1,
        };
        let label = LabelPart::of(&page);
        let order_ids = find_order_ids(&label, &order_rules);
        let (tracking_id, caption) = match tracking_forms.read(&label, &order_ids) {
            Some((id, caption)) => (Some(id), caption),
            None => (None, None),
        };
        let found = Found {
            at,
            page: &page,
            label: &label,
            tracking_id,
            caption,
            order_ids,
            slip: read_slip(&page, caption.is_some()),
            area: find_area(&label),
            sender: find_sender(&label),
        };
        // The shop's page: no header image, no receiver, no sender, and a heading of its own.
        let shop_page = page.logos.is_empty() && found.area.is_empty() && found.sender.is_none();
        if shop_page && is_packing_list(&page, &workflows.packing_list_text) {
            read.left_out.push(LeftOutPage {
                at,
                reason: PageLeftOut::PackingList,
            });
            (current, passing) = (None, Some((input, PageLeftOut::PackingList)));
            continue;
        }
        let split_slip = found.slip.is_some()
            && current
                .map(|at| &read.copies[at])
                .is_some_and(|copy| is_split_slip(copy, &found, &no_slip));
        let label_part = found.tracking_id.is_some()
            || !page.logos.is_empty()
            || !found.area.is_empty()
            || found.sender.is_some();
        if label_part && !split_slip {
            let named = match (found.order_ids.split_first(), given.order_ids.get(&at)) {
                (Some((id, others)), _) => Named {
                    order_id: id.clone(),
                    others: others.to_vec(),
                    given: false,
                },
                (None, Some(id)) => Named {
                    order_id: id.clone(),
                    others: Vec::new(),
                    given: true,
                },
                (None, None) => {
                    read.left_out.push(LeftOutPage {
                        at,
                        reason: PageLeftOut::NoOrderId,
                    });
                    (current, passing) = (None, Some((input, PageLeftOut::NoOrderId)));
                    continue;
                }
            };
            passing = None;
            if found.slip.is_none() {
                no_slip.push((input, index));
            }
            let copy = start_copy(workflows, given, named, found, &mut read);
            read.copies.push(copy);
            current = Some(read.copies.len() - 1);
            continue;
        }
        let open = current.filter(|&at| read.copies[at].input == input);
        let Some(copy_at) = open else {
            let reason = match &passing {
                Some((from, reason)) if *from == input => reason.clone(),
                _ => PageLeftOut::NotLabel,
            };
            read.left_out.push(LeftOutPage { at, reason });
            continue;
        };
        let copy = &mut read.copies[copy_at];
        if let Some(order_id) = found.order_ids.first().cloned()
            && !shares_id(copy, &found.order_ids)
        {
            let after = copy.order_id.clone();
            let reason = PageLeftOut::OtherOrder { order_id, after };
            read.left_out.push(LeftOutPage {
                at,
                reason: reason.clone(),
            });
            // The pages after it that name no order are that order's, never this copy's.
            (current, passing) = (None, Some((input, reason)));
            continue;
        }
        take_ids(copy, at.page, &found.order_ids);
        copy.split |= split_slip;
        copy.page_end = at.page;
        if !label_part && found.slip.is_none() {
            copy.unknown_pages.push(at.page);
        }
        copy.fingerprints.push(page_fingerprint(&page));
        if copy.ship_by_date.is_none() {
            copy.ship_by_date = find_ship_by(&label, &workflows.ship_by);
        }
        if let Some(slip) = found.slip {
            let label_page = (copy.input, usize::from(copy.page_start) - 1);
            no_slip.retain(|&page| page != label_page);
            copy.lines.extend(slip.lines);
            if slip.qty_total.is_some() {
                copy.total_quantity = slip.qty_total;
            }
        }
    }
    for copy in &mut read.copies {
        copy.slip_missing = no_slip.contains(&(copy.input, usize::from(copy.page_start) - 1));
    }
    read
}

/// The copy a label page starts, its unseen logo noted for the owner's question.
fn start_copy(
    workflows: &Workflows,
    given: &Given,
    named: Named,
    found: Found<'_>,
    read: &mut Copies,
) -> Copy {
    let (at, page, label) = (found.at, found.page, found.label);
    // A captioned label's header images are the buying channel's strips: its caption names the
    // courier, and a strip named as a courier would unname every such label.
    let unknown = match found.caption {
        None => unknown_images(workflows, page),
        Some(_) => Vec::new(),
    };
    note_unseen(&mut read.unseen_logos, &unknown, &named.order_id);
    let read_id = found.tracking_id;
    let given_id = given.tracking_ids.get(&at).filter(|_| read_id.is_none());
    let read_named = read_id.as_ref().map(|id| (id, found.caption));
    let (courier, courier_clue) = courier::name_label(workflows, label, read_named, given_id);
    let given_courier = given.couriers.get(&at).filter(|_| courier.is_none());
    let tracking_id = read_id.or_else(|| given_id.cloned());
    let doubt = match &courier {
        Some(_) => CourierDoubt::default(),
        None => doubt_of(workflows, label, tracking_id.as_ref()),
    };
    Copy {
        order_id: named.order_id,
        other_ids: OtherOrderIds {
            ids: named.others,
            ..OtherOrderIds::default()
        },
        input: at.input,
        page_start: at.page,
        page_end: at.page,
        tracking_id,
        courier: courier.or_else(|| given_courier.cloned()),
        courier_clue,
        unknown_logos: unknown.iter().map(|image| image.hash.clone()).collect(),
        doubt,
        ship_by_date: find_ship_by(label, &workflows.ship_by),
        area: found.area,
        weight: find_weight(label),
        lines: found
            .slip
            .as_ref()
            .map(|s| s.lines.clone())
            .unwrap_or_default(),
        total_quantity: found.slip.as_ref().and_then(|s| s.qty_total),
        fingerprints: vec![page_fingerprint(page)],
        sender: found.sender,
        account: None,
        given: GivenFields {
            order_id: named.given,
            tracking_id: given_id.is_some(),
            courier: given_courier.is_some(),
        },
        slip_missing: false,
        split: false,
        unknown_pages: Vec::new(),
    }
}

/// Whether a page printing `order_ids` names an order of `copy`'s label.
fn shares_id(copy: &Copy, order_ids: &[OrderId]) -> bool {
    (order_ids.iter()).any(|id| *id == copy.order_id || copy.other_ids.ids.contains(id))
}

/// The Order IDs a later page of `copy` prints, its main one first: one the label did not print
/// before is another of the label's.
fn take_ids(copy: &mut Copy, page: u16, order_ids: &[OrderId]) {
    for id in order_ids {
        if !shares_id(copy, std::slice::from_ref(id)) {
            copy.other_ids.ids.push(id.clone());
        }
    }
    if let Some(id) = order_ids.first().filter(|id| **id != copy.order_id) {
        copy.other_ids.pages.insert(page, id.clone());
    }
}

/// A packing list is the shop's own page: it prints no courier and no receiver, and it must never
/// join a copy as a slip. `parser.toml` names its heading, which must be a line of its own: a
/// product named "Packing List Paper" on a slip leaves no page out.
fn is_packing_list(page: &PageText, marks: &[String]) -> bool {
    page.text
        .lines()
        .any(|line| marks.iter().any(|mark| line.trim() == mark.as_str()))
}

/// The slip half of a split label: a page right after a label page that had no slip, in the same
/// input, with the same Order ID, no header image and no tracking ID but the label's. It prints the
/// tracking ID beside the slip, so it would otherwise start a second copy of the order.
fn is_split_slip(copy: &Copy, found: &Found<'_>, no_slip: &[(usize, usize)]) -> bool {
    let label_page = (copy.input, usize::from(copy.page_start) - 1);
    copy.input == found.at.input
        && copy.page_end == copy.page_start
        && no_slip.last() == Some(&label_page)
        && found.page.logos.is_empty()
        && shares_id(copy, &found.order_ids)
        && (found.tracking_id.is_none() || found.tracking_id == copy.tracking_id)
}

/// What the clues of a page that names no courier point to: with no tracking ID no form is fitted,
/// as an empty ID fits none, and the logos still name theirs.
fn doubt_of(
    workflows: &Workflows,
    label: &LabelPart,
    tracking_id: Option<&TrackingId>,
) -> CourierDoubt {
    let none = TrackingId::new("");
    courier_doubt(workflows, label, tracking_id.unwrap_or(&none))
}

/// The header images of a page no list knows, by the hash of their bytes or of their appearance.
fn unknown_images<'a>(workflows: &Workflows, page: &'a PageText) -> Vec<&'a LogoImage> {
    let known = |hash: &String| workflows.knows_logo(hash);
    (page.logos.iter())
        .filter(|image| !known(&image.hash) && !image.appearance.as_ref().is_some_and(known))
        .collect()
}

/// Count the header images no list knows, for the logo prompt.
fn note_unseen(unseen: &mut Vec<UnseenLogo>, images: &[&LogoImage], order_id: &OrderId) {
    for image in images {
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

    fn other_order_ids(&self) -> &[OrderId] {
        &self.other_ids.ids
    }

    fn tracking_id(&self) -> &str {
        self.tracking_id.as_ref().map_or("", TrackingId::as_str)
    }

    fn ship_by(&self) -> Option<Date> {
        self.ship_by_date
    }

    fn account(&self) -> &str {
        self.account
            .as_ref()
            .map_or(NO_ACCOUNT, |found| &found.account)
    }

    fn shop(&self) -> &str {
        self.saved_shop().unwrap_or_default()
    }

    fn address(&self) -> String {
        self.area.joined()
    }
}
