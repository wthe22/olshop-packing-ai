//! Step 5 of the workflow (02-read.md, duplicates.md): a batch's pages, in reading order, become
//! copies. A page with an Order ID and a label part — a tracking ID, a header image, the
//! receiver's area or the sender — starts a copy; a page with none continues the copy right before
//! it, in the same input. Two copies of one Order ID are a repeat, never one longer order. A page
//! that cannot be placed is left out with its reason and never stops the read.

mod courier;
mod fingerprint;
mod left_out;

use jiff::civil::Date;

use crate::accounts::{NO_ACCOUNT, OrderAccount};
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
use crate::workflows::{IdForm, Workflows};

pub use self::courier::{CourierDoubt, courier_doubt};
pub use self::fingerprint::page_fingerprint;
pub use self::left_out::{Given, GivenFields, LeftOutPage, PageAt, PageLeftOut, page_list};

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
    /// Its account and shop, once its label or the shop prompt names them; none while a sender no
    /// account lists is not answered, and then it is under No account.
    pub account: Option<OrderAccount>,
    /// The values the owner gave, not read.
    pub given: GivenFields,
    /// No page of it carries a packing slip: it has no item lines.
    pub slip_missing: bool,
    /// Its slip is on the page after its label (a split label).
    pub split: bool,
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
}

/// The copies of a batch, the pages in none, and the header images the owner must be asked about.
#[derive(Clone, Debug, PartialEq)]
pub struct Copies {
    pub copies: Vec<Copy>,
    /// In reading order.
    pub left_out: Vec<LeftOutPage>,
    pub unseen_logos: Vec<UnseenLogo>,
    pub unseen_tags: Vec<UnseenTag>,
    pub pages: usize,
}

fn forms<'a>(forms: impl Iterator<Item = &'a IdForm>) -> Vec<Form<'a>> {
    forms.map(IdForm::form).collect()
}

/// What one page gives before it is placed.
struct Found {
    order_id: Option<OrderId>,
    tracking_id: Option<TrackingId>,
    slip: Option<crate::slip::Slip>,
    area: Area,
    sender: Option<Sender>,
}

/// Read a batch's pages into copies, in reading order. `given` fills what a label prints none of.
pub fn read_copies<P>(pages: P, workflows: &Workflows, given: &Given) -> Copies
where
    P: IntoIterator<Item = PageItem>,
{
    let tracking_forms = forms(
        workflows
            .classifiers
            .iter()
            .filter_map(|c| c.tracking_id.as_ref()),
    );
    let order_forms = forms(workflows.order_id_forms.iter());
    let mut read = Copies {
        copies: Vec::new(),
        left_out: Vec::new(),
        unseen_logos: Vec::new(),
        unseen_tags: Vec::new(),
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
        if is_packing_list(&page) {
            read.left_out.push(LeftOutPage {
                at,
                reason: PageLeftOut::PackingList,
            });
            (current, passing) = (None, Some((input, PageLeftOut::PackingList)));
            continue;
        }
        let order_id = find_order_id(&page.text, &order_forms);
        let no_id = OrderId::new("");
        let found = Found {
            tracking_id: find_tracking_id(
                &page.text,
                order_id.as_ref().unwrap_or(&no_id),
                &tracking_forms,
            ),
            order_id,
            slip: read_slip(&page),
            area: find_area(&page),
            sender: find_sender(&page),
        };
        let split_slip = found.slip.is_some()
            && current.map(|at| &read.copies[at]).is_some_and(|copy| {
                is_split_slip(
                    copy,
                    (input, &page),
                    (&found.order_id, &found.tracking_id),
                    &no_slip,
                )
            });
        let label_part = found.tracking_id.is_some()
            || !page.logos.is_empty()
            || !found.area.is_empty()
            || found.sender.is_some();
        if label_part && !split_slip {
            let order_id = match (&found.order_id, given.order_ids.get(&at)) {
                (Some(id), _) => (id.clone(), false),
                (None, Some(id)) => (id.clone(), true),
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
            let copy = start_copy((workflows, given), (at, &page), order_id, found, &mut read);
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
        if let Some(order_id) = found.order_id
            && order_id != copy.order_id
        {
            let after = copy.order_id.clone();
            read.left_out.push(LeftOutPage {
                at,
                reason: PageLeftOut::OtherOrder { order_id, after },
            });
            continue;
        }
        copy.split |= split_slip;
        copy.page_end = at.page;
        copy.fingerprints.push(page_fingerprint(&page));
        if copy.ship_by_date.is_none() {
            copy.ship_by_date = find_ship_by(&page.text).map(|time| time.date());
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

/// The copy a label page starts, its unseen logo or tag noted for the owner's question.
fn start_copy(
    (workflows, given): (&Workflows, &Given),
    (at, page): (PageAt, &PageText),
    (order_id, order_id_given): (OrderId, bool),
    found: Found,
    read: &mut Copies,
) -> Copy {
    let (mut courier, mut courier_clue) =
        courier::name_courier(workflows, page, found.tracking_id.as_ref());
    // An instant label's header images are the buying channel's strips: its tag names the courier,
    // and a strip named as a courier would unname every such label.
    if found.tracking_id.is_some() || !crate::label::is_instant(&page.text) {
        note_unseen(&mut read.unseen_logos, workflows, page, &order_id);
    } else if courier_clue.kind != CourierClueKind::Tag
        && let Some(tag) = courier::instant_tag(page)
    {
        note_unseen_tag(&mut read.unseen_tags, tag, &order_id);
    }
    let pickup_code = courier::pickup_code(page);
    // An instant label prints no tracking ID: its pickup code is the one the courier uses.
    let read_id = found
        .tracking_id
        .or_else(|| pickup_code.as_deref().map(TrackingId::new));
    let given_id = given.tracking_ids.get(&at).filter(|_| read_id.is_none());
    if let Some(id) = given_id {
        (courier, courier_clue) = courier::name_courier(workflows, page, Some(id));
        if courier.is_none()
            && let Some((logo, clue)) = courier::logo_named(workflows, page)
        {
            (courier, courier_clue) = (Some(logo), clue);
        }
    }
    let given_courier = given.couriers.get(&at).filter(|_| courier.is_none());
    Copy {
        order_id,
        input: at.input,
        page_start: at.page,
        page_end: at.page,
        tracking_id: read_id.or_else(|| given_id.cloned()),
        courier: courier.or_else(|| given_courier.cloned()),
        courier_clue,
        ship_by_date: find_ship_by(&page.text).map(|time| time.date()),
        pickup_code,
        area: found.area,
        weight: find_weight(page),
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
            order_id: order_id_given,
            tracking_id: given_id.is_some(),
            courier: given_courier.is_some(),
        },
        slip_missing: false,
        split: false,
    }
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
