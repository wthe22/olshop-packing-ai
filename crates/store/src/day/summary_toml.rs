//! `summary.toml`: every count a summary shows, so the panel reads it alone and Stats with each
//! order content's items from `order-contents.csv`. Kept for speed: counted from the date's other
//! files by every change that writes them, and by a reader that finds it missing, which writes
//! nothing. An input and a shop count their orders and their labels, fewer when one label is for
//! several orders; the rest counts labels. A file of 1.0 counts labels alone, as `order_count`.
//! A file of 0.11.0-alpha.4 to alpha.6 still holds each content's items: they are passed over, and
//! the next change of the date writes it without them.

use std::collections::BTreeMap;

use jiff::civil::Date;
use packing_engine::ids::CourierCode;
use packing_engine::record::{BatchSaved, ItemPick, OrderContent, SavedOrder};
use packing_engine::schema::{Schema, SchemaFit};
use serde::{Deserialize, Serialize};

use super::numbered::Numbered;
use super::texts::summary_of;
use super::{DAY_TOML, SUMMARY_TOML, read_day_head};
use crate::StoreError;
use crate::date::{DateFiles, DateFolder, read_text};

pub const SUMMARY_TOML_SCHEMA: Schema = Schema::new(1, 1);

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SummaryToml {
    pub schema: String,
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub batches: Numbered<BatchSummary>,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BatchSummary {
    #[serde(default, skip_serializing_if = "Numbered::is_empty")]
    pub inputs: Numbered<InputSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shops: Vec<ShopSummary>,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InputSummary {
    pub order_count: u16,
    #[serde(default)]
    pub label_count: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shops: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<PageCount>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<PageCount>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageCount {
    #[serde(rename = "type")]
    pub kind: String,
    pub page_count: u16,
}

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ShopSummary {
    pub shop: String,
    pub order_count: u16,
    #[serde(default)]
    pub label_count: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earliest_ship_by_date: Option<Date>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_ship_by_date: Option<Date>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub couriers: Vec<CourierCount>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picking_list: Vec<ItemPick>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<GroupSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<PageCount>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct CourierCount {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub courier_code: Option<CourierCode>,
    #[serde(alias = "order_count")]
    pub label_count: u16,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupSummary {
    pub code: String,
    pub name: String,
    #[serde(alias = "order_count")]
    pub label_count: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order_contents: Vec<ContentSummary>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct ContentSummary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content_id: Option<u16>,
    #[serde(alias = "order_count")]
    pub label_count: u16,
    pub first_output_page: u16,
}

impl ShopSummary {
    /// The shop's name; none for the orders with no sender, which the file names `""`.
    pub fn name(&self) -> Option<&str> {
        Some(self.shop.as_str()).filter(|name| !name.is_empty())
    }
}

impl SummaryToml {
    /// The labels printed on the date.
    pub fn label_count(&self) -> usize {
        (self.batches.0.iter())
            .flat_map(|(_, batch)| &batch.inputs.0)
            .map(|(_, input)| usize::from(input.label_count))
            .sum()
    }
}

/// What a batch's summary is counted from: its record, its contents' IDs, the type of each page
/// left out and the types of each page's other problems, by input and page.
pub(super) struct BatchFacts<'a> {
    pub saved: &'a BatchSaved,
    pub content_ids: &'a [u16],
    pub left_out: &'a BTreeMap<(u8, u16), String>,
    pub problems: &'a BTreeMap<(u8, u16), Vec<String>>,
}

pub(super) fn batch_summary(facts: &BatchFacts<'_>) -> BatchSummary {
    let saved = facts.saved;
    let mut inputs = Vec::new();
    for input in &saved.inputs {
        let pdf = input.pdf.get();
        let orders = || saved.orders.iter().filter(|order| order.pdf == input.pdf);
        let mut shops: Vec<String> = orders().filter_map(|order| order.shop.clone()).collect();
        shops.sort();
        shops.dedup();
        let left_out = counts(
            (facts.left_out.iter())
                .filter(|((at, _), _)| *at == pdf)
                .map(|(_, kind)| kind.as_str()),
        );
        let problems = counts(
            (facts.problems.iter())
                .filter(|((at, _), _)| *at == pdf)
                .flat_map(|(_, kinds)| dedup(kinds)),
        );
        inputs.push((
            u16::from(pdf),
            InputSummary {
                order_count: count(orders().map(SavedOrder::order_count).sum()),
                label_count: count(orders().count()),
                shops,
                left_out,
                problems,
            },
        ));
    }
    BatchSummary {
        inputs: Numbered(inputs),
        shops: shop_summaries(facts),
    }
}

fn shop_summaries(facts: &BatchFacts<'_>) -> Vec<ShopSummary> {
    let saved = facts.saved;
    let mut names: Vec<String> = (saved.orders.iter())
        .map(|order| order.shop.clone().unwrap_or_default())
        .chain(
            saved
                .left_out
                .iter()
                .map(|left| left.read.shop.clone().unwrap_or_default()),
        )
        .collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .map(|shop| {
            let of_shop = |name: &Option<String>| name.as_deref().unwrap_or_default() == shop;
            let orders: Vec<usize> = (0..saved.orders.len())
                .filter(|&at| of_shop(&saved.orders[at].shop))
                .collect();
            let content = |at: usize| &saved.contents[usize::from(saved.orders[at].content)];
            let dates = || {
                orders
                    .iter()
                    .filter_map(|&at| saved.orders[at].ship_by_date)
            };
            let left_out = counts(
                (saved.left_out.iter())
                    .filter(|left| of_shop(&left.read.shop))
                    .flat_map(|left| {
                        (left.page_start..=left.page_end)
                            .filter_map(|page| facts.left_out.get(&(left.pdf.get(), page)))
                    })
                    .map(String::as_str),
            );
            ShopSummary {
                order_count: count(
                    (orders.iter())
                        .map(|&at| saved.orders[at].order_count())
                        .sum(),
                ),
                label_count: count(orders.len()),
                earliest_ship_by_date: dates().min(),
                latest_ship_by_date: dates().max(),
                couriers: couriers(orders.iter().map(|&at| &saved.orders[at].courier)),
                picking_list: picking_list(orders.iter().map(|&at| content(at))),
                groups: groups(facts, &orders),
                left_out,
                shop,
            }
        })
        .collect()
}

/// The groups that hold any of `orders` (indexes into the batch's orders, in printing order), each
/// with its runs of one content in printing order.
fn groups(facts: &BatchFacts<'_>, orders: &[usize]) -> Vec<GroupSummary> {
    let saved = facts.saved;
    let mut groups: Vec<GroupSummary> = Vec::new();
    let mut output_page: BTreeMap<&str, u16> = BTreeMap::new();
    let mut last: Option<usize> = None;
    for (at, order) in saved.orders.iter().enumerate() {
        let page = output_page.entry(order.group.as_str()).or_insert(1);
        let first_output_page = *page;
        *page += order.page_end - order.page_start + 1;
        if !orders.contains(&at) {
            last = None;
            continue;
        }
        if groups.last().is_none_or(|group| group.code != order.group) {
            let name = (saved.sort_rule.label_groups.iter())
                .find(|group| group.code == order.group)
                .map_or_else(|| order.group.clone(), |group| group.name.clone());
            groups.push(GroupSummary {
                code: order.group.clone(),
                name,
                label_count: 0,
                order_contents: Vec::new(),
            });
            last = None;
        }
        let group = groups.last_mut().expect("pushed");
        group.label_count += 1;
        let content = usize::from(order.content);
        match (last, group.order_contents.last_mut()) {
            (Some(previous), Some(run))
                if previous + 1 == at && saved.orders[previous].content == order.content =>
            {
                run.label_count += 1;
            }
            _ => group.order_contents.push(ContentSummary {
                content_id: content_id(&saved.contents[content], facts.content_ids[content]),
                label_count: 1,
                first_output_page,
            }),
        }
        last = Some(at);
    }
    groups
}

/// A content's ID; none for a content with no items, which `order-contents.csv` cannot hold.
pub(super) fn content_id(content: &OrderContent, id: u16) -> Option<u16> {
    (!content.items.is_empty()).then_some(id)
}

fn couriers<'a>(of: impl Iterator<Item = &'a Option<CourierCode>>) -> Vec<CourierCount> {
    let mut counted: BTreeMap<Option<&CourierCode>, u16> = BTreeMap::new();
    for courier in of {
        *counted.entry(courier.as_ref()).or_default() += 1;
    }
    let mut couriers: Vec<CourierCount> = counted
        .into_iter()
        .map(|(courier, label_count)| CourierCount {
            courier_code: courier.cloned(),
            label_count,
        })
        .collect();
    couriers.sort_by_key(|a| std::cmp::Reverse(a.label_count));
    couriers
}

fn picking_list<'a>(contents: impl Iterator<Item = &'a OrderContent>) -> Vec<ItemPick> {
    let mut units: BTreeMap<(&str, &str, Option<&str>), u16> = BTreeMap::new();
    for item in contents.flat_map(|content| &content.items) {
        let key = (
            item.name.as_str(),
            item.variant.as_str(),
            item.sku.as_deref(),
        );
        let held = units.entry(key).or_default();
        *held = held.saturating_add(item.quantity);
    }
    units
        .into_iter()
        .map(|((name, variant, sku), quantity)| ItemPick {
            name: name.to_string(),
            variant: variant.to_string(),
            quantity,
            sku: sku.map(str::to_string),
        })
        .collect()
}

/// Each kind with how many times it is met, in the order first met.
fn counts<'a>(kinds: impl Iterator<Item = &'a str>) -> Vec<PageCount> {
    let mut counted: Vec<PageCount> = Vec::new();
    for kind in kinds {
        match counted.iter_mut().find(|count| count.kind == kind) {
            Some(count) => count.page_count += 1,
            None => counted.push(PageCount {
                kind: kind.to_string(),
                page_count: 1,
            }),
        }
    }
    counted
}

/// Each kind once: a page carrying a kind twice counts once.
fn dedup(kinds: &[String]) -> Vec<&str> {
    let mut seen: Vec<&str> = Vec::new();
    for kind in kinds {
        if !seen.contains(&kind.as_str()) {
            seen.push(kind);
        }
    }
    seen
}

fn count(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

pub(super) fn text_of(summary: &SummaryToml) -> String {
    toml::to_string(summary).expect("plain TOML")
}

/// The file read; none when it does not, or is of an X this copy does not know.
pub fn read_summary(text: &str) -> Option<SummaryToml> {
    let mut summary: SummaryToml = toml::from_str(text).ok()?;
    let schema = Schema::parse(&summary.schema)?;
    if schema == Schema::new(1, 0) {
        for (_, batch) in &mut summary.batches.0 {
            for (_, input) in &mut batch.inputs.0 {
                input.label_count = input.order_count;
            }
            for shop in &mut batch.shops {
                shop.label_count = shop.order_count;
            }
        }
    }
    (SUMMARY_TOML_SCHEMA.fit(schema) == SchemaFit::Reads).then_some(summary)
}

/// A date's summary: its `summary.toml`, or, when that is missing or is not read, counted from
/// the date's files as a change would write it, writing nothing. None for a date without
/// `day.toml`, or whose `day.toml` (or, counted, another file) is damaged.
pub fn read_date_summary(folder: &DateFolder) -> Result<Option<SummaryToml>, StoreError> {
    let dir = folder.dir();
    let Some(day) = read_text(&dir.join(DAY_TOML))? else {
        return Ok(None);
    };
    if read_day_head(folder.date(), &day).is_err() {
        return Ok(None);
    }
    if let Some(summary) = read_text(&dir.join(SUMMARY_TOML))?
        .as_deref()
        .and_then(read_summary)
    {
        return Ok(Some(summary));
    }
    let files = DateFiles::read(folder)?;
    Ok(files.damage().is_none().then(|| summary_of(files.day())))
}
