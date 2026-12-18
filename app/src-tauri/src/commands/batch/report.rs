//! What a read found, as New batch and the Sort screen show it: a count of each kind, the problems
//! (what a fix can put right) first, then the warnings; and, per file, a row for each run of pages
//! or order with what is wrong with it. The screen words each kind; nothing here is text.

use std::collections::{BTreeMap, BTreeSet};

use packing_batch::Draft;
use packing_engine::copies::{Copy, CourierDoubt, LeftOutPage, courier_doubt};
use packing_engine::ids::{BatchId, CourierCode, TrackingId};
use packing_engine::record::PageReason;
use packing_engine::repeats::{LeftOutBecause, same_inputs};
use packing_engine::workflows::{Workflows, courier_name};
use serde::Serialize;

use packing_engine::batch_record::page_reason;

use super::questions::carries_unseen_logo;

#[derive(Serialize)]
pub struct ReportView {
    /// One line per kind found, in [`Kind`]'s order.
    pub(super) summary: Vec<SummaryLine>,
    /// Every file read, in reading order, its rows in page order.
    pub(super) files: Vec<FileReport>,
}

#[derive(Serialize)]
pub struct SummaryLine {
    kind: Kind,
    /// Pages for `not_read` and `packing_list`, files for `same_orders`, orders otherwise.
    count: usize,
    /// The saved batches, for `saved_earlier`.
    batches: Vec<BatchId>,
}

/// The kinds in the order the screens list them: the problems, then the warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    UnknownLogo,
    NoOrderId,
    CourierUnknown,
    NoTrackingId,
    NoAccount,
    Differs,
    NotRead,
    PackingList,
    UnknownPage,
    NoArea,
    NoShipBy,
    Typed,
    NoSlip,
    Split,
    TotalDiffers,
    Repeats,
    SavedEarlier,
    SameOrders,
}

#[derive(Serialize)]
pub struct FileReport {
    path: String,
    name: String,
    /// The other files read that hold the same orders, every copy printing the same, by name.
    same_orders_as: Vec<String>,
    /// The saved batches of the date that hold every order of the file.
    used_in: Vec<BatchId>,
    rows: Vec<ReportRow>,
}

