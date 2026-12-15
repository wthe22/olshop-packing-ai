//! What the summary PDF prints, as text, from the batch's record: the header's counts, the facts
//! pages' sections, the groups with their numbered order contents and the pick lines. Plain
//! functions, so they are tested without PDFium.

use std::collections::BTreeMap;

use packing_engine::ids::{BatchId, CourierCode, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::orders::{short_name, shown_variation};
use packing_engine::record::{
    AccountCount, BatchSaved, LeftOutReason, SCHEMA, SavedOrder, account_counts, order_units,
};
use packing_engine::sorting::{REST_CODE, REST_NAME};
use packing_engine::workflows::{Courier, courier_name};

use crate::PDFIUM_VERSION;
use crate::facts::{Row, Section, count};
use crate::summary_pdf::SummaryFacts;
use crate::summary_view::{BatchInputs, InputFile, Ledger, Part, Pick, RuleGroup};

/// The header's counts: orders, units and group PDFs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counts {
    pub orders: usize,
    pub units: u32,
    pub groups: usize,
}

pub(crate) fn counts(record: &BatchSaved) -> Counts {
    let units = record
        .orders
        .iter()
        .map(|order| order_units(record, order))
        .sum();
    Counts {
        orders: record.orders.len(),
        units,
        groups: record.outputs.iter().filter(|o| o.group.is_some()).count(),
    }
}

/// The units per item: (name and variation as shown, name, variation) → units, so the variations
/// of an item follow each other.
pub(crate) type PickTally = BTreeMap<(String, String, String, String), i64>;

/// The units to take from stock per item (name and variation) over the batches, sorted by the
/// name and variation they are shown with.
pub(crate) fn picks<'r>(records: impl IntoIterator<Item = &'r BatchSaved>) -> Vec<Pick> {
    let mut tally = PickTally::new();
    tally_picks(&mut tally, records);
    pick_lines(tally)
}

/// Add the units of the batches' orders to `tally`.
pub(crate) fn tally_picks<'r>(
    tally: &mut PickTally,
    records: impl IntoIterator<Item = &'r BatchSaved>,
) {
    for record in records {
        for order in &record.orders {
            for item in &record.contents[order.content as usize].items {
                let key = (
                    short_name(&item.name).to_string(),
                    shown_variation(&item.variant).to_string(),
                    item.name.clone(),
                    item.variant.clone(),
                );
                *tally.entry(key).or_default() += i64::from(item.quantity);
            }
        }
    }
}

/// The tally as picks, in its order.
pub(crate) fn pick_lines(tally: PickTally) -> Vec<Pick> {
    tally
        .into_iter()
        .map(|((name, variant, _, _), units)| Pick {
            units,
            name,
            variant,
        })
        .collect()
}

/// One group PDF of the batch: its code and name, its counts, the order of its labels in words, and
/// its order contents in the order the group PDF prints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupSection {
    pub code: String,
    pub name: String,
    pub orders: usize,
    pub units: u32,
    /// The group's own label order, or the rule's: `Legacy order`.
    pub label_order: String,
    pub contents: Vec<ContentRow>,
}

/// One order content of a group: its number in the group (`A-1`), its items, and its orders.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ContentRow {
    pub number: String,
    pub items: Vec<ItemLine>,
    pub orders: usize,
}

/// One item of an order content: its name up to the first `|`, its variation (empty for none) and
/// its quantity.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ItemLine {
    pub name: String,
    pub variant: String,
    pub quantity: u16,
}

impl ItemLine {
    pub(crate) fn new(name: &str, variation: &str, quantity: u16) -> ItemLine {
        ItemLine {
            name: short_name(name).to_string(),
            variant: shown_variation(variation).to_string(),
            quantity,
        }
    }

    /// The line as the PDF prints it: `Spion Beat — honda ×2`.
    pub(crate) fn text(&self) -> String {
        match self.variant.as_str() {
            "" => format!("{} ×{}", self.name, self.quantity),
            variant => format!("{} — {variant} ×{}", self.name, self.quantity),
        }
    }
}

/// Each group PDF in group order, with its runs of one order content in printing order.
pub(crate) fn group_sections(record: &BatchSaved) -> Vec<GroupSection> {
    record
        .outputs
        .iter()
        .filter_map(|output| {
            let code = output.group.as_ref()?;
            let mut contents: Vec<(u16, usize)> = Vec::new();
            for order in record.orders.iter().filter(|order| &order.group == code) {
                match contents.last_mut() {
                    Some((content, orders)) if *content == order.content => *orders += 1,
                    _ => contents.push((order.content, 1)),
                }
            }
            let items = |content: u16| &record.contents[content as usize].items;
            let units = contents
                .iter()
                .map(|&(content, orders)| {
                    let each: u32 = items(content).iter().map(|i| u32::from(i.quantity)).sum();
                    each * orders as u32
                })
                .sum();
            Some(GroupSection {
                code: code.clone(),
                name: group_name(record, code).to_string(),
                orders: contents.iter().map(|(_, orders)| orders).sum(),
                units,
                label_order: label_order(record, code),
                contents: contents
                    .iter()
                    .enumerate()
                    .map(|(index, &(content, orders))| ContentRow {
                        number: format!("{code}-{}", index + 1),
                        items: items(content)
                            .iter()
                            .map(|item| ItemLine::new(&item.name, &item.variant, item.quantity))
                            .collect(),
                        orders,
                    })
                    .collect(),
            })
        })
        .collect()
}

