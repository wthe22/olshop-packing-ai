//! A search walks the dates of its range one at a time, reading each date's files from disk
//! (search.md, *Large results*): it hands the window a page of orders, keeps the next page ready, and
//! waits there until the list is scrolled. Nothing of a date is kept but the orders waiting ahead.

use std::cmp::Reverse;
use std::collections::{BTreeSet, VecDeque};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::BatchId;
use packing_engine::rules::Condition;
use packing_engine::workflows::{Courier, Workflows};
use packing_store::{DateFiles, DateFolder, FoundOrder, dates, is_archived, live_inputs, matching};
use serde::Serialize;

use super::{OrderRow, STOPPED};
use crate::summaries::Progress;

/// The orders a page holds, and how many more are kept ready behind it.
pub(crate) const PAGE: usize = 100;

/// What a search looks for, and where.
pub(crate) struct Query {
    filter: Condition,
    /// In the order shown: oldest first, or newest first.
    dates: Vec<Date>,
    newest_first: bool,
    pub(crate) couriers: Vec<Courier>,
    pub(crate) accounts: Vec<Account>,
    data_dir: PathBuf,
}

/// The orders a query finds on one date, in the order shown.
pub(crate) struct DateFound {
    pub(crate) date: Date,
    pub(crate) orders: Vec<FoundOrder>,
    /// The date is archived: its orders have no tick.
    pub(crate) archived: bool,
}

impl Query {
    /// The dates of `data_dir` in `range` (every date when none), newest first or oldest first.
    pub(crate) fn new(
        filter: Condition,
        range: Option<RangeInclusive<Date>>,
        newest_first: bool,
        workflows: &Workflows,
        data_dir: &Path,
    ) -> Result<Self, String> {
        let mut dates: Vec<Date> = dates(data_dir)
            .map_err(|error| error.to_string())?
            .into_iter()
            .filter(|date| range.as_ref().is_none_or(|range| range.contains(date)))
            .collect();
        if newest_first {
            dates.reverse();
        }
        Ok(Query {
            filter,
            dates,
            newest_first,
            couriers: workflows.couriers.clone(),
            accounts: workflows.accounts.clone(),
            data_dir: data_dir.to_path_buf(),
        })
    }

    /// The orders found on the date at `at`, its batches in the order shown and each batch's orders
    /// in printing order; a damaged date has none.
    fn found(&self, at: usize) -> Result<DateFound, String> {
        let date = self.dates[at];
        let folder = DateFolder::new(&self.data_dir, date);
        let files = DateFiles::read(&folder, false).map_err(|error| error.to_string())?;
        let mut found = DateFound {
            date,
            orders: Vec::new(),
            archived: false,
        };
        if files.damage().is_some() {
            return Ok(found);
        }
        let day = files.day();
        found.orders = matching(day, &self.filter, &self.couriers, &self.accounts);
        if self.newest_first {
            found.orders.sort_by_key(|order| Reverse(order.batch));
        }
        found.archived = is_archived(folder.dir(), &live_inputs(day));
        Ok(found)
    }

    /// Every date in the order shown, `each` told what it finds and how far the walk has come. Once
    /// `stop` is set it ends with [`STOPPED`].
    pub(crate) fn each(
        &self,
        stop: &AtomicBool,
        mut each: impl FnMut(DateFound, Progress) -> Result<(), String>,
    ) -> Result<(), String> {
        for at in 0..self.dates.len() {
            if stop.load(Ordering::Relaxed) {
                return Err(STOPPED.to_string());
            }
            let progress = Progress {
                done: at + 1,
                all: self.dates.len(),
            };
            each(self.found(at)?, progress)?;
        }
        Ok(())
    }
}

/// How far a page has come: the dates read of all, and the orders it adds to the list.
#[derive(Serialize)]
pub struct News {
    pub(crate) done: usize,
    pub(crate) all: usize,
    pub(crate) rows: Vec<OrderRow>,
}

/// Where a search stands after a page.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct PageView {
    /// The dates' summaries are still being read, this far: nothing is searched yet.
    pub(crate) loading: Option<Progress>,
    /// The orders found so far, the ones a tick can take among them, and their batches.
    pub(crate) found: usize,
    pub(crate) tickable: usize,
    pub(crate) batches: usize,
    /// Every date is read: `found` is the whole result.
    pub(crate) finished: bool,
    /// More orders come as the list is scrolled.
    pub(crate) more: bool,
}

impl PageView {
    pub(crate) fn loading(progress: Progress) -> Self {
        PageView {
            loading: Some(progress),
            ..PageView::default()
        }
    }
}

/// A search under way: the dates read so far and the orders found but not yet handed out.
pub(crate) struct Walk {
    query: Arc<Query>,
    /// The next date of the query to read.
    next: usize,
    ahead: VecDeque<OrderRow>,
    found: usize,
    tickable: usize,
    batches: BTreeSet<(Date, BatchId)>,
    /// **Cancel** stopped it: no more pages.
    stopped: bool,
    /// The orders of a page.
    page: usize,
}

impl Walk {
    pub(crate) fn new(query: Query) -> Self {
        Walk {
            query: Arc::new(query),
            next: 0,
            ahead: VecDeque::new(),
            found: 0,
            tickable: 0,
            batches: BTreeSet::new(),
            stopped: false,
            page: PAGE,
        }
    }

    /// A walk of pages of `page` orders, for the tests.
    #[cfg(test)]
    pub(crate) fn sized(query: Query, page: usize) -> Self {
        Walk {
            page,
            ..Walk::new(query)
        }
    }

    pub(crate) fn query(&self) -> Arc<Query> {
        self.query.clone()
    }

    /// The next page: the orders kept ready first, then dates read until the page is full, then on
    /// until a page more is ready. `news` is told after each date, with the orders it adds to the
    /// page; `rows_of` makes a date's rows.
    pub(crate) fn page(
        &mut self,
        stop: &AtomicBool,
        mut rows_of: impl FnMut(&DateFound) -> Vec<OrderRow>,
        mut news: impl FnMut(News),
    ) -> Result<PageView, String> {
        let (all, page) = (self.query.dates.len(), self.page);
        let mut given = self.ahead.len().min(page);
        if given > 0 {
            let rows = self.ahead.drain(..given).collect();
            news(News {
                done: self.next,
                all,
                rows,
            });
        }
        while (given < page || self.ahead.len() < page) && self.next < all && !self.stopped {
            if stop.load(Ordering::Relaxed) {
                self.stopped = true;
                return Err(STOPPED.to_string());
            }
            let found = self.query.found(self.next)?;
            self.next += 1;
            self.count(&found);
            let mut rows = rows_of(&found);
            let mine: Vec<OrderRow> = rows.drain(..rows.len().min(page - given)).collect();
            given += mine.len();
            self.ahead.extend(rows);
            news(News {
                done: self.next,
                all,
                rows: mine,
            });
        }
        Ok(self.view())
    }

    fn count(&mut self, found: &DateFound) {
        self.found += found.orders.len();
        if !found.archived {
            self.tickable += found.orders.len();
        }
        let batches = found.orders.iter().map(|order| (found.date, order.batch));
        self.batches.extend(batches);
    }

    fn view(&self) -> PageView {
        let finished = self.next >= self.query.dates.len();
        PageView {
            loading: None,
            found: self.found,
            tickable: self.tickable,
            batches: self.batches.len(),
            finished,
            more: !self.ahead.is_empty() || (!finished && !self.stopped),
        }
    }
}
