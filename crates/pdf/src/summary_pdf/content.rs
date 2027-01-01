//! What the summary PDF prints, as text, from the batch's record: the header's counts, the facts
//! pages' sections, the groups with their numbered order contents and the pick lines. Plain
//! functions, so they are tested without PDFium.

use std::collections::BTreeMap;

use packing_engine::ids::{BatchId, CourierCode, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::names::NameSeparators;
use packing_engine::orders::shown_variation;
use packing_engine::record::{
    AccountCount, BatchSaved, ItemPick, LeftOutReason, OrderContent, SCHEMA, SavedFinding,
    SavedOrder, account_counts, order_units,
};
use packing_engine::sorting::{REST_CODE, REST_NAME};
use packing_engine::workflows::{Courier, courier_name};

use crate::PDFIUM_VERSION;
use crate::section::{Row, Section, count};
use crate::summary_pdf::SummaryFacts;
use crate::summary_view::{BatchInputs, InputFile, Ledger, Part, Pick, RuleGroup};

/// The header's counts: orders, how many of them share a label with one before, units and group PDFs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Counts {
    pub orders: usize,
    pub combined: usize,
    pub units: u32,
    pub groups: usize,
}

pub(crate) fn counts(record: &BatchSaved) -> Counts {
    let units = record
        .orders
        .iter()
        .map(|order| order_units(record, order))
        .sum();
    let combined = record.orders.iter().map(SavedOrder::combined).sum();
    Counts {
        orders: record.orders.len() + combined,
        combined,
        units,
        groups: record.outputs.iter().filter(|o| o.group.is_some()).count(),
    }
}

/// The units per item, so the variations of an item follow each other.
pub(crate) type PickTally = BTreeMap<PickItem, i64>;

/// An item to take from stock: its name and variation as the slip prints them, and its Seller SKU. The same name and variation with another SKU is another item.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PickItem {
    name: String,
    variant: String,
    sku: Option<String>,
}

impl PickItem {
    pub(crate) fn of(item: &ItemPick) -> PickItem {
        PickItem {
            name: item.name.clone(),
            variant: item.variant.clone(),
            sku: item.sku.clone(),
        }
    }
}

/// The units to take from stock per item (name, variation and Seller SKU) over the batches, sorted by
/// the name and variation they are shown with.
pub(crate) fn picks<'r>(
    records: impl IntoIterator<Item = &'r BatchSaved>,
    separators: &NameSeparators,
) -> Vec<Pick> {
    let mut tally = PickTally::new();
    tally_picks(&mut tally, records);
    pick_lines(tally, separators)
}

/// Add the units of the batches' orders to `tally`.
pub(crate) fn tally_picks<'r>(
    tally: &mut PickTally,
    records: impl IntoIterator<Item = &'r BatchSaved>,
) {
    for record in records {
        for order in &record.orders {
            for item in &record.contents[order.content as usize].items {
                *tally.entry(PickItem::of(item)).or_default() += i64::from(item.quantity);
            }
        }
    }
}

/// The tally as picks, sorted by the name and variation they are shown with, then by the whole ones.
pub(crate) fn pick_lines(tally: PickTally, separators: &NameSeparators) -> Vec<Pick> {
    let mut picks: Vec<Pick> = (tally.into_iter())
        .map(|(item, units)| Pick {
            units,
            name: separators.short_name(&item.name).to_string(),
            variant: shown_variation(&item.variant).to_string(),
            sku: item.sku,
        })
        .collect();
    picks.sort_by(|a, b| (&a.name, &a.variant).cmp(&(&b.name, &b.variant)));
    picks
}

/// One group PDF of the batch: its code and name, its counts, the order of its labels in words, and
/// its order contents in the order the group PDF prints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GroupSection {
    pub code: String,
    pub name: String,
    pub labels: usize,
    pub units: u32,
    /// The group's own label order, or the rule's: `Ship by A to Z`.
    pub label_order: String,
    pub contents: Vec<ContentRow>,
}

/// One order content of a group: its number in the group (`A-1`), its items, and its labels.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ContentRow {
    pub number: String,
    pub items: Vec<ItemLine>,
    pub labels: usize,
}

/// One item of an order content: its short name, its variation (empty for none), its
/// quantity and its Seller SKU, none when the slip prints none.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ItemLine {
    pub name: String,
    pub variant: String,
    pub quantity: u16,
    pub sku: Option<String>,
}

impl ItemLine {
    /// The items of an order content, a line each in their order.
    pub fn all(content: &OrderContent, separators: &NameSeparators) -> Vec<ItemLine> {
        content
            .items
            .iter()
            .map(|item| ItemLine {
                name: separators.short_name(&item.name).to_string(),
                variant: shown_variation(&item.variant).to_string(),
                quantity: item.quantity,
                sku: item.sku.clone(),
            })
            .collect()
    }

