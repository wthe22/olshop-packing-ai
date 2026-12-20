//! The summary of several dates (range-summary.md), of every account or of one: the range's dates
//! read from disk one at a time, each from its `summary.toml` and its contents' items from
//! `order-contents.csv`, counted and let go, so memory does not grow with the data folder; and its PDF, saved on request where the owner chooses, never
//! into the data folder. It changes nothing in the dates' files.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::civil::Date;
use packing_engine::accounts::{Account, account_of_shop};
use packing_engine::record::OrderContent;
use packing_engine::workflows::Courier;
use packing_pdf::range_summary::{RangeFacts, RangeTally, ShopOrders};
use packing_pdf::summary_pdf::write_view;
use packing_pdf::summary_view::SummaryView;
use packing_pdf::worker::PdfWorker;
use packing_store::{
    DateFolder, ShopSummary, SummaryToml, dates, read_date_contents, read_date_summary,
};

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
/// damaged date, or one whose `order-contents.csv` is missing or does not hold a content its
/// summary names, counts nothing. `None` once `stop` is set.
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
        if let Some(batches) = date_shops(&DateFolder::new(request.data_dir, *date), request)? {
            let with_orders = batches.iter().flatten().filter(|shop| shop.orders > 0);
            names.extend(with_orders.map(|shop| shop.account.clone()));
            tally.add_date(*date, of_account(batches, request.account));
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

/// Each live batch of a date as its shops; none for a date that counts nothing.
fn date_shops(
    folder: &DateFolder,
    request: &RangeRequest<'_>,
) -> Result<Option<Vec<Vec<ShopOrders>>>, BatchError> {
    let Some(summary) = read_date_summary(folder)? else {
        return Ok(None);
    };
    let Some(contents) = read_date_contents(folder)? else {
        return Ok(None);
    };
    Ok(batch_shops(summary, &contents, request.accounts))
}

/// Each live batch of a date's summary as its shops, each with the account that lists it and its
/// contents' items from `contents`; none when a content is not there.
fn batch_shops(
    summary: SummaryToml,
    contents: &BTreeMap<u16, OrderContent>,
    accounts: &[Account],
) -> Option<Vec<Vec<ShopOrders>>> {
    (summary.batches.0.into_iter())
        .map(|(_, batch)| {
            (batch.shops.into_iter())
                .map(|shop| shop_orders(shop, contents, accounts))
                .collect()
        })
        .collect()
}

fn shop_orders(
    shop: ShopSummary,
    contents: &BTreeMap<u16, OrderContent>,
    accounts: &[Account],
) -> Option<ShopOrders> {
    let account = account_of_shop(shop.name(), accounts).to_string();
    let couriers = (shop.couriers.into_iter())
        .map(|courier| (courier.courier_code, usize::from(courier.order_count)))
        .collect();
    let runs = shop
        .groups
        .into_iter()
        .flat_map(|group| group.order_contents);
    let contents = runs
        .map(|run| {
            let content = match run.content_id {
                Some(id) => contents.get(&id)?.clone(),
                None => OrderContent { items: Vec::new() },
            };
            Some((content, usize::from(run.order_count)))
        })
        .collect::<Option<_>>()?;
    Some(ShopOrders {
        account,
        orders: usize::from(shop.order_count),
        couriers,
        contents,
    })
}

/// On an account's summary, each batch's shops of that account.
fn of_account(batches: Vec<Vec<ShopOrders>>, account: Option<&str>) -> Vec<Vec<ShopOrders>> {
    let Some(account) = account else {
        return batches;
    };
    (batches.into_iter())
        .map(|shops| {
            (shops.into_iter())
                .filter(|shop| shop.account == account)
                .collect()
        })
        .collect()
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
