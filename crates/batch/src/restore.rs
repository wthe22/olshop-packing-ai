//! Step 20 (reprint.md, *Restore*): an output of a live batch that is missing, written again from the
//! inputs and the date's files — a group PDF by the reprint path, the summary PDF as at the save —
//! verified, then committed with the date's files unchanged.

use std::path::PathBuf;

use packing_engine::accounts::Account;
use packing_engine::workflows::Courier;
use packing_pdf::summary_pdf::{SummaryFacts, write_summary};
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, input_path, partial_dir};
use packing_verify::{Findings, RestoreCheck, verify_restore};

use crate::BatchError;
use crate::written::copy_pages;

pub struct RestoreRequest<'a> {
    pub worker: &'a PdfWorker,
    /// The output's name in the date folder.
    pub file: &'a str,
    pub app: &'a str,
    /// The couriers of `packing-workflows.toml`: a summary PDF names them.
    pub couriers: &'a [Courier],
    /// The accounts of `config.toml`: a summary PDF counts the orders of each.
    pub accounts: &'a [Account],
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
        .find(|(_, live)| live.saved.outputs.iter().any(|o| o.file == request.file))
        .ok_or_else(|| BatchError::NoOutput {
            file: request.file.to_string(),
        })?;
    let saved = &live.saved;
    let output = saved
        .outputs
        .iter()
        .find(|o| o.file == request.file)
        .expect("found above");
    let dir = folder.dir();
    let out = files.begin()?.join(request.file);

    let written = match &output.group {
        Some(group) => {
            let sources: Vec<PathBuf> = saved
                .inputs
                .iter()
                .map(|input| input_path(&folder, *batch, input.pdf, &input.sha256))
                .collect();
            let pages: Vec<(usize, usize)> = saved
                .orders
                .iter()
                .filter(|order| &order.group == group)
                .flat_map(|order| {
                    let at = saved.inputs.iter().position(|i| i.pdf == order.pdf);
                    (order.page_start..=order.page_end)
                        .filter_map(move |p| at.map(|at| (at, p as usize - 1)))
                })
                .collect();
            let count = pages.len();
            copy_pages(request.worker, sources, pages, out.clone()).map(|()| count)
        }
        None => {
            let (date, app) = (day.date, request.app.to_string());
            let printed = jiff::Zoned::now().strftime("%H:%M").to_string();
            let (record, target) = (saved.clone(), out.clone());
            let couriers = request.couriers.to_vec();
            let accounts = request.accounts.to_vec();
            let input_shops = day.input_shops.clone();
            request
                .worker
                .run(move |pdfium| {
                    write_summary(
                        pdfium,
                        &target,
                        &SummaryFacts {
                            date,
                            record: &record,
                            account: None,
                            app: &app,
                            couriers: &couriers,
                            accounts: &accounts,
                            input_shops: &input_shops,
                        },
                        &printed,
                    )
                })
                .map_err(BatchError::from)
                .and_then(|pages| pages.map_err(BatchError::from))
        }
    };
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
