//! Step 19 (reprint.md): the chosen saved orders' label pages, unchanged and in their original
//! printing order, made into today's date as one file from the stored inputs, verified, then
//! added to today's reprints. No batch changes.

use std::collections::BTreeMap;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::ids::{BatchId, OrderId};
use packing_pdf::worker::PdfWorker;
use packing_store::{
    Check, CheckedOrder, DateFiles, DateFolder, Day, MakePdf, Operation, OperationKind, PdfSource,
    Reprint, StoreError, input_name, input_path, sha256_of,
};
use packing_verify::Findings;

use crate::BatchError;
use crate::carry::{Carried, Job, OnStop, carry_and_commit};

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
    /// Its input PDF in its date's folder.
    file: String,
}

/// Write, verify and commit a reprint into `today`'s files.
pub fn reprint(
    request: &ReprintRequest<'_>,
    today: &mut DateFiles,
) -> Result<ReprintOutcome, BatchError> {
    let mut sources = sources(request, today.day())?;
    sources.sort_by_key(|source| source.place);

    let mut next = today.day().clone();
    let number = next.next_reprint().ok_or(BatchError::TooManyReprints)?;
    let file = format!("Reprint {number} x{}.pdf", sources.len());
    let made = Reprint {
        number,
        file: file.clone(),
        order_ids: sources
            .iter()
            .map(|source| source.order_id.clone())
            .collect(),
    };
    next.reprints.push(made.clone());
    let operation = operation_of(OperationKind::Reprint, &next, &made, &sources);
    carry_out(request.worker, today, &operation, next, made)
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
    let mut operation = operation_of(OperationKind::MakeAgain, &day, &made, &sources);
    operation.remove = vec![made.file.clone()];
    carry_out(request.worker, files, &operation, day, made)
}

/// A reprint written down whole: its file made from the sources' pages, checked against its orders.
fn operation_of(kind: OperationKind, next: &Day, made: &Reprint, sources: &[Source]) -> Operation {
    let mut operation = Operation::new(kind, next);
    let (inputs, pages) = pages_of(sources);
    operation.file = Some(made.file.clone());
    operation.check = Check::Reprint {
        number: made.number,
        orders: sources
            .iter()
            .map(|source| CheckedOrder {
                order_id: source.order_id.to_string(),
                date: source.place.0,
            })
            .collect(),
    };
    operation.make = vec![MakePdf {
        file: made.file.clone(),
        pages,
        sources: inputs,
    }];
    operation
}

fn carry_out(
    worker: &PdfWorker,
    files: &mut DateFiles,
    operation: &Operation,
    next: Day,
    made: Reprint,
) -> Result<ReprintOutcome, BatchError> {
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: Some(worker),
        operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: &|_| {},
    };
    match carry_and_commit(&job, files, work, next)? {
        Carried::Findings(findings) => Ok(ReprintOutcome::Findings(findings)),
        Carried::Committed(_) => Ok(ReprintOutcome::Made(made)),
    }
}

/// The label PDFs the sources' pages come from, and each page as [PDF, page from 0], in order.
fn pages_of(sources: &[Source]) -> (Vec<PdfSource>, Vec<[u32; 2]>) {
    let mut inputs: Vec<PdfSource> = Vec::new();
    let mut pages = Vec::new();
    for source in sources {
        let date = source.place.0;
        let at = inputs
            .iter()
            .position(|input| input.date == date && input.file == source.file)
            .unwrap_or_else(|| {
                inputs.push(PdfSource {
                    date,
                    file: source.file.clone(),
                });
                inputs.len() - 1
            });
        let at = u32::try_from(at).unwrap_or(u32::MAX);
        pages.extend((source.page_start..=source.page_end).map(|page| [at, u32::from(page) - 1]));
    }
    (inputs, pages)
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

/// Where `order_id` is on its date: an order saved again, its shipping changed, as the newest batch
/// saved it.
fn source(day: &Day, folder: &DateFolder, order_id: &OrderId) -> Result<Source, BatchError> {
    let not_saved = || BatchError::NotSaved {
        order_id: order_id.clone(),
        date: day.date,
    };
    let (batch, place, saved) = day
        .live
        .iter()
        .rev()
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
        file: input_name(batch, input.pdf, &input.sha256),
    })
}
