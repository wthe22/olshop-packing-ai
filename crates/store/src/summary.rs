//! Each date's summary (accounts.md, *Listing and opening dates*), read from its `day.toml` alone:
//! its number of orders, its live inputs, which tell an archived date, and its reprints. A date is read
//! the first time it is asked for and kept: the panel lists the dates of the months it shows and Search
//! marks a reprinted order from them without reading any date's orders.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;
use packing_engine::ids::OrderId;

use crate::StoreError;
use crate::archive::is_archived;
use crate::date::{DateFolder, missing_day_toml, read_text};
use crate::day::{DAY_TOML, Damage, Day, Reprint, read_day_head};
use crate::inputs::live_inputs;

/// A reprint that printed an order again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReprintMark {
    /// The date the reprint was made on.
    pub date: Date,
    pub number: u8,
}

#[derive(Clone, Debug, PartialEq)]
struct DateSummary {
    orders: usize,
    /// The file names of its live batches' inputs.
    live_inputs: Vec<String>,
    reprints: Vec<Reprint>,
}

impl DateSummary {
    fn of(day: &Day, orders: usize) -> Self {
        DateSummary {
            orders,
            live_inputs: live_inputs(day),
            reprints: day.reprints.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Found {
    Summary(DateSummary),
    Damaged(Damage),
    /// No `day.toml`: nothing saved yet, or the date is gone.
    Nothing,
}

/// One date's `day.toml` as its summary reads it, to be taken in.
#[derive(Clone, Debug, PartialEq)]
pub struct DateRead {
    date: Date,
    found: Found,
}

impl DateRead {
    /// Read `date`'s `day.toml` from `data_dir`.
    pub fn of(data_dir: &Path, date: Date) -> Result<Self, StoreError> {
        let dir = DateFolder::new(data_dir, date).dir().to_path_buf();
        let read = match read_text(&dir.join(DAY_TOML))? {
            Some(text) => read_day_head(date, &text).map(Some),
            None => missing_day_toml(&dir).map_or(Ok(None), Err),
        };
        let found = match read {
            Ok(Some((day, orders))) => Found::Summary(DateSummary::of(&day, orders)),
            Ok(None) => Found::Nothing,
            Err(damage) => Found::Damaged(damage),
        };
        Ok(DateRead { date, found })
    }
}

/// The summaries of the dates of the data folder read so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summaries {
    dates: BTreeMap<Date, DateSummary>,
    /// The dates read whose `day.toml` is damaged: named in the panel.
    pub damaged: BTreeMap<Date, Damage>,
    /// Every date read, whatever it held.
    read: BTreeSet<Date>,
}

impl Summaries {
    /// Whether `date` was read.
    pub fn has_read(&self, date: Date) -> bool {
        self.read.contains(&date)
    }

    /// The dates read, oldest first.
    pub fn read_dates(&self) -> Vec<Date> {
        self.read.iter().copied().collect()
    }

    /// Keep a date as it was read, in place of what was kept of it.
    pub fn take(&mut self, read: DateRead) {
        let date = read.date;
        self.read.insert(date);
        self.dates.remove(&date);
        self.damaged.remove(&date);
        match read.found {
            Found::Summary(summary) => {
                self.dates.insert(date, summary);
            }
            Found::Damaged(damage) => {
                self.damaged.insert(date, damage);
            }
            Found::Nothing => {}
        }
    }

    /// Read a date's `day.toml` again: it came, went or changed on disk.
    pub fn take_in(&mut self, data_dir: &Path, date: Date) -> Result<(), StoreError> {
        self.take(DateRead::of(data_dir, date)?);
        Ok(())
    }

    /// A date as a commit left it.
    pub fn refresh(&mut self, day: &Day) {
        let orders = day.live.values().map(|live| live.saved.orders.len()).sum();
        self.take(DateRead {
            date: day.date,
            found: Found::Summary(DateSummary::of(day, orders)),
        });
    }

    /// The saved orders of `date`, none of a damaged date or one without a saved batch; `None` until it
    /// is read.
    pub fn orders(&self, date: Date) -> Option<usize> {
        self.has_read(date)
            .then(|| self.dates.get(&date).map_or(0, |summary| summary.orders))
    }

    /// Whether `date` is archived, as its folder is now; not until it is read.
    pub fn archived(&self, data_dir: &Path, date: Date) -> bool {
        self.dates.get(&date).is_some_and(|summary| {
            is_archived(DateFolder::new(data_dir, date).dir(), &summary.live_inputs)
        })
    }

    /// Every reprint made on `since` or later, of the dates read, that printed the order of `order_id`
    /// again, oldest first. A reprint prints labels already saved, so one made before an order's date
    /// printed another label of it.
    pub fn reprints_of(&self, order_id: &OrderId, since: Date) -> Vec<ReprintMark> {
        self.dates
            .range(since..)
            .flat_map(|(date, summary)| summary.reprints.iter().map(move |made| (*date, made)))
            .filter(|(_, reprint)| reprint.order_ids.contains(order_id))
            .map(|(date, reprint)| ReprintMark {
                date,
                number: reprint.number,
            })
            .collect()
    }
}
