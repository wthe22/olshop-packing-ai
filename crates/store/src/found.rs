//! The orders of one date as Search finds them (search.md): each order of a live batch with the
//! fields a filter reads, where it is in its group PDF and its trace back to the input page. Search
//! reads a date's files when asked; nothing of them is kept.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use jiff::civil::Date;
use packing_engine::accounts::{Account, account_of_shop};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::names::Names;
use packing_engine::record::{Datetime, ItemPick, SavedOrder};
use packing_engine::rules::{Condition, FilterFields, FilterLine, evaluate_filter};

use crate::day::{Day, LiveBatch};
use crate::inputs::input_name;

/// One saved order as Search finds it.
#[derive(Clone, Debug, PartialEq)]
pub struct FoundOrder {
    pub date: Date,
    pub batch: BatchId,
    /// Its batch's last save, as the Day screen's *saved 09:12*.
    pub batch_time: Datetime,
    pub order: SavedOrder,
    /// Its content's items, in their order.
    pub items: Vec<ItemPick>,
    /// Its group's name in the batch's sort rule.
    pub group_name: String,
    /// The group PDF that holds it.
    pub file: String,
    /// That group PDF is ticked *Printed*.
    pub ticked: bool,
    /// The pages it fills in that group PDF, counted from 1.
    pub file_pages: RangeInclusive<u16>,
    /// The name its input had when it was chosen.
    pub input: String,
    /// The short hash of that input, the one its file name carries.
    pub input_hash: String,
    /// That input's file in the date folder, `{batch} Input {pdf} {short hash}.pdf`.
    pub stored_input: String,
    /// A newer live batch of the date saved the order again, its shipping changed: this label is
    /// not the one to print.
    pub saved_again: Option<BatchId>,
}

impl FoundOrder {
    /// The account that lists its shop in `accounts` now.
    pub fn account<'a>(&self, accounts: &'a [Account]) -> &'a str {
        account_of_shop(self.order.shop.as_deref(), accounts)
    }
}

/// An indexed order with the account its shop has now, as a filter reads it.
struct Filtered<'a> {
    order: &'a FoundOrder,
    account: &'a str,
}

impl FilterFields for Filtered<'_> {
    fn lines(&self) -> Vec<FilterLine<'_>> {
        self.order
            .items
            .iter()
            .map(|item| FilterLine {
                name: &item.name,
                variation: &item.variant,
                seller_sku: item.sku.as_deref().unwrap_or_default(),
                quantity: i64::from(item.quantity),
            })
            .collect()
    }

    fn courier(&self) -> &str {
        let order = &self.order.order;
        order.courier.as_ref().map_or("", |code| code.as_str())
    }

    fn order_id(&self) -> &str {
        self.order.order.order_id.as_str()
    }

    fn other_order_ids(&self) -> &[OrderId] {
        &self.order.order.other_ids.ids
    }

    fn tracking_id(&self) -> &str {
        let order = &self.order.order;
        order.tracking_id.as_ref().map_or("", |id| id.as_str())
    }

    fn ship_by(&self) -> Option<Date> {
        self.order.order.ship_by_date
    }

    fn account(&self) -> &str {
        self.account
    }

    fn shop(&self) -> &str {
        self.order.order.shop.as_deref().unwrap_or_default()
    }

    fn address(&self) -> String {
        self.order.order.area.joined()
    }
}

/// The orders of a date's live batches, batch by batch in printing order; an order a newer batch
/// saved again names it.
pub fn orders_of(day: &Day) -> Vec<FoundOrder> {
    let mut orders: Vec<FoundOrder> = day
        .live
        .iter()
        .flat_map(|(batch, live)| found(day.date, *batch, live))
        .collect();
    let newest: BTreeMap<OrderId, BatchId> = orders
        .iter()
        .map(|order| (order.order.order_id.clone(), order.batch))
        .collect();
    for order in &mut orders {
        let latest = newest[&order.order.order_id];
        order.saved_again = (latest != order.batch).then_some(latest);
    }
    orders
}

/// The orders of a date that `filter` matches, in printing order. `names` names the couriers and the
/// items the filter compares, `accounts` each order's account.
pub fn matching(
    day: &Day,
    filter: &Condition,
    names: Names<'_>,
    accounts: &[Account],
) -> Vec<FoundOrder> {
    orders_of(day)
        .into_iter()
        .filter(|order| {
            let account = order.account(accounts);
            evaluate_filter(filter, &Filtered { order, account }, names)
        })
        .collect()
}

/// The orders of a date that are `wanted`, each as the newest live batch that holds it saved it.
pub fn printed(day: &Day, wanted: impl Fn(&SavedOrder) -> bool) -> Vec<FoundOrder> {
    let mut held = day.live.values().flat_map(|live| &live.saved.orders);
    if !held.any(&wanted) {
        return Vec::new();
    }
    let mut orders = orders_of(day);
    orders.retain(|order| order.saved_again.is_none() && wanted(&order.order));
    orders
}

/// The order of a date whose label is `order_id`'s, as the newest live batch that holds it saved it.
pub fn find(day: &Day, order_id: &OrderId) -> Option<FoundOrder> {
    printed(day, |order| order.is_of(order_id)).pop()
}

/// The orders of a batch; they are in printing order, so each one's pages in its group PDF follow
/// the pages of the orders of its group before it.
fn found(date: Date, batch: BatchId, live: &LiveBatch) -> Vec<FoundOrder> {
    let saved = &live.saved;
    let mut written: BTreeMap<&str, u16> = BTreeMap::new();
    saved
        .orders
        .iter()
        .map(|order| {
            let before = written.entry(order.group.as_str()).or_default();
            let first = *before + 1;
            *before += order.page_end - order.page_start + 1;
            (order, first..=*before)
        })
        .map(|(order, file_pages)| FoundOrder {
            date,
            batch,
            batch_time: live.modify_time.clone(),
            items: saved
                .contents
                .get(order.content as usize)
                .map(|content| content.items.clone())
                .unwrap_or_default(),
            group_name: saved
                .sort_rule
                .label_groups
                .iter()
                .find(|group| group.code == order.group)
                .map_or_else(String::new, |group| group.name.clone()),
            file: saved
                .outputs
                .iter()
                .find(|output| output.group.as_deref() == Some(order.group.as_str()))
                .map_or_else(String::new, |output| output.file.clone()),
            file_pages,
            ticked: live.printed.contains(&order.group),
            input: saved
                .inputs
                .iter()
                .find(|input| input.pdf == order.pdf)
                .map_or_else(String::new, |input| input.filename.clone()),
            input_hash: saved
                .inputs
                .iter()
                .find(|input| input.pdf == order.pdf)
                .map_or_else(String::new, |input| input.sha256.short().to_string()),
            stored_input: saved
                .inputs
                .iter()
                .find(|input| input.pdf == order.pdf)
                .map_or_else(String::new, |input| {
                    input_name(batch, input.pdf, &input.sha256)
                }),
            order: order.clone(),
            saved_again: None,
        })
        .collect()
}
