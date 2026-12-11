//! Step 20 (reprint.md, *Restore*): a group PDF of a live batch that is not in the date folder,
//! written again from the inputs and the date's files by the reprint path, verified, then committed
//! with the date's files unchanged.

use std::path::PathBuf;

use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, input_path, partial_dir};
use packing_verify::{Findings, RestoreCheck, verify_restore};

use crate::BatchError;
use crate::written::copy_pages;

pub struct RestoreRequest<'a> {
    pub worker: &'a PdfWorker,
    /// The group PDF's name in the date folder.
    pub file: &'a str,
}

#[derive(Debug)]
pub enum RestoreOutcome {
    /// The file written again.
    Restored(String),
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
    let dir = folder.dir();
    let out = files.begin()?.join(request.file);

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
    let sources: Vec<PathBuf> = used
        .iter()
        .map(|input| input_path(&folder, *batch, input.pdf, &input.sha256))
        .collect();
    let pages: Vec<(usize, usize)> = orders
        .iter()
        .flat_map(|order| {
            let at = used.iter().position(|i| i.pdf == order.pdf);
            (order.page_start..=order.page_end)
                .filter_map(move |p| at.map(|at| (at, p as usize - 1)))
        })
        .collect();
    let count = pages.len();
    let written = copy_pages(request.worker, sources, pages, out.clone()).map(|()| count);
    if let Err(error) = written.and_then(|_| Ok(files.stage(&day)?)) {
        files.discard()?;
        return Err(error);
    }
    let findings = verify_restore(&RestoreCheck {
        date_dir: dir,
        partial_dir: &partial_dir(dir),
        file: request.file,
    });
    if !findings.is_clean() {
        files.discard()?;
        return Ok(RestoreOutcome::Findings(findings));
    }
    files.commit(day.clone(), &[request.file.to_string()])?;
    Ok(RestoreOutcome::Restored(request.file.to_string()))
}
