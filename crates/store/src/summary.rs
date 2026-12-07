//! Each date's summary (accounts.md, *Listing and opening dates*), read from its `day.toml` alone:
//! its number of orders, its live inputs, which tell an archived date, and its reprints. The panel
//! lists every date and Search marks a reprinted order from them without reading any date's orders.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use jiff::civil::Date;
use packing_engine::ids::OrderId;

use crate::StoreError;
use crate::archive::is_archived;
use crate::date::{DateFolder, missing_day_toml, read_text};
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

#[derive(Clone, Debug, PartialEq)]
struct DateSummary {
    orders: usize,
    /// The file names of its live batches' inputs.
    live_inputs: Vec<String>,
    reprints: Vec<Reprint>,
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

    /// Read a date's `day.toml` again: it came, went or changed on disk.
    pub fn take_in(&mut self, data_dir: &Path, date: Date) -> Result<(), StoreError> {
        let dir = DateFolder::new(data_dir, date).dir().to_path_buf();
        let read = match read_text(&dir.join(DAY_TOML))? {
            Some(text) => read_day_head(date, &text).map(Some),
            None => missing_day_toml(&dir).map_or(Ok(None), Err),
        };
        match read {
            Ok(Some((day, orders))) => self.put(&day, orders),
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
        self.put(day, orders);
    }

    fn put(&mut self, day: &Day, orders: usize) {
        self.damaged.remove(&day.date);
        self.dates.insert(
            day.date,
            DateSummary {
                orders,
                live_inputs: live_inputs(day),
                reprints: day.reprints.clone(),
            },
        );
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
