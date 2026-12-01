//! The search index (reprint.md): every order of the live batches of every date, read from every
//! date's files, with the fields a filter reads and its trace back to the input page, and every
//! date's reprints. It is only read: every decision is still taken from a date's own files.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::accounts::{Account, account_of_shop};
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{Datetime, ItemPick, SavedOrder};
use packing_engine::rules::{Condition, FilterFields, FilterLine, evaluate_filter};
use packing_engine::workflows::Courier;

use crate::StoreError;
use crate::archive::is_archived;
use crate::date::{DateFiles, DateFolder};
use crate::dates::dates;
use crate::day::{Damage, Day, LiveBatch, Reprint};
use crate::inputs::live_inputs;

/// One saved order as Search finds it.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexedOrder {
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
    /// The pages it fills in that group PDF, counted from 1.
    pub file_pages: RangeInclusive<u16>,
    /// The name its input had when it was chosen.
    pub input: String,
    /// The short hash of that input, the one its file name carries.
    pub input_hash: String,
}

impl IndexedOrder {
    /// The account that lists its shop in `accounts` now.
    pub fn account<'a>(&self, accounts: &'a [Account]) -> &'a str {
        account_of_shop(self.order.shop.as_deref(), accounts)
    }
}

/// A date with orders of one account: how many, and in how many batches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccountDate {
    pub date: Date,
    pub orders: usize,
    pub batches: usize,
}

/// An indexed order with the account its shop has now, as a filter reads it.
struct Filtered<'a> {
    order: &'a IndexedOrder,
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

/// A reprint that printed an order again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReprintMark {
    /// The date the reprint was made on.
    pub date: Date,
    pub number: u8,
}

/// The orders of every date, by date, each date in printing order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchIndex {
    dates: BTreeMap<Date, Vec<IndexedOrder>>,
    /// The reprints of each date that has any, in the order they were made.
    reprints: BTreeMap<Date, Vec<Reprint>>,
    /// The file names of each date's live inputs, which tell an archived date.
    inputs: BTreeMap<Date, Vec<String>>,
    /// The dates whose files are damaged: left out, and named in the panel.
    pub damaged: BTreeMap<Date, Damage>,
}

impl SearchIndex {
    /// Read every date of the data folder, telling `read` how many of how many dates are read after
    /// each. Nothing is written: `.partial/` waits for the date's own open.
    pub fn build(data_dir: &Path, mut read: impl FnMut(usize, usize)) -> Result<Self, StoreError> {
        let mut index = SearchIndex::default();
        let all = dates(data_dir)?;
        for (done, date) in all.iter().enumerate() {
            index.take_in(&DateFiles::read(&DateFolder::new(data_dir, *date), false)?);
            read(done + 1, all.len());
        }
        Ok(index)
    }

    /// Take a date in from its files as read: its orders, or the damage that leaves it out.
    pub fn take_in(&mut self, files: &DateFiles) {
        match files.damage() {
            Some(damage) => {
                let date = files.day().date;
                self.dates.remove(&date);
                self.reprints.remove(&date);
                self.inputs.remove(&date);
                self.damaged.insert(date, damage.clone());
            }
            None => self.refresh(files.day()),
        }
    }

    /// Take a date's orders as they are now: after a commit, or when it opens.
    pub fn refresh(&mut self, day: &Day) {
        let orders: Vec<IndexedOrder> = day
            .live
            .iter()
            .flat_map(|(batch, live)| indexed(day.date, *batch, live))
            .collect();
        self.damaged.remove(&day.date);
        let inputs = live_inputs(day);
        if inputs.is_empty() {
            self.inputs.remove(&day.date);
        } else {
            self.inputs.insert(day.date, inputs);
        }
        if orders.is_empty() {
            self.dates.remove(&day.date);
        } else {
            self.dates.insert(day.date, orders);
        }
        if day.reprints.is_empty() {
            self.reprints.remove(&day.date);
        } else {
            self.reprints.insert(day.date, day.reprints.clone());
        }
    }

    /// The order saved on `date` under `order_id`, while a live batch holds it.
    pub fn find(&self, date: Date, order_id: &OrderId) -> Option<&IndexedOrder> {
        self.dates
            .get(&date)?
            .iter()
            .find(|order| &order.order.order_id == order_id)
    }

    /// The newest live order saved under `order_id` on `until` or before: the order a reprint of
    /// that date printed, which names orders by ID only.
    pub fn latest(&self, order_id: &OrderId, until: Date) -> Option<&IndexedOrder> {
        self.dates.range(..=until).rev().find_map(|(_, orders)| {
            orders
                .iter()
                .find(|order| &order.order.order_id == order_id)
        })
    }

    /// Every reprint that printed this order again, oldest first.
    pub fn reprints_of(&self, order: &IndexedOrder) -> Vec<ReprintMark> {
        self.reprints
            .iter()
            .flat_map(|(date, made)| made.iter().map(move |reprint| (*date, reprint)))
            .filter(|(_, reprint)| reprint.order_ids.contains(&order.order.order_id))
            .map(|(date, reprint)| ReprintMark {
                date,
                number: reprint.number,
            })
            .collect()
    }

    /// The orders a filter matches on the dates of `dates`, in printing order; only those dates
    /// are looked at. `couriers` name the couriers the filter compares, `accounts` each order's
    /// account.
    pub fn search(
        &self,
        filter: &Condition,
        dates: RangeInclusive<Date>,
        couriers: &[Courier],
        accounts: &[Account],
    ) -> Vec<&IndexedOrder> {
        self.dates
            .range(dates)
            .flat_map(|(_, orders)| orders)
            .filter(|order| {
                let account = order.account(accounts);
                evaluate_filter(filter, &Filtered { order, account }, couriers)
            })
            .collect()
    }

    /// The dates with saved orders of `account`, newest first: its orders and the batches that
    /// hold them.
    pub fn account_dates(&self, account: &str, accounts: &[Account]) -> Vec<AccountDate> {
        self.dates
            .iter()
            .rev()
            .filter_map(|(date, orders)| {
                let mine: Vec<&IndexedOrder> = orders
                    .iter()
                    .filter(|order| order.account(accounts) == account)
                    .collect();
                let mut batches: Vec<BatchId> = mine.iter().map(|order| order.batch).collect();
                batches.dedup();
                (!mine.is_empty()).then_some(AccountDate {
                    date: *date,
                    orders: mine.len(),
                    batches: batches.len(),
                })
            })
            .collect()
    }

    /// The dates of the data folder that are archived, as their folders are now.
    pub fn archived_dates(&self, data_dir: &Path) -> BTreeSet<Date> {
        self.inputs
            .iter()
            .filter(|(date, inputs)| is_archived(DateFolder::new(data_dir, **date).dir(), inputs))
            .map(|(date, _)| *date)
            .collect()
    }

    /// The number of saved orders of each date that has any.
    pub fn counts(&self) -> BTreeMap<Date, usize> {
        self.dates
            .iter()
            .map(|(date, orders)| (*date, orders.len()))
            .collect()
    }
}

/// The orders of a batch; they are in printing order, so each one's pages in its group PDF follow
/// the pages of the orders of its group before it.
fn indexed(date: Date, batch: BatchId, live: &LiveBatch) -> Vec<IndexedOrder> {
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
        .map(|(order, file_pages)| IndexedOrder {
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
            order: order.clone(),
        })
        .collect()
}