/// The order of the group's labels in the batch's sort rule: its own, or the rule's (the rest
/// group's, and a group the rule no longer names).
fn label_order(record: &BatchSaved, code: &str) -> String {
    let rule = &record.sort_rule;
    rule.label_groups
        .iter()
        .find(|group| group.code == code)
        .and_then(|group| group.label_order.as_ref())
        .map_or_else(|| rule.order().describe(), LabelOrder::describe)
}

/// The group's name in the batch's sort rule; the orders no group took are *Uncategorised*.
fn group_name<'r>(record: &'r BatchSaved, code: &str) -> &'r str {
    if code == REST_CODE {
        return REST_NAME;
    }
    record
        .sort_rule
        .label_groups
        .iter()
        .find(|group| group.code == code)
        .map_or("", |group| group.name.as_str())
}

/// The facts pages of `record`, which is `whole` itself or one account's part of it: the accounts (on the
/// summary of all accounts only), the couriers, the warnings, the whole batch's inputs with its
/// ledger, the sort rule and the versions, from what `of` gives.
pub(crate) fn facts(record: &BatchSaved, whole: &BatchSaved, of: &SummaryFacts<'_>) -> Vec<Part> {
    let (app, couriers) = (of.app, of.couriers);
    let section = |heading: &str, rows: Vec<Row>| Section {
        heading: heading.to_string(),
        right: None,
        rows,
    };
    let all = std::ptr::eq(record, whole);
    let accounts = all.then(|| {
        Part::Counts(section(
            "Accounts",
            account_rows(&account_counts([whole], of.accounts)),
        ))
    });
    let warnings = section(
        "Warnings",
        if record.warnings.is_empty() {
            vec![Row::new("none")]
        } else {
            record
                .warnings
                .iter()
                .map(|w| Row::new(w.text.clone()))
                .collect()
        },
    );
    let before = accounts.into_iter().chain([
        Part::Counts(section("Couriers", courier_rows(&record.orders, couriers))),
        Part::Facts(warnings),
    ]);
    let versions = section(
        "Versions",
        vec![Row::new(format!(
            "schema {SCHEMA} · Packing v{app} · PDFium {PDFIUM_VERSION}"
        ))],
    );
    before
        .chain([
            Part::inputs(vec![batch_inputs(whole, None, of.input_shops)]),
            rule(record),
            Part::Facts(versions),
        ])
        .collect()
}

/// The batch's sort rule as it saved it: the rule's label order, then each group with its filter and
/// its own label order.
fn rule(record: &BatchSaved) -> Part {
    let rule = &record.sort_rule;
    Part::Rule {
        heading: format!("Sort rule · {}", rule.name),
        label_order: format!("Labels: {}", rule.order().describe()),
        groups: rule
            .label_groups
            .iter()
            .map(|group| RuleGroup {
                code: group.code.clone(),
                name: group.name.clone(),
                filter: group.filter.clone(),
                label_order: group.label_order.as_ref().map(LabelOrder::describe),
            })
            .collect(),
    }
}

/// The PDF's rows of the rule's groups: the code as the key, then *Sepatu · name contains
/// "sepatu"*, and the group's own label order when it has one.
pub(crate) fn rule_rows(groups: &[RuleGroup]) -> Vec<Row> {
    groups
        .iter()
        .map(|group| {
            let filter = group.filter.as_deref().unwrap_or("every order left");
            let text = match &group.label_order {
                None => format!("{} · {filter}", group.name),
                Some(order) => format!("{} · {filter} · Labels: {order}", group.name),
            };
            Row::new(text).key(group.code.clone())
        })
        .collect()
}

/// Each account's orders and units as two counts, so the verifier never reads a row as a group bar.
pub(crate) fn account_rows(counts: &[AccountCount]) -> Vec<Row> {
    counts
        .iter()
        .map(|count| {
            Row::new(count.account.clone())
                .count(0, count.orders, "order", "orders")
                .count(1, count.units as usize, "unit", "units")
        })
        .collect()
}