    /// An item with its name and variation as shown.
    #[cfg(test)]
    pub(crate) fn new(name: &str, variant: &str, sku: Option<&str>, quantity: u16) -> ItemLine {
        ItemLine {
            name: name.to_string(),
            variant: variant.to_string(),
            quantity,
            sku: sku.map(str::to_string),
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
pub(crate) fn group_sections(
    record: &BatchSaved,
    separators: &NameSeparators,
) -> Vec<GroupSection> {
    record
        .outputs
        .iter()
        .filter_map(|output| {
            let code = output.group.as_ref()?;
            let mut contents: Vec<(u16, usize)> = Vec::new();
            for order in record.orders.iter().filter(|order| &order.group == code) {
                match contents.last_mut() {
                    Some((content, labels)) if *content == order.content => *labels += 1,
                    _ => contents.push((order.content, 1)),
                }
            }
            let content = |at: u16| &record.contents[at as usize];
            let units = contents
                .iter()
                .map(|&(at, labels)| {
                    let items = &content(at).items;
                    let each: u32 = items.iter().map(|i| u32::from(i.quantity)).sum();
                    each * labels as u32
                })
                .sum();
            Some(GroupSection {
                code: code.clone(),
                name: group_name(record, code).to_string(),
                labels: contents.iter().map(|(_, labels)| labels).sum(),
                units,
                label_order: label_order(record, code),
                contents: contents
                    .iter()
                    .enumerate()
                    .map(|(index, &(at, labels))| ContentRow {
                        number: format!("{code}-{}", index + 1),
                        items: ItemLine::all(content(at), separators),
                        labels,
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
    let (app, couriers) = (of.app, of.names.couriers);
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
    let warnings = section("Warnings", warning_rows(record));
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

/// The errors and then the warnings that name no input, then how many stand under their input in
/// Inputs, errors first; *none* for neither.
fn warning_rows(record: &BatchSaved) -> Vec<Row> {
    let named = |findings: &[SavedFinding]| findings.iter().filter(|f| f.pdf.is_some()).count();
    let unnamed = |findings: &'_ [SavedFinding]| {
        findings
            .iter()
            .filter(|f| f.pdf.is_none())
            .map(|f| f.text.clone())
            .collect::<Vec<_>>()
    };
    let under = [
        (named(&record.errors), "error", "errors"),
        (named(&record.warnings), "warning", "warnings"),
    ]
    .into_iter()
    .filter(|(n, ..)| *n > 0)
    .map(|(n, one, many)| Row::new(format!("{} under Inputs", count(n, one, many))));
    let rows: Vec<Row> = unnamed(&record.errors)
        .into_iter()
        .map(|text| Row::new(format!("Error: {text}")))
        .chain(unnamed(&record.warnings).into_iter().map(Row::new))
        .chain(under)
        .collect();
    match rows.is_empty() {
        true => vec![Row::new("none")],
        false => rows,
    }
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
            .map(|input| {
                let labels = || record.orders.iter().filter(|o| o.pdf == input.pdf);
                let combined: usize = labels().map(SavedOrder::combined).sum();
                let naming = |findings: &[SavedFinding]| -> Vec<String> {
                    findings
                        .iter()
                        .filter(|f| f.pdf == Some(input.pdf))
                        .map(|f| f.text.clone())
                        .collect()
                };
                InputFile {
                    name: input.filename.clone(),
                    pages: input.page_count,
                    hash: input.sha256.short().to_string(),
                    shops: shops.get(&input.pdf).cloned().unwrap_or_default(),
                    orders: (labels().count() + combined) as u32,
                    combined: combined as u32,
                    left_out: left_out(record, Some(input.pdf)).total(),
                    warnings: naming(&record.warnings),
                    errors: naming(&record.errors),
                }
            })
            .collect(),
        ledger: ledger(record),
    }
}

/// Pages in no written copy, by why: a repeat's, an order's saved on an earlier batch, and pages
/// not read as labels.
#[derive(Clone, Copy, Default)]
struct LeftOut {
    repeats: u32,
    earlier: u32,
    unread: u32,
}

impl LeftOut {
    fn total(&self) -> u32 {
        self.repeats + self.earlier + self.unread
    }
}

/// The pages in no written copy, by why: of `pdf`, or of every input for none.
fn left_out(record: &BatchSaved, pdf: Option<PdfId>) -> LeftOut {
    let pages = |start: u16, end: u16| u32::from(end - start) + 1;
    let mine = |of: PdfId| pdf.is_none_or(|pdf| pdf == of);
    let mut left = LeftOut::default();
    for copy in record.left_out.iter().filter(|l| mine(l.pdf)) {
        match copy.reason {
            LeftOutReason::Repeat { .. } | LeftOutReason::RepeatNoneKept => {
                left.repeats += pages(copy.page_start, copy.page_end);
            }
            LeftOutReason::SavedEarlier { .. } => {
                left.earlier += pages(copy.page_start, copy.page_end);
            }
        }
    }
    left.unread = record
        .left_out_pages
        .iter()
        .filter(|l| mine(l.pdf))
        .map(|l| pages(l.page_start, l.page_end))
        .sum();
    left
}

/// Why pages were left out, each kind there is: `1 repeat, 2 not read`; empty for none.
fn left_out_kinds(left: LeftOut) -> String {
    [
        (left.repeats, "repeat", "repeats"),
        (left.earlier, "saved earlier", "saved earlier"),
        (left.unread, "not read", "not read"),
    ]
    .into_iter()
    .filter(|(n, ..)| *n > 0)
    .map(|(n, one, many)| count(n as usize, one, many))
    .collect::<Vec<_>>()
    .join(", ")
}

/// Each shop's name with its spaces kept from breaking: a name split over two lines reads as two shops.
fn unbroken(shops: &[String]) -> Vec<String> {
    shops
        .iter()
        .map(|shop| shop.replace(' ', "\u{a0}"))
        .collect()
}

/// A file's line under its name: its orders, then how many of them are combined, its pages left out and
/// how many errors and warnings name it, each only when there are any, as the screen counts them: `5
/// orders · 1 combined · 2 pages left out · 1 error · 29 warnings`, `1 order`.
fn input_line(file: &InputFile) -> String {
    let mut parts = vec![count(file.orders as usize, "order", "orders")];
    if file.combined > 0 {
        parts.push(format!("{} combined", file.combined));
    }
    if file.left_out > 0 {
        parts.push(format!(
            "{} left out",
            count(file.left_out as usize, "page", "pages")
        ));
    }
    if !file.errors.is_empty() {
        parts.push(count(file.errors.len(), "error", "errors"));
    }
    if !file.warnings.is_empty() {
        parts.push(count(file.warnings.len(), "warning", "warnings"));
    }
    parts.join(" · ")
}

/// The PDF's rows of a batch's inputs: each input with its pages and its short hash, under them its
/// orders and its pages left out, and each error and then each warning that names it; then the
/// ledger: in bold on a batch's own summary; plain under the bold line that names the batch on the
/// day summary.
pub(crate) fn input_rows(inputs: &BatchInputs) -> Vec<Row> {
    let ledger = Row::new(ledger_text(inputs.ledger));
    inputs
        .files
        .iter()
        .map(|file| {
            let row = Row::new(match file.shops.is_empty() {
                true => file.name.clone(),
                false => format!("{} · {}", file.name, unbroken(&file.shops).join(", ")),
            })
            .count(0, usize::from(file.pages), "page", "pages")
            .tail(file.hash.clone())
            .note(input_line(file));
            let errors = file.errors.iter().map(|e| format!("Error: {e}"));
            let warnings = file.warnings.iter().map(|w| format!("Warning: {w}"));
            errors.chain(warnings).fold(row, Row::note)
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

/// The labels per courier, by the courier's name in `couriers` (its code when the file no longer
/// names it), most first; the labels no clue named are *Unknown*, last.
pub(crate) fn courier_rows<'r>(
    orders: impl IntoIterator<Item = &'r SavedOrder>,
    couriers: &[Courier],
) -> Vec<Row> {
    let mut tally = CourierTally::new();
    tally_couriers(&mut tally, orders);
    courier_tally_rows(&tally, couriers)
}

/// The labels per courier code; `None` for the labels no clue named.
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
        .map(|(name, n)| Row::new(name).count(0, n, "label", "labels"))
        .collect()
}

/// Where the batch's pages went.
fn ledger(record: &BatchSaved) -> Ledger {
    let pages = |start: u16, end: u16| u32::from(end - start) + 1;
    let left = left_out(record, None);
    Ledger {
        read: record.inputs.iter().map(|i| u32::from(i.page_count)).sum(),
        written: record
            .orders
            .iter()
            .map(|o| pages(o.page_start, o.page_end))
            .sum(),
        repeats: left.repeats,
        earlier: left.earlier,
        unread: left.unread,
    }
}

/// `<read> pages read = <written> written + <left> left out`, then why in brackets, each kind there
/// is (`(1 repeat, 2 not read)`): the verifier reads the numbers back.
fn ledger_text(ledger: Ledger) -> String {
    let left = LeftOut {
        repeats: ledger.repeats,
        earlier: ledger.earlier,
        unread: ledger.unread,
    };
    let kinds = match left_out_kinds(left) {
        kinds if kinds.is_empty() => kinds,
        kinds => format!(" ({kinds})"),
    };
    format!(
        "{} pages read = {} written + {} left out{kinds}",
        ledger.read,
        ledger.written,
        left.total()
    )
}
