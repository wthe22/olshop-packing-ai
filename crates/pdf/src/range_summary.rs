//! The summary of several dates (range-summary.md), of every account or of one: each date's orders,
//! units and batches, then over every date the accounts, the couriers, the units per item and the
//! order contents. The dates are taken in one at a time and only their counts are kept, so a year of
//! dates holds no order in memory. Drawn in the summary PDF's layout; nothing reads it back.

use std::collections::BTreeMap;

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::record::{AccountCount, BatchSaved, account_counts};
use packing_engine::workflows::Courier;

use crate::day_summary::content::{ContentTally, content_rows, contents_part, tally_contents};
use crate::facts::{Row, Section, count};
use crate::summary_pdf::content::{
    CourierTally, PickTally, account_rows, counts as batch_counts, courier_tally_rows, pick_lines,
    tally_couriers, tally_picks,
};
use crate::summary_view::{DayRow, Part, SummaryView, Totals};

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
    /// Take in a date's live batches (on an account's summary, that account's part of each), dates
    /// oldest first. A batch without an order is not counted, nor a date without one.
    pub fn add_date(&mut self, date: Date, records: &[&BatchSaved], accounts: &[Account]) {
        let held: Vec<&BatchSaved> = records
            .iter()
            .copied()
            .filter(|record| !record.orders.is_empty())
            .collect();
        if held.is_empty() {
            return;
        }
        for each in account_counts(held.iter().copied(), accounts) {
            let (orders, units) = self.accounts.entry(each.account).or_default();
            *orders += each.orders;
            *units += each.units;
        }
        tally_couriers(
            &mut self.couriers,
            held.iter().flat_map(|record| &record.orders),
        );
        tally_picks(&mut self.picks, held.iter().copied());
        tally_contents(&mut self.contents, held.iter().copied());
        let counts: Vec<_> = held.iter().map(|record| batch_counts(record)).collect();
        self.days.push(DayRow {
            date,
            orders: counts.iter().map(|c| c.orders).sum(),
            units: counts.iter().map(|c| c.units).sum(),
            batches: held.len(),
        });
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
            count(self.days.len(), "day", "days"),
            count(totals.batches, "batch", "batches"),
        ]
        .join(" · ");
        SummaryView {
            title: format!(
                "Summary · {} · {} to {}",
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
