//! Step 19 (reprint.md): the chosen saved orders' label pages, unchanged and in their original
//! printing order, written into today's date as one file from the stored inputs, verified, then
//! added to today's reprints. No batch changes.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::ids::{BatchId, OrderId};
use packing_pdf::worker::PdfWorker;
use packing_store::{
    DateFiles, DateFolder, Day, Reprint, StoreError, input_path, partial_dir, sha256_of,
};
use packing_verify::{Findings, ReprintCheck, ReprintSource, verify_reprint};

use crate::BatchError;
use crate::written::copy_pages;

pub struct ReprintRequest<'a> {
    pub worker: &'a PdfWorker,
    pub data_dir: &'a Path,
    /// Each order with the date it was saved on.
    pub orders: &'a [(Date, OrderId)],
}

#[derive(Debug)]
pub enum ReprintOutcome {
    Made(Reprint),
    /// The verifier found something: nothing was kept.
    Findings(Findings),
}

/// A chosen order as its live batch wrote it, and where it sits in the printing order.
struct Source {
    place: (Date, BatchId, usize),
    order_id: OrderId,
    page_start: u16,
    page_end: u16,
    path: PathBuf,
}

/// Write, verify and commit a reprint into `today`'s files.
pub fn reprint(
    request: &ReprintRequest<'_>,
    today: &mut DateFiles,
) -> Result<ReprintOutcome, BatchError> {
    let mut sources = sources(request, today.day())?;
    sources.sort_by_key(|source| source.place);

    let mut next = today.day().clone();
    let dir = today.folder().dir().to_path_buf();
    let number = next.next_reprint().ok_or(BatchError::TooManyReprints)?;
    let file = format!("Reprint {number} x{}.pdf", sources.len());
    let (paths, pages) = pages_of(&sources);
    let made = Reprint {
        number,
        file: file.clone(),
        order_ids: sources
            .iter()
            .map(|source| source.order_id.clone())
            .collect(),
    };
    next.reprints.push(made.clone());

    let partial = today.begin()?;
    let written = copy_pages(request.worker, paths, pages, partial.join(&file))
        .and_then(|()| Ok(today.stage(&next)?));
    if let Err(error) = written {
        today.discard()?;
        return Err(error);
    }
    let checked = checked_of(&sources);
    let findings = verify_reprint(&ReprintCheck {
        data_dir: request.data_dir,
        partial_dir: &partial_dir(&dir),
        number,
        orders: &checked,
    });
    if !findings.is_clean() {
        today.discard()?;
        return Ok(ReprintOutcome::Findings(findings));
    }
    today.commit(next, &[])?;
    Ok(ReprintOutcome::Made(made))
}

/// Write reprint `number` of `files`' date again, its file deleted (Archive's *Output PDFs only*):
/// `request.orders` are its orders with the dates they were saved on, put back in their original
/// printing order, the pages copied from their label PDFs and verified as the first time. The date's
/// records do not change.
pub fn restore_reprint(
    request: &ReprintRequest<'_>,
    files: &mut DateFiles,
    number: u8,
) -> Result<ReprintOutcome, BatchError> {
    let day = files.day().clone();
    let made = day
        .reprints
        .iter()
        .find(|reprint| reprint.number == number)
        .cloned()
        .ok_or_else(|| BatchError::NoOutput {
            file: format!("reprint {number}"),
        })?;
    let mut sources = sources(request, &day)?;
    sources.sort_by_key(|source| source.place);
    let dir = files.folder().dir().to_path_buf();
    let (paths, pages) = pages_of(&sources);
    let partial = files.begin()?;
    let written = copy_pages(request.worker, paths, pages, partial.join(&made.file))
        .and_then(|()| Ok(files.stage(&day)?));
    if let Err(error) = written {
        files.discard()?;
        return Err(error);
    }
    let checked = checked_of(&sources);
    let findings = verify_reprint(&ReprintCheck {
        data_dir: request.data_dir,
        partial_dir: &partial_dir(&dir),
        number,
        orders: &checked,
    });
    if !findings.is_clean() {
        files.discard()?;
        return Ok(ReprintOutcome::Findings(findings));
    }
    files.commit(day, &[])?;
    Ok(ReprintOutcome::Made(made))
}

/// The label PDFs the sources' pages come from, and each page as (PDF, 0-based page), in order.
fn pages_of(sources: &[Source]) -> (Vec<PathBuf>, Vec<(usize, usize)>) {
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut pages = Vec::new();
    for source in sources {
        let at = paths
            .iter()
            .position(|p| *p == source.path)
            .unwrap_or_else(|| {
                paths.push(source.path.clone());
                paths.len() - 1
            });
        pages.extend((source.page_start..=source.page_end).map(|p| (at, p as usize - 1)));
    }
    (paths, pages)
}

/// The orders the verifier checks a reprint's pages against.
fn checked_of(sources: &[Source]) -> Vec<ReprintSource> {
    sources
        .iter()
        .map(|source| ReprintSource {
            order_id: source.order_id.to_string(),
            date: source.place.0.to_string(),
        })
        .collect()
}

/// Each chosen order from its date's files (not the index): the copy its live batch wrote, whose
/// input must still be the bytes its date names.
fn sources(request: &ReprintRequest<'_>, today: &Day) -> Result<Vec<Source>, BatchError> {
    let mut by_date: BTreeMap<Date, Vec<&OrderId>> = BTreeMap::new();
    for (date, order) in request.orders {
        by_date.entry(*date).or_default().push(order);
    }
    let mut sources = Vec::new();
    for (date, orders) in by_date {
        let folder = DateFolder::new(request.data_dir, date);
        let opened;
        let day = if date == today.date {
            today
        } else {
            opened = DateFiles::read(&folder, false)?;
            if let Some(damage) = opened.damage() {
                return Err(StoreError::Damaged(damage.clone()).into());
            }
            opened.day()
        };
        for order_id in orders {
            sources.push(source(day, &folder, order_id)?);
        }
    }
    Ok(sources)
}

fn source(day: &Day, folder: &DateFolder, order_id: &OrderId) -> Result<Source, BatchError> {
    let not_saved = || BatchError::NotSaved {
        order_id: order_id.clone(),
        date: day.date,
    };
    let (batch, place, saved) = day
        .live
        .iter()
        .find_map(|(batch, live)| {
            let place = live
                .saved
                .orders
                .iter()
                .position(|o| &o.order_id == order_id)?;
            Some((*batch, place, &live.saved))
        })
        .ok_or_else(not_saved)?;
    let order = &saved.orders[place];
    let input = saved
        .inputs
        .iter()
        .find(|input| input.pdf == order.pdf)
        .ok_or_else(not_saved)?;
    let path = input_path(folder, batch, input.pdf, &input.sha256);
    if !path.is_file() || sha256_of(&path)? != input.sha256 {
        return Err(BatchError::InputUnusable {
            file: input.filename.clone(),
            date: day.date,
        });
    }
    Ok(Source {
        place: (day.date, batch, place),
        order_id: order_id.clone(),
        page_start: order.page_start,
        page_end: order.page_end,
        path,
    })
}
