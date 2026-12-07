//! The summaries read on the Summary screen (ui/summary.md) and saved on request where the owner
//! chooses, never into the data folder: the day summary of all accounts or of one
//! (day-summary.md) and a batch's summary of all accounts or of one (summary-pdf.md), their picks
//! and order contents in the screen's order. Read from the date's files; they change nothing in
//! them. A batch's summary is checked by the verifier (V6) before it is kept.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use packing_engine::accounts::{Account, account_of_shop};
use packing_engine::ids::BatchId;
use packing_engine::record::BatchSaved;
use packing_engine::workflows::Courier;
use packing_pdf::PdfError;
use packing_pdf::day_summary::{DayBatch, DayFacts, day_summary_view};
use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::summary_pdf::{SummaryFacts, summary_view, write_view};
use packing_pdf::summary_view::SummaryView;
use packing_pdf::worker::PdfWorker;
use packing_store::{Day, StoreError};
use packing_verify::{BatchSummaryCheck, Findings, verify_batch_summary};

use crate::BatchError;

/// Whether `record` holds an order of `account`, as `accounts` gives each its account.
fn holds_account(record: &BatchSaved, account: &str, accounts: &[Account]) -> bool {
    record
        .orders
        .iter()
        .any(|order| account_of_shop(order.shop.as_deref(), accounts) == account)
}

/// The accounts as the verifier takes them: data it reads, not code it shares.
pub(crate) fn for_verifier(accounts: &[Account]) -> Vec<packing_verify::Account> {
    accounts
        .iter()
        .map(|account| packing_verify::Account {
            name: account.name.clone(),
            shops: account.shops.clone(),
        })
        .collect()
}

/// A summary to read or save: of the live `batch`, or of the date when none; of every account or
/// of `account`; the couriers and accounts of the settings, the app version it names, and the order
/// of its picks and order contents.
pub struct SummaryRequest<'a> {
    pub day: &'a Day,
    pub batch: Option<BatchId>,
    pub account: Option<&'a str>,
    pub couriers: &'a [Courier],
    pub accounts: &'a [Account],
    pub app: &'a str,
    pub order: SummaryOrder,
}

/// The summary as its parts, for the Summary screen and its PDF. A batch that is not live, a date
/// with no live batch, or an account with no order there has none.
pub fn summary_parts(request: &SummaryRequest<'_>) -> Result<SummaryView, BatchError> {
    let SummaryRequest {
        day,
        batch,
        account,
        couriers,
        accounts,
        app,
        order,
    } = *request;
    let view = match batch {
        Some(batch) => {
            let live = day.live.get(&batch).ok_or(BatchError::NoBatch)?;
            if account.is_some_and(|account| !holds_account(&live.saved, account, accounts)) {
                return Err(BatchError::NoBatch);
            }
            summary_view(&SummaryFacts {
                date: day.date,
                record: &live.saved,
                account,
                app,
                couriers,
                accounts,
                input_shops: &day.input_shops,
            })
        }
        None => {
            has_day_summary(day, accounts, account)?;
            day_summary_view(&day_facts(day, couriers, accounts, account))
        }
    };
    Ok(view.sorted(order))
}

/// A day summary needs a live batch, and one holding an order of `account` when it is one
/// account's.
fn has_day_summary(
    day: &Day,
    accounts: &[Account],
    account: Option<&str>,
) -> Result<(), BatchError> {
    let holds = |account: &str| {
        day.live
            .values()
            .any(|live| holds_account(&live.saved, account, accounts))
    };
    match day.live.is_empty() || account.is_some_and(|account| !holds(account)) {
        true => Err(BatchError::NoBatch),
        false => Ok(()),
    }
}

