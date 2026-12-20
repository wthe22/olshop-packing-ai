//! The summary of several dates (range-summary.md), of every account or of one: each date's orders,
//! units and batches, then over every date the accounts, the couriers, the units per item and the
//! order contents. The dates are taken in one at a time, each as its shops' counts, and only the
//! counts are kept, so a year of dates holds no order in memory. Drawn in the summary PDF's layout;
//! nothing reads it back.

use std::collections::BTreeMap;

use jiff::civil::Date;
use packing_engine::ids::CourierCode;
use packing_engine::orders::{short_name, shown_variation};
use packing_engine::record::{AccountCount, OrderContent};
use packing_engine::workflows::Courier;

use crate::day_summary::content::{ContentTally, content_rows, contents_part};
use crate::facts::{Row, Section, count};
use crate::summary_pdf::content::{
    CourierTally, PickTally, account_rows, courier_tally_rows, pick_lines,
};
use crate::summary_view::{DayRow, Part, SummaryView, Totals};

/// One shop's orders in a live batch of a date: the account that lists the shop, and its orders,
/// by courier and by content.
#[derive(Debug)]
pub struct ShopOrders {
    pub account: String,
    pub orders: usize,
    /// The orders of each courier code; none: the orders no clue named.
    pub couriers: Vec<(Option<CourierCode>, usize)>,
    /// The orders of each content; a content may come more than once.
    pub contents: Vec<(OrderContent, usize)>,
}

impl ShopOrders {
    fn units(&self) -> u32 {
        (self.contents.iter())
            .map(|(content, orders)| {
                let each: u32 = content.items.iter().map(|i| u32::from(i.quantity)).sum();
                each * *orders as u32
            })
            .sum()
    }
}

/// What a summary of several dates is of.
pub struct RangeFacts<'a> {
    /// The first and the last date it covers.
    pub from: Date,
    pub to: Date,
    /// The account whose summary this is; none: all accounts.
    pub account: Option<&'a str>,
    /// The couriers of `packing-workflows.toml`, which name the records' courier codes.
    pub couriers: &'a [Courier],
}

/// The counts of the dates taken in so far.
#[derive(Debug, Default)]
pub struct RangeTally {
    days: Vec<DayRow>,
    /// Each account's orders and units.
    accounts: BTreeMap<String, (usize, u32)>,
    couriers: CourierTally,
    picks: PickTally,
    contents: ContentTally,
}

impl RangeTally {
    /// Take in a date's live batches, each as its shops (on an account's summary, that account's
    /// shops), dates oldest first. A shop without an order is not counted, nor a batch or a date
    /// without one.
    pub fn add_date(&mut self, date: Date, batches: Vec<Vec<ShopOrders>>) {
        let held: Vec<Vec<ShopOrders>> = (batches.into_iter())
            .map(|shops| shops.into_iter().filter(|shop| shop.orders > 0).collect())
            .filter(|shops: &Vec<ShopOrders>| !shops.is_empty())
            .collect();
        if held.is_empty() {
            return;
        }
        let mut day = DayRow {
            date,
            orders: 0,
            units: 0,
            batches: held.len(),
        };
        for shop in held.into_iter().flatten() {
            let units = shop.units();
            day.orders += shop.orders;
            day.units += units;
            self.add_shop(shop, units);
        }
        self.days.push(day);
    }

    fn add_shop(&mut self, shop: ShopOrders, units: u32) {
        let (orders, all_units) = self.accounts.entry(shop.account).or_default();
        *orders += shop.orders;
        *all_units += units;
        for (courier, orders) in shop.couriers {
            *self.couriers.entry(courier).or_default() += orders;
        }
        for (content, orders) in shop.contents {
            for item in &content.items {
                let key = (
                    short_name(&item.name).to_string(),
                    shown_variation(&item.variant).to_string(),
                    item.name.clone(),
                    item.variant.clone(),
                );
                *self.picks.entry(key).or_default() += i64::from(item.quantity) * orders as i64;
            }
            *self.contents.entry(content).or_default() += orders;
        }
    }

    /// The summary as its parts: the dates, the accounts (on the summary of all accounts), the
    /// couriers, the units per item and the order contents. No date with an order: no part.
    pub fn view(self, facts: &RangeFacts<'_>) -> SummaryView {
        let totals = Totals {
            orders: self.days.iter().map(|day| day.orders).sum(),
            units: self.days.iter().map(|day| day.units).sum(),
            batches: self.days.iter().map(|day| day.batches).sum(),
            groups: 0,
        };
        let counts = [
            count(totals.orders, "order", "orders"),
            count(totals.units as usize, "unit", "units"),
            count(totals.batches, "batch", "batches"),
        ]
        .join(" · ");
        SummaryView {
            title: format!(
                "Stats · {} · {} to {}",
                facts.account.unwrap_or("All accounts"),
                facts.from,
                facts.to
            ),
            counts,
            totals,
            parts: match self.days.is_empty() {
                true => Vec::new(),
                false => self.parts(facts),
            },
            shares: true,
        }
    }

    fn parts(self, facts: &RangeFacts<'_>) -> Vec<Part> {
        let section = |heading: &str, rows: Vec<Row>| Section {
            heading: heading.to_string(),
            right: None,
            rows,
        };
        let accounts = facts.account.is_none().then(|| {
            Part::Counts(section(
                "Accounts",
                account_rows(&account_list(self.accounts)),
            ))
        });
        [Part::Days {
            heading: "Orders per day".to_string(),
            rows: self.days,
        }]
        .into_iter()
        .chain(accounts)
        .chain([Part::Counts(section(
            "Couriers",
            courier_tally_rows(&self.couriers, facts.couriers),
        ))])
        .chain(Part::picks("Items (units packed)", pick_lines(self.picks)))
        .chain(contents_part(content_rows(&self.contents)))
        .collect()
    }
}

/// The accounts' counts, most orders first, then by name, as one date's are.
fn account_list(accounts: BTreeMap<String, (usize, u32)>) -> Vec<AccountCount> {
    let mut list: Vec<AccountCount> = accounts
        .into_iter()
        .map(|(account, (orders, units))| AccountCount {
            account,
            orders,
            units,
        })
        .collect();
    list.sort_by(|a, b| b.orders.cmp(&a.orders).then(a.account.cmp(&b.account)));
    list
}

/// The dates as the PDF prints them: `Mon, 7 Dec 2026 · 2 batches`, their orders and units.
pub(crate) fn days_section(heading: &str, rows: &[DayRow]) -> Section {
    Section {
        heading: heading.to_string(),
        right: None,
        rows: rows
            .iter()
            .map(|day| {
                Row::new(format!(
                    "{} · {}",
                    day.date.strftime("%a, %-d %b %Y"),
                    count(day.batches, "batch", "batches")
                ))
                .count(0, day.orders, "order", "orders")
                .count(1, day.units as usize, "unit", "units")
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests;
