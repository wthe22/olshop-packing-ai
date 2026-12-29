//! Step 20 (search.md, *A missing output*): a group PDF of a live batch that is not in the date
//! folder, made again from the inputs and the date's files, verified, then committed with the
//! date's files unchanged.

use packing_pdf::worker::PdfWorker;
use packing_store::{
    Check, DateFiles, MakePdf, Operation, OperationKind, PdfSource, StoreError, input_name,
};
use packing_verify::Findings;

use crate::BatchError;
use crate::carry::{Carried, Job, OnStop, carry_and_commit};

pub struct RestoreRequest<'a> {
    pub worker: &'a PdfWorker,
    /// The group PDF's name in the date folder.
    pub file: &'a str,
}

#[derive(Debug)]
pub enum RestoreOutcome {
    /// The file written again, and what failed after that.
    Restored(Vec<StoreError>),
    /// The verifier found something: nothing was kept.
    Findings(Findings),
}

pub fn restore(
    request: &RestoreRequest<'_>,
    files: &mut DateFiles,
) -> Result<RestoreOutcome, BatchError> {
    let day = files.day().clone();
    let folder = files.folder().clone();
    let (batch, live) = day
        .live
        .iter()
        .find(|(_, live)| live.output_files().iter().any(|file| file == request.file))
        .ok_or_else(|| BatchError::NoOutput {
            file: request.file.to_string(),
        })?;
    let saved = &live.saved;
    let group = saved
        .outputs
        .iter()
        .find(|o| o.file == request.file)
        .and_then(|o| o.group.as_ref())
        .expect("found above");

    // Only the inputs its orders come from: another input of the batch may be gone.
    let orders: Vec<_> = saved
        .orders
        .iter()
        .filter(|order| &order.group == group)
        .collect();
    let used: Vec<_> = saved
        .inputs
        .iter()
        .filter(|input| orders.iter().any(|order| order.pdf == input.pdf))
        .collect();
    let sources: Vec<PdfSource> = used
        .iter()
        .map(|input| PdfSource {
            date: folder.date(),
            file: input_name(*batch, input.pdf, &input.sha256),
        })
        .collect();
    let pages: Vec<[u32; 2]> = orders
        .iter()
        .flat_map(|order| {
            let at = used.iter().position(|i| i.pdf == order.pdf);
            (order.page_start..=order.page_end).filter_map(move |page| {
                at.map(|at| [u32::try_from(at).unwrap_or(u32::MAX), u32::from(page) - 1])
            })
        })
        .collect();
    let mut operation = Operation::new(OperationKind::MakeAgain, &day);
    operation.file = Some(request.file.to_string());
    operation.remove = vec![request.file.to_string()];
    operation.check = Check::Restore {
        file: request.file.to_string(),
    };
    operation.make = vec![MakePdf {
        file: request.file.to_string(),
        pages,
        sources,
    }];
    let work = files.begin(operation.clone())?;
    let job = Job {
        worker: Some(request.worker),
        operation: &operation,
        save_anyway: false,
        on_stop: OnStop::GiveUp,
        progress: &|_| {},
    };
    match carry_and_commit(&job, files, work, day.clone())? {
        Carried::Findings(findings) => Ok(RestoreOutcome::Findings(findings)),
        Carried::Committed(after_commit) => Ok(RestoreOutcome::Restored(after_commit)),
    }
}
