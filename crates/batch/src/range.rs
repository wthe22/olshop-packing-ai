//! The summary of several dates (range-summary.md), of every account or of one: the dates of the
//! range read from disk one at a time, each counted and let go, so memory does not grow with the
//! data folder; and its PDF, saved on request where the owner chooses, never into the data folder.
//! It changes nothing in the dates' files.

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::record::{BatchSaved, account_counts, of_account};
use packing_engine::workflows::Courier;
use packing_pdf::range_summary::{RangeFacts, RangeTally};
use packing_pdf::summary_pdf::write_view;
use packing_pdf::summary_view::SummaryView;
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, DateFolder, dates};

use crate::BatchError;
use crate::summaries::{flatten, now, partial_of, replace};

/// A summary of several dates to read: of the dates of `dates` (every date when none), of every
/// account or of `account`, with the couriers and accounts of the settings.
pub struct RangeRequest<'a> {
    pub data_dir: &'a Path,
    pub dates: Option<RangeInclusive<Date>>,
    pub account: Option<&'a str>,
    pub couriers: &'a [Courier],
    pub accounts: &'a [Account],
}

/// A summary of several dates.
#[derive(Clone, Debug, PartialEq)]
pub struct RangeSummary {
    pub view: SummaryView,
    /// The first and the last date it covers: the range asked for, or the data folder's first and
    /// last date for every date (today's when it has none).
    pub from: Date,
    pub to: Date,
    /// The accounts with an order on its dates, by name, whichever account it is of.
    pub accounts: Vec<String>,
}

/// Read the range's dates oldest first, telling `read` how many of how many are read after each; a
/// damaged date counts nothing. `None` once `stop` is set.
pub fn range_summary(
    request: &RangeRequest<'_>,
    stop: &AtomicBool,
    mut read: impl FnMut(usize, usize),
) -> Result<Option<RangeSummary>, BatchError> {
    let all = dates(request.data_dir)?;
    let (from, to) = match &request.dates {
        Some(range) => (*range.start(), *range.end()),
        None => match (all.first(), all.last()) {
            (Some(first), Some(last)) => (*first, *last),
            _ => {
                let today = jiff::Zoned::now().date();
                (today, today)
            }
        },
    };
    let shown: Vec<Date> = all
        .into_iter()
        .filter(|date| (from..=to).contains(date))
        .collect();
    let mut tally = RangeTally::default();
    let mut names = BTreeSet::new();
    for (done, date) in shown.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let files = DateFiles::read(&DateFolder::new(request.data_dir, *date), false)?;
        if files.damage().is_none() {
            let whole: Vec<&BatchSaved> =
                files.day().live.values().map(|live| &live.saved).collect();
            let counts = account_counts(whole.iter().copied(), request.accounts);
            names.extend(counts.into_iter().map(|count| count.account));
            match request.account {
                None => tally.add_date(*date, &whole, request.accounts),
                Some(account) => {
                    let mine: Vec<BatchSaved> = whole
                        .iter()
                        .map(|record| of_account(record, account, request.accounts))
                        .collect();
                    let mine: Vec<&BatchSaved> = mine.iter().collect();
                    tally.add_date(*date, &mine, request.accounts);
                }
            }
        }
        read(done + 1, shown.len());
    }
    let view = tally.view(&RangeFacts {
        from,
        to,
        account: request.account,
        couriers: request.couriers,
    });
    Ok(Some(RangeSummary {
        view,
        from,
        to,
        accounts: names.into_iter().collect(),
    }))
}

/// Save a summary of several dates as a PDF at `target`, through a `.partial` file renamed over
/// it. A file a PDF viewer holds open stops it with the file named; the old file stays.
pub fn save_range_summary(
    worker: &PdfWorker,
    view: &SummaryView,
    target: &Path,
) -> Result<(), BatchError> {
    let partial = partial_of(target);
    let (out, printed, view) = (partial.clone(), now(), view.clone());
    let written = worker.run(move |pdfium| write_view(pdfium, &out, &view, &printed));
    flatten(written, &partial)?;
    replace(&partial, target)
}