#[derive(Serialize)]
pub struct ReportRow {
    /// The first and last page, counted from 1.
    pages: [u16; 2],
    order_id: Option<String>,
    what: Vec<What>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum What {
    NotRead {
        reason: PageReason,
    },
    NoTrackingId,
    CourierUnknown,
    /// The label carries a header image the rules do not know.
    UnknownLogo,
    /// The label's shop is in no account.
    NoAccount,
    /// The order's copies differ and wait for the owner's pick.
    Differs,
    /// The clues name no one courier: the logos' (two when they disagree), and those whose form the
    /// tracking ID fits.
    CourierDoubt {
        logos: Vec<String>,
        forms: Vec<String>,
    },
    Typed {
        field: Field,
    },
    NoSlip,
    Split,
    NoArea,
    NoShipBy,
    /// A page kept with the order that shows no label and no items, such as a packing list whose
    /// heading no rule names.
    UnknownPage {
        page: u16,
    },
    TotalDiffers {
        printed: i64,
        sum: i64,
    },
    Repeat,
    SavedIn {
        batch: BatchId,
    },
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Field {
    OrderId,
    TrackingId,
    Courier,
}

impl What {
    fn kind(&self) -> Kind {
        match self {
            What::NotRead { reason } if *reason == PageReason::PackingList => Kind::PackingList,
            What::NotRead { reason } if *reason == PageReason::NoOrderId => Kind::NoOrderId,
            What::NotRead { .. } => Kind::NotRead,
            What::NoTrackingId => Kind::NoTrackingId,
            What::CourierUnknown | What::CourierDoubt { .. } => Kind::CourierUnknown,
            What::UnknownLogo => Kind::UnknownLogo,
            What::NoAccount => Kind::NoAccount,
            What::Differs => Kind::Differs,
            What::NoArea => Kind::NoArea,
            What::NoShipBy => Kind::NoShipBy,
            What::UnknownPage { .. } => Kind::UnknownPage,
            What::Typed { .. } => Kind::Typed,
            What::NoSlip => Kind::NoSlip,
            What::Split => Kind::Split,
            What::TotalDiffers { .. } => Kind::TotalDiffers,
            What::Repeat => Kind::Repeats,
            What::SavedIn { .. } => Kind::SavedEarlier,
        }
    }
}

/// The report of the draft's read; the logos of `skipped` are passed over for this batch.
pub(super) fn report(draft: &Draft, workflows: &Workflows, skipped: &[String]) -> ReportView {
    let mut rows: Vec<(usize, ReportRow)> = page_rows(&draft.left_out_pages);
    let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
    for (_, row) in &rows {
        let pages = usize::from(row.pages[1] - row.pages[0]) + 1;
        for what in &row.what {
            *counts.entry(what.kind()).or_default() += pages;
        }
    }
    let mut order_rows = Vec::new();
    for &at in &draft.orders.kept {
        let copy = &draft.copies[at];
        order_rows.push((at, copy_what(draft, copy, workflows, skipped)));
    }
    let mut saved_in: BTreeMap<BatchId, BTreeSet<&str>> = BTreeMap::new();
    for left in &draft.orders.left_out {
        let what = match left.because {
            LeftOutBecause::Repeat { .. } => What::Repeat,
            LeftOutBecause::SavedEarlier { batch } => {
                let order_id = draft.copies[left.copy].order_id.as_str();
                saved_in.entry(batch).or_default().insert(order_id);
                What::SavedIn { batch }
            }
        };
        order_rows.push((left.copy, vec![what]));
    }
    for at in waiting_picks(draft) {
        match order_rows.iter_mut().find(|(copy, _)| *copy == at) {
            Some((_, what)) => what.push(What::Differs),
            None => order_rows.push((at, vec![What::Differs])),
        }
    }
    for (at, what) in order_rows.into_iter().filter(|(_, what)| !what.is_empty()) {
        let copy = &draft.copies[at];
        let mut kinds: Vec<Kind> = what.iter().map(What::kind).collect();
        kinds.dedup();
        for kind in kinds.into_iter().filter(|kind| *kind != Kind::SavedEarlier) {
            *counts.entry(kind).or_default() += 1;
        }
        rows.push((
            copy.input,
            ReportRow {
                pages: [copy.page_start, copy.page_end],
                order_id: Some(copy.order_id.to_string()),
                what,
            },
        ));
    }
    let files = file_reports(draft, rows);
    let same = files
        .iter()
        .filter(|file| !file.same_orders_as.is_empty())
        .count();
    let mut summary: Vec<SummaryLine> = counts
        .into_iter()
        .map(|(kind, count)| SummaryLine {
            kind,
            count,
            batches: Vec::new(),
        })
        .collect();
    if !saved_in.is_empty() {
        let orders: BTreeSet<&str> = saved_in.values().flatten().copied().collect();
        summary.push(SummaryLine {
            kind: Kind::SavedEarlier,
            count: orders.len(),
            batches: saved_in.keys().copied().collect(),
        });
    }
    if same > 0 {
        summary.push(SummaryLine {
            kind: Kind::SameOrders,
            count: same,
            batches: Vec::new(),
        });
    }
    summary.sort_by_key(|line| line.kind);
    ReportView { summary, files }
}

/// The left-out pages as rows: a run of one input's pages left out for the same reason is one row.
fn page_rows(left_out: &[LeftOutPage]) -> Vec<(usize, ReportRow)> {
    let mut rows: Vec<(usize, ReportRow)> = Vec::new();
    for left in left_out {
        let reason = page_reason(&left.reason);
        if let Some((input, row)) = rows.last_mut() {
            let follows = *input == left.at.input && row.pages[1] + 1 == left.at.page;
            if follows && row.what == [What::NotRead { reason }] {
                row.pages[1] = left.at.page;
                continue;
            }
        }
        rows.push((
            left.at.input,
            ReportRow {
                pages: [left.at.page, left.at.page],
                order_id: None,
                what: vec![What::NotRead { reason }],
            },
        ));
    }
    rows
}

/// The first copy of each order whose copies differ and that the owner has not picked for.
fn waiting_picks(draft: &Draft) -> Vec<usize> {
    (draft.orders.repeats.iter())
        .filter(|repeat| repeat.difference.is_some())
        .filter(|repeat| !draft.choices.by_hand.contains_key(&repeat.order_id))
        .filter_map(|repeat| repeat.copies.first().copied())
        .collect()
}

/// What is wrong with a kept order's copy; none when nothing is. A label with an unknown logo is the
/// logo's problem, not its courier's.
fn copy_what(draft: &Draft, copy: &Copy, workflows: &Workflows, skipped: &[String]) -> Vec<What> {
    let mut what = Vec::new();
    let unseen = carries_unseen_logo(draft, copy, skipped);
    if unseen {
        what.push(What::UnknownLogo);
    }
    if copy.tracking_id.is_none() {
        what.push(What::NoTrackingId);
    }
    if copy.courier.is_none() && !unseen {
        let doubt = doubt_of(draft, copy, workflows);
        let name =
            |code: &CourierCode| courier_name(&workflows.couriers, code.as_str()).to_string();
        what.push(match doubt {
            Some(doubt) if !doubt.logos.is_empty() || !doubt.forms.is_empty() => {
                What::CourierDoubt {
                    logos: doubt.logos.iter().map(name).collect(),
                    forms: doubt.forms.iter().map(name).collect(),
                }
            }
            _ => What::CourierUnknown,
        });
    }
    let given = [
        (copy.given.order_id, Field::OrderId),
        (copy.given.tracking_id, Field::TrackingId),
        (copy.given.courier, Field::Courier),
    ];
    for (_, field) in given.into_iter().filter(|(given, _)| *given) {
        what.push(What::Typed { field });
    }
    if copy.account.is_none() && copy.sender.is_some() {
        what.push(What::NoAccount);
    }
    if copy.slip_missing {
        what.push(What::NoSlip);
    }
    if copy.split {
        what.push(What::Split);
    }
    if copy.area.is_empty() {
        what.push(What::NoArea);
    }
    if copy.ship_by_date.is_none() {
        what.push(What::NoShipBy);
    }
    for &page in &copy.unknown_pages {
        what.push(What::UnknownPage { page });
    }
    if let Some((printed, sum)) = copy.total_differs() {
        what.push(What::TotalDiffers { printed, sum });
    }
    what
}

/// What the clues of a copy with no courier say, as its courier question says them: with no tracking
/// ID no form is fitted, as an empty ID fits none, and the logos still name theirs.
pub(super) fn doubt_of(draft: &Draft, copy: &Copy, workflows: &Workflows) -> Option<CourierDoubt> {
    let none = TrackingId::new("");
    let tracking_id = copy.tracking_id.as_ref().unwrap_or(&none);
    let first = usize::from(copy.page_start.saturating_sub(1));
    let (_, _, page) = draft
        .pages
        .iter()
        .find(|(input, page, _)| *input == copy.input && *page == first)?;
    Some(courier_doubt(workflows, page, tracking_id))
}

/// Every file read with its rows in page order, the files it repeats and the batches that saved
/// all its orders.
fn file_reports(draft: &Draft, rows: Vec<(usize, ReportRow)>) -> Vec<FileReport> {
    let mut by_file: Vec<Vec<ReportRow>> = draft.files.iter().map(|_| Vec::new()).collect();
    for (input, row) in rows {
        if let Some(file) = by_file.get_mut(input) {
            file.push(row);
        }
    }
    let sets = same_inputs(&draft.copies);
    by_file
        .into_iter()
        .enumerate()
        .map(|(input, mut rows)| {
            rows.sort_by_key(|row| row.pages[0]);
            let file = &draft.files[input];
            let same_orders_as = (sets.iter())
                .filter(|set| set.contains(&input))
                .flatten()
                .filter(|&&other| other != input)
                .map(|&other| draft.files[other].filename.clone())
                .collect();
            FileReport {
                path: file.path.display().to_string(),
                name: file.filename.clone(),
                same_orders_as,
                used_in: used_in(draft, input),
                rows,
            }
        })
        .collect()
}

/// The saved batches that hold every order of input `input`; none when one of its orders is new.
fn used_in(draft: &Draft, input: usize) -> Vec<BatchId> {
    let mut batches = BTreeSet::new();
    let mut any = false;
    let held = (draft.copies.iter().enumerate()).filter(|(_, copy)| copy.input == input);
    for (at, _) in held {
        any = true;
        let saved = draft
            .orders
            .left_out
            .iter()
            .find_map(|left| match left.because {
                LeftOutBecause::SavedEarlier { batch } if left.copy == at => Some(batch),
                _ => None,
            });
        match saved {
            Some(batch) => batches.insert(batch),
            None => return Vec::new(),
        };
    }
    if any {
        batches.into_iter().collect()
    } else {
        Vec::new()
    }
}