/// The batch's inputs and its ledger, named `batch` when the summary lists several batches.
pub(crate) fn batch_inputs(
    record: &BatchSaved,
    batch: Option<BatchId>,
    shops: &BTreeMap<PdfId, Vec<String>>,
) -> BatchInputs {
    BatchInputs {
        batch,
        files: record
            .inputs
            .iter()
            .map(|input| InputFile {
                name: input.filename.clone(),
                pages: input.page_count,
                hash: input.sha256.short().to_string(),
                shops: shops.get(&input.pdf).cloned().unwrap_or_default(),
            })
            .collect(),
        ledger: ledger(record),
    }
}

/// The PDF's rows of a batch's inputs: each input with its pages and its short hash, then the
/// ledger: in bold on a batch's own summary; plain under the bold line that names the batch on the
/// day summary.
pub(crate) fn input_rows(inputs: &BatchInputs) -> Vec<Row> {
    let ledger = Row::new(ledger_text(inputs.ledger));
    inputs
        .files
        .iter()
        .map(|file| {
            Row::new(match file.shops.is_empty() {
                true => file.name.clone(),
                false => format!("{} · {}", file.name, file.shops.join(", ")),
            })
            .count(0, usize::from(file.pages), "page", "pages")
            .tail(file.hash.clone())
        })
        .chain([match inputs.batch {
            Some(_) => ledger,
            None => ledger.bold(),
        }])
        .collect()
}

/// The line over a batch's inputs on the day summary, in bold: `Batch 2 · 3 files`; none on a
/// batch's own summary.
pub(crate) fn input_head(inputs: &BatchInputs) -> Option<Row> {
    inputs.batch.map(|batch| {
        Row::new(format!(
            "Batch {batch} · {}",
            count(inputs.files.len(), "file", "files")
        ))
        .bold()
    })
}

/// The orders per courier, by the courier's name in `couriers` (its code when the file no longer
/// names it), most first; the orders no clue named are *Unknown*, last.
pub(crate) fn courier_rows<'r>(
    orders: impl IntoIterator<Item = &'r SavedOrder>,
    couriers: &[Courier],
) -> Vec<Row> {
    let mut tally = CourierTally::new();
    tally_couriers(&mut tally, orders);
    courier_tally_rows(&tally, couriers)
}

/// The orders per courier code; `None` for the orders no clue named.
pub(crate) type CourierTally = BTreeMap<Option<CourierCode>, usize>;

pub(crate) fn tally_couriers<'r>(
    tally: &mut CourierTally,
    orders: impl IntoIterator<Item = &'r SavedOrder>,
) {
    for order in orders {
        *tally.entry(order.courier.clone()).or_default() += 1;
    }
}

/// The rows of [`courier_rows`] from a tally.
pub(crate) fn courier_tally_rows(tally: &CourierTally, couriers: &[Courier]) -> Vec<Row> {
    let mut known: Vec<(String, usize)> = tally
        .iter()
        .filter_map(|(code, n)| {
            let code = code.as_ref()?;
            Some((courier_name(couriers, code.as_str()).to_string(), *n))
        })
        .collect();
    known.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let unknown = tally.get(&None).map(|n| ("Unknown".to_string(), *n));
    known
        .into_iter()
        .chain(unknown)
        .map(|(name, n)| Row::new(name).count(0, n, "order", "orders"))
        .collect()
}

/// Where the batch's pages went.
fn ledger(record: &BatchSaved) -> Ledger {
    let pages = |start: u16, end: u16| u32::from(end - start) + 1;
    let read: u32 = record.inputs.iter().map(|i| u32::from(i.page_count)).sum();
    let written: u32 = record
        .orders
        .iter()
        .map(|o| pages(o.page_start, o.page_end))
        .sum();
    let (mut repeats, mut earlier) = (0, 0);
    for left in &record.left_out {
        match left.reason {
            LeftOutReason::Repeat { .. } | LeftOutReason::RepeatNoneKept => {
                repeats += pages(left.page_start, left.page_end);
            }
            LeftOutReason::SavedEarlier { .. } => earlier += pages(left.page_start, left.page_end),
        }
    }
    let unread = record
        .left_out_pages
        .iter()
        .map(|left| pages(left.page_start, left.page_end))
        .sum();
    Ledger {
        read,
        written,
        repeats,
        earlier,
        unread,
    }
}

/// `<read> pages read = <written> written + <left> left out (<r> repeats, <s> saved earlier)`, and
/// `, <n> not read` when pages could not be read as labels: the verifier reads it back.
fn ledger_text(ledger: Ledger) -> String {
    let Ledger {
        read,
        written,
        repeats,
        earlier,
        unread,
    } = ledger;
    let unread_text = match unread {
        0 => String::new(),
        n => format!(", {n} not read"),
    };
    format!(
        "{read} pages read = {written} written + {} left out ({repeats} repeats, {earlier} saved earlier{unread_text})",
        repeats + earlier + unread
    )
}