/// The date's live batches, newest first, as the day summary takes them.
fn day_facts<'a>(
    day: &'a Day,
    couriers: &'a [Courier],
    accounts: &'a [Account],
    account: Option<&'a str>,
) -> DayFacts<'a> {
    DayFacts {
        date: day.date,
        batches: day
            .live
            .values()
            .rev()
            .map(|live| DayBatch {
                record: &live.saved,
                time: live.modify_time.zoned().strftime("%H:%M").to_string(),
            })
            .collect(),
        couriers,
        account,
        accounts,
        input_shops: &day.input_shops,
    }
}

/// What saving a summary came to: kept at its place, or not kept for the verifier's findings.
#[derive(Debug)]
pub enum SummaryOutcome {
    Written,
    Findings(Findings),
}

/// Save the summary as a PDF at `target`, through a `.partial` file renamed over it; a batch's is
/// checked first (V6) against the date folder `date_dir`, and a finding keeps nothing. A file a PDF
/// viewer holds open stops it with the file named; the old file stays.
pub fn save_summary(
    worker: &PdfWorker,
    date_dir: &Path,
    request: &SummaryRequest<'_>,
    target: &Path,
) -> Result<SummaryOutcome, BatchError> {
    let view = summary_parts(request)?;
    let partial = partial_of(target);
    let (out, printed) = (partial.clone(), now());
    let written = worker.run(move |pdfium| write_view(pdfium, &out, &view, &printed));
    flatten(written, &partial)?;
    if let Some(batch) = request.batch {
        let findings = verify_batch_summary(&BatchSummaryCheck {
            date_dir,
            batch: batch.get(),
            account: request.account,
            accounts: &for_verifier(request.accounts),
            path: &partial,
        });
        if !findings.is_clean() {
            let _ = fs::remove_file(&partial);
            return Ok(SummaryOutcome::Findings(findings));
        }
    }
    replace(&partial, target)?;
    Ok(SummaryOutcome::Written)
}

/// The account summaries of `batch` in the date folder `dir`.
pub(crate) fn account_summaries(dir: &Path, batch: BatchId) -> Result<Vec<PathBuf>, StoreError> {
    let prefix = format!("{batch} Summary - ");
    let entries = fs::read_dir(dir).map_err(|error| StoreError::Io {
        path: dir.to_path_buf(),
        error,
    })?;
    Ok(entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            name.starts_with(&prefix) && name.ends_with(".pdf")
        })
        .map(|entry| entry.path())
        .collect())
}

/// Delete the account summaries of `batch` in `dir`: a revert or an amend makes them stale.
pub(crate) fn delete_account_summaries(dir: &Path, batch: BatchId) -> Result<(), StoreError> {
    for path in account_summaries(dir, batch)? {
        fs::remove_file(&path).map_err(|error| StoreError::Io { path, error })?;
    }
    Ok(())
}

pub(crate) fn now() -> String {
    jiff::Zoned::now().strftime("%H:%M").to_string()
}

pub(crate) fn partial_of(target: &Path) -> PathBuf {
    let mut name = target.as_os_str().to_owned();
    name.push(".partial");
    PathBuf::from(name)
}

/// The worker's result, the partial file deleted when it failed.
pub(crate) fn flatten<T>(
    written: Result<Result<T, PdfError>, PdfError>,
    partial: &Path,
) -> Result<T, BatchError> {
    let written = written
        .map_err(BatchError::from)
        .and_then(|pages| pages.map_err(BatchError::from));
    if written.is_err() {
        let _ = fs::remove_file(partial);
    }
    written
}

/// Rename `partial` over `target`; a file a PDF viewer holds open stops it with the file named.
pub(crate) fn replace(partial: &Path, target: &Path) -> Result<(), BatchError> {
    fs::rename(partial, target).map_err(|error| {
        let _ = fs::remove_file(partial);
        let in_use =
            error.kind() == ErrorKind::PermissionDenied || error.raw_os_error() == Some(32);
        if in_use {
            BatchError::Store(StoreError::FileInUse {
                path: target.to_path_buf(),
            })
        } else {
            BatchError::Store(StoreError::Io {
                path: target.to_path_buf(),
                error,
            })
        }
    })
}
