//! What the day summary prints, as text, from the date's live batches: the header's counts, each
//! batch with its groups as its Day card shows them, the couriers, the inputs, the day's picks and
//! the day's order contents. `once` holds the batches' records with each order in its newest batch alone,
//! which the day's own counts are made from. Plain functions, so they are tested without PDFium.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use packing_engine::names::NameSeparators;
use packing_engine::record::{BatchSaved, OrderContent};

use super::{DayBatch, DayFacts};
use packing_engine::record::account_counts;

use crate::section::{Row, Section, count};
use crate::summary_pdf::content::{
    ContentRow, ItemLine, account_rows, batch_inputs, counts as batch_counts, courier_rows,
    group_sections, picks as batch_picks,
};
use crate::summary_view::{Part, Pick, Totals};

/// The header's counts line: `729 orders · 801 units · 2 batches · 5 groups`.
pub(crate) fn header_counts(facts: &DayFacts<'_>, once: &[Cow<'_, BatchSaved>]) -> String {
    let totals = totals(facts, once);
    [
        count(totals.orders, "order", "orders"),
        count(totals.units as usize, "unit", "units"),
        count(totals.batches, "batch", "batches"),
        count(totals.groups, "group", "groups"),
    ]
    .join(" · ")
}

/// The day's orders, units, batches and group PDFs.
pub(crate) fn totals(facts: &DayFacts<'_>, once: &[Cow<'_, BatchSaved>]) -> Totals {
    let mut totals = Totals {
        batches: facts.batches.len(),
        ..Totals::default()
    };
    for record in once {
        let counts = batch_counts(record);
        totals.orders += counts.orders;
        totals.units += counts.units;
    }
    for batch in &facts.batches {
        totals.groups += batch_counts(batch.record).groups;
    }
    totals
}

/// Each batch, newest first, then the couriers of the whole day, then each batch's inputs with
/// its ledger, named by the batch's number.
/// `facts` is `whole` or one account's part of it; the inputs and ledgers are `whole`'s.
pub(crate) fn parts(
    facts: &DayFacts<'_>,
    whole: &DayFacts<'_>,
    once: &[Cow<'_, BatchSaved>],
) -> Vec<Part> {
    let records = || once.iter().map(AsRef::as_ref);
    let shown = |batch| facts.batches.iter().any(|b| b.record.batch == batch);
    let wholes = || {
        whole
            .batches
            .iter()
            .map(|batch| batch.record)
            .filter(move |record| shown(record.batch))
    };
    let section = |heading: &str, rows: Vec<Row>| Section {
        heading: heading.to_string(),
        right: None,
        rows,
    };
    let accounts = facts.account.is_none().then(|| {
        Part::Counts(section(
            "Accounts",
            account_rows(&account_counts(records(), facts.accounts)),
        ))
    });
    facts
        .batches
        .iter()
        .map(|batch| Part::Facts(batch_section(batch, facts.names.separators)))
        .chain(accounts)
        .chain([Part::Counts(section(
            "Couriers",
            courier_rows(
                records().flat_map(|record| &record.orders),
                facts.names.couriers,
            ),
        ))])
        .chain([Part::inputs(
            wholes()
                .map(|record| batch_inputs(record, Some(record.batch), facts.input_shops))
                .collect(),
        )])
        .collect()
}

/// A batch as its Day card: the batch, when it was saved and from how many files, and at the right its
/// orders, how many of them are combined into another's label, and its units; then each group with its
/// labels and its different order contents, one its label order splits counted once.
fn batch_section(batch: &DayBatch<'_>, separators: &NameSeparators) -> Section {
    let record = batch.record;
    let counts = batch_counts(record);
    let contents = |code: &str| {
        let of_group = record.orders.iter().filter(|order| order.group == code);
        of_group
            .map(|order| order.content)
            .collect::<BTreeSet<_>>()
            .len()
    };
    Section {
        heading: format!(
            "Batch {} · saved {} · {}",
            record.batch,
            batch.time,
            count(record.inputs.len(), "file", "files")
        ),
        right: Some(format!(
            "{} · {} combined · {}",
            count(counts.orders, "order", "orders"),
            counts.orders - counts.labels,
            count(counts.units as usize, "unit", "units")
        )),
        rows: group_sections(record, separators)
            .into_iter()
            .map(|group| {
                Row::new(group.name)
                    .key(format!("{}-{}", record.batch, group.code))
                    .count(0, group.labels, "label", "labels")
                    .count(1, contents(&group.code), "content", "contents")
            })
            .collect(),
    }
}

/// The units to take from stock per item over every batch of the day.
pub(crate) fn picks(facts: &DayFacts<'_>, once: &[Cow<'_, BatchSaved>]) -> Vec<Pick> {
    batch_picks(once.iter().map(AsRef::as_ref), facts.names.separators)
}

/// An order content's lines as (display name, quantity).
type Lines = Vec<(String, u16)>;

/// Each order content of the day once, over every batch and group, numbered from 1, with its
/// labels: how many labels are one item, two of it, or a mix. Most labels first; among contents
/// with as many labels, the one-line ones by display name and then quantity, then the mixed ones by
/// their lines.
pub(crate) fn order_contents(
    facts: &DayFacts<'_>,
    once: &[Cow<'_, BatchSaved>],
) -> Vec<ContentRow> {
    let mut tally = ContentTally::new();
    tally_contents(&mut tally, once.iter().map(AsRef::as_ref));
    content_rows(&tally, facts.names.separators)
}

/// The labels of each order content over some batches.
pub(crate) type ContentTally = BTreeMap<OrderContent, usize>;

pub(crate) fn tally_contents<'r>(
    tally: &mut ContentTally,
    records: impl IntoIterator<Item = &'r BatchSaved>,
) {
    for record in records {
        for order in &record.orders {
            let content = &record.contents[order.content as usize];
            match tally.get_mut(content) {
                Some(labels) => *labels += 1,
                None => {
                    tally.insert(content.clone(), 1);
                }
            }
        }
    }
}

/// The rows of [`order_contents`] from a tally.
pub(crate) fn content_rows(tally: &ContentTally, separators: &NameSeparators) -> Vec<ContentRow> {
    let mut contents: Vec<(Lines, &OrderContent, usize)> = tally
        .iter()
        .map(|(content, &labels)| {
            let lines = content
                .items
                .iter()
                .map(|item| {
                    (
                        separators.display_name(&item.name, &item.variant),
                        item.quantity,
                    )
                })
                .collect();
            (lines, content, labels)
        })
        .collect();
    contents.sort_by(|(a, _, a_labels), (b, _, b_labels)| {
        b_labels
            .cmp(a_labels)
            .then_with(|| (a.len() > 1, a).cmp(&(b.len() > 1, b)))
    });
    contents
        .into_iter()
        .enumerate()
        .map(|(index, (_, content, labels))| ContentRow {
            number: (index + 1).to_string(),
            items: ItemLine::all(content, separators),
            labels,
        })
        .collect()
}

/// The order contents under their bar; none when there are none.
pub(crate) fn contents_part(rows: Vec<ContentRow>) -> Option<Part> {
    (!rows.is_empty()).then(|| Part::Contents {
        heading: "Order contents".to_string(),
        right: contents_counts(&rows),
        label_order: None,
        rows,
    })
}

/// The order contents' bar's counts: `3 contents · 6 labels`.
pub(crate) fn contents_counts(contents: &[ContentRow]) -> String {
    format!(
        "{} · {}",
        count(contents.len(), "content", "contents"),
        count(
            contents.iter().map(|row| row.labels).sum(),
            "label",
            "labels"
        )
    )
}
