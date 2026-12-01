//! Each date's summary (accounts.md, *Listing and opening dates*), read from its `day.toml` alone:
//! its number of orders, its live inputs, which tell an archived date, and its reprints. The panel
//! lists every date and Search marks a reprinted order from them without reading any date's orders.
//! Each date's orders per shop are counted from its orders apart, after every `day.toml` is read,
//! for the Accounts screen's dates.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;
use packing_engine::accounts::{Account, account_of_shop};
use packing_engine::ids::{BatchId, OrderId};

use crate::StoreError;
use crate::archive::is_archived;
use crate::date::{DateFiles, DateFolder, missing_day_toml, read_text};
use crate::dates::dates;
use crate::day::{DAY_TOML, Damage, Day, Reprint, read_day_head};
use crate::inputs::live_inputs;

/// A reprint that printed an order again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReprintMark {
    /// The date the reprint was made on.
    pub date: Date,
    pub number: u8,
}

/// A date's orders of one account: how many, and in how many batches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountDate {
    pub date: Date,
    pub orders: usize,
    pub batches: usize,
}

/// The saved orders of one shop on a date, and the batches that hold them.
#[derive(Clone, Debug, Default, PartialEq)]
struct ShopOrders {
    orders: usize,
    batches: BTreeSet<BatchId>,
}

/// A date's saved orders by the shop on their labels; `None` for a label without a sender.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DateShops(BTreeMap<Option<String>, ShopOrders>);

impl DateShops {
    /// The shops of a date's live batches.
    pub fn of(day: &Day) -> Self {
        let mut shops = BTreeMap::<Option<String>, ShopOrders>::new();
        for (batch, live) in &day.live {
            for order in &live.saved.orders {
                let shop = shops.entry(order.shop.clone()).or_default();
                shop.orders += 1;
                shop.batches.insert(*batch);
            }
        }
        DateShops(shops)
    }

    /// Read a date's files and count its orders; a damaged date has none.
    pub fn read(data_dir: &Path, date: Date) -> Result<Self, StoreError> {
        let files = DateFiles::read(&DateFolder::new(data_dir, date), false)?;
        Ok(match files.damage() {
            Some(_) => DateShops::default(),
            None => DateShops::of(files.day()),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
struct DateSummary {
    orders: usize,
    /// The file names of its live batches' inputs.
    live_inputs: Vec<String>,
    reprints: Vec<Reprint>,
    /// `None` until its orders are counted.
    shops: Option<DateShops>,
}

/// The summary of every date of the data folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summaries {
    dates: BTreeMap<Date, DateSummary>,
    /// The dates whose `day.toml` is damaged: named in the panel.
    pub damaged: BTreeMap<Date, Damage>,
}

impl Summaries {
    /// Read every date's `day.toml`, telling `read` how many of how many dates are read after each.
    pub fn build(data_dir: &Path, mut read: impl FnMut(usize, usize)) -> Result<Self, StoreError> {
        let mut summaries = Summaries::default();
        let all = dates(data_dir)?;
        for (done, date) in all.iter().enumerate() {
            summaries.take_in(data_dir, *date)?;
            read(done + 1, all.len());
        }
        Ok(summaries)
    }

    /// Read a date's `day.toml` again: it came, went or changed on disk. Its shops are to be counted
    /// again.
    pub fn take_in(&mut self, data_dir: &Path, date: Date) -> Result<(), StoreError> {
        let dir = DateFolder::new(data_dir, date).dir().to_path_buf();
        let read = match read_text(&dir.join(DAY_TOML))? {
            Some(text) => read_day_head(date, &text).map(Some),
            None => missing_day_toml(&dir).map_or(Ok(None), Err),
        };
        match read {
            Ok(Some((day, orders))) => self.put(&day, orders, None),
            Ok(None) => {
                self.dates.remove(&date);
                self.damaged.remove(&date);
            }
            Err(damage) => {
                self.dates.remove(&date);
                self.damaged.insert(date, damage);
            }
        }
        Ok(())
    }

    /// A date as a commit left it.
    pub fn refresh(&mut self, day: &Day) {
        let orders = day.live.values().map(|live| live.saved.orders.len()).sum();
        self.put(day, orders, Some(DateShops::of(day)));
    }

    fn put(&mut self, day: &Day, orders: usize, shops: Option<DateShops>) {
        self.damaged.remove(&day.date);
        self.dates.insert(
            day.date,
            DateSummary {
                orders,
                live_inputs: live_inputs(day),
                reprints: day.reprints.clone(),
                shops,
            },
        );
    }

    /// The dates whose shops are not counted yet, newest first.
    pub fn uncounted(&self) -> Vec<Date> {
        self.dates
            .iter()
            .rev()
            .filter(|(_, summary)| summary.shops.is_none())
            .map(|(date, _)| *date)
            .collect()
    }

    /// A date's shops as counted; kept only while the date has none counted, as a commit counted
    /// them anew while they were read.
    pub fn count(&mut self, date: Date, shops: DateShops) {
        if let Some(summary) = self.dates.get_mut(&date) {
            summary.shops.get_or_insert(shops);
        }
    }

    /// The dates with saved orders of `account`, newest first: the orders of the shops `accounts`
    /// list for it now. A date whose shops are not counted is left out.
    pub fn account_dates(&self, account: &str, accounts: &[Account]) -> Vec<AccountDate> {
        self.dates
            .iter()
            .rev()
            .filter_map(|(date, summary)| {
                let mut orders = 0;
                let mut batches = BTreeSet::<BatchId>::new();
                for (shop, counted) in &summary.shops.as_ref()?.0 {
                    if account_of_shop(shop.as_deref(), accounts) == account {
                        orders += counted.orders;
                        batches.extend(&counted.batches);
                    }
                }
                (orders > 0).then_some(AccountDate {
                    date: *date,
                    orders,
                    batches: batches.len(),
                })
            })
            .collect()
    }

    /// The number of saved orders of each date that has any.
    pub fn counts(&self) -> BTreeMap<Date, usize> {
        self.dates
            .iter()
            .filter(|(_, summary)| summary.orders > 0)
            .map(|(date, summary)| (*date, summary.orders))
            .collect()
    }

    /// The dates of the data folder that are archived, as their folders are now.
    pub fn archived_dates(&self, data_dir: &Path) -> BTreeSet<Date> {
        self.dates
            .iter()
            .filter(|(date, summary)| {
                is_archived(
                    DateFolder::new(data_dir, **date).dir(),
                    &summary.live_inputs,
                )
            })
            .map(|(date, _)| *date)
            .collect()
    }

    /// Every reprint that printed the order of `order_id` again, oldest first.
    pub fn reprints_of(&self, order_id: &OrderId) -> Vec<ReprintMark> {
        self.dates
            .iter()
            .flat_map(|(date, summary)| summary.reprints.iter().map(move |made| (*date, made)))
            .filter(|(_, reprint)| reprint.order_ids.contains(order_id))
            .map(|(date, reprint)| ReprintMark {
                date,
                number: reprint.number,
            })
            .collect()
    }
}
