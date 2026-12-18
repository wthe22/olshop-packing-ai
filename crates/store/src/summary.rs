//! Each date's summary (accounts.md, *Listing and opening dates*), read from its `day.toml` and
//! `summary.toml`: its number of orders and its live inputs, which tell an archived date. A date is read the first
//! time it is asked for and kept: the panel lists the dates of the months it shows from them without
//! reading any date's orders.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;

use crate::StoreError;
use crate::archive::is_archived;
use crate::date::{DateFiles, DateFolder, missing_day_toml, read_text};
use crate::day::{DAY_TOML, Damage, Day, SUMMARY_TOML, read_day_head, read_summary};
use crate::inputs::live_inputs;

#[derive(Clone, Debug, PartialEq)]
struct DateSummary {
    orders: usize,
    /// The file names of its live batches' inputs.
    live_inputs: Vec<String>,
}

impl DateSummary {
    fn of(day: &Day, orders: usize) -> Self {
        DateSummary {
            orders,
            live_inputs: live_inputs(day),
        }
    }
}

/// The orders printed on a date: from `summary.toml`, else counted from its files.
fn order_count(folder: &DateFolder) -> Result<usize, StoreError> {
    let summary = read_text(&folder.dir().join(SUMMARY_TOML))?;
    if let Some(summary) = summary.as_deref().and_then(read_summary) {
        return Ok(summary.order_count());
    }
    let files = DateFiles::read(folder)?;
    Ok(files
        .day()
        .live
        .values()
        .map(|live| live.saved.orders.len())
        .sum())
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
    /// Read `date`'s `day.toml` and `summary.toml` from `data_dir`; without `summary.toml` its
    /// orders are counted from its files.
    pub fn of(data_dir: &Path, date: Date) -> Result<Self, StoreError> {
        let folder = DateFolder::new(data_dir, date);
        let dir = folder.dir().to_path_buf();
        let read = match read_text(&dir.join(DAY_TOML))? {
            Some(text) => match read_day_head(date, &text) {
                Ok(day) => Ok(Some((day, order_count(&folder)?))),
                Err(damage) => Err(damage),
            },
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
}
