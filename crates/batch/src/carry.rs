//! A change carried out as its `operation.toml` says (save.md, *A change*): an undo's input PDFs
//! copied out, the inputs copied in, each PDF made, then its check; committed when the check
//! passes, or with its findings when the owner chose *Save anyway*. The same for a change begun
//! now and for one resumed at start.

use std::fs;
use std::path::{Path, PathBuf};

use packing_engine::record::SavedFinding;
use packing_pdf::worker::PdfWorker;
use packing_pdf::{read, write};
use packing_store::{
    Check, Code, DateFiles, Day, Operation, PdfSource, StoreError, Work, copy_in, is_input_name,
    sha256_of,
};
use packing_verify::{
    Account, BatchCheck, Findings, ReadAgainCheck, ReprintCheck, ReprintSource, RestoreCheck,
    verify_batch, verify_read_again, verify_reprint, verify_restore,
};

use crate::BatchError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveStage {
    CopyingInputs,
    Writing,
    Verifying,
    Saving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SaveProgress {
    pub stage: SaveStage,
    pub done: usize,
    pub total: usize,
}

/// What became of a change carried out.
#[derive(Debug)]
pub enum Carried {
    /// Committed: what failed after the switch, the change being saved all the same.
    Committed(Vec<StoreError>),
    /// The check found something and *Save anyway* was not chosen: the date did not change.
    Findings(Findings),
}

/// What a change stops on (an error, or findings without *Save anyway*) leaves: a change begun now
/// is given up; one resumed stays in its working folder, to be asked about again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OnStop {
    GiveUp,
    Keep,
}

pub(crate) struct Job<'a> {
    /// None for a change that makes no PDF.
    pub worker: Option<&'a PdfWorker>,
    pub operation: &'a Operation,
    /// *Save anyway* chosen now, for a resumed save that `operation.toml` does not say it of.
    pub save_anyway: bool,
    pub on_stop: OnStop,
    pub progress: &'a dyn Fn(SaveProgress),
}

impl Job<'_> {
    fn progress(&self, stage: SaveStage, done: usize, total: usize) {
        (self.progress)(SaveProgress { stage, done, total });
    }

    fn stop(&self, files: &DateFiles, work: Work) -> Result<(), StoreError> {
        match self.on_stop {
            OnStop::GiveUp => files.discard(work),
            OnStop::Keep => Ok(()),
        }
    }
}

/// Carry out `job`'s operation in `work`, then commit it as `next`.
pub(crate) fn carry_and_commit(
    job: &Job<'_>,
    files: &mut DateFiles,
    work: Work,
    mut next: Day,
) -> Result<Carried, BatchError> {
    let carried = carry_out(job, &work).and_then(|findings| {
        let stopped = settle_findings(job, &work, &mut next, findings)?;
        if stopped.is_none() {
            mark_checked(&work, job.operation)?;
        }
        Ok(stopped)
    });
    match carried {
        Ok(Some(findings)) => {
            job.stop(files, work)?;
            Ok(Carried::Findings(findings))
        }
        Ok(None) => {
            job.progress(SaveStage::Saving, 0, 1);
            match files.commit(&work, next) {
                Ok(after_commit) => Ok(Carried::Committed(after_commit)),
                Err(error) => {
                    job.stop(files, work)?;
                    Err(error.into())
                }
            }
        }
        Err(error) => {
            job.stop(files, work)?;
            Err(error)
        }
    }
}

/// Findings stop the change, unless it is a save the owner chose *Save anyway* for: then they are
/// kept with the batch and its `day.toml` written again.
fn settle_findings(
    job: &Job<'_>,
    work: &Work,
    next: &mut Day,
    findings: Findings,
) -> Result<Option<Findings>, BatchError> {
    if findings.is_clean() {
        return Ok(None);
    }
    let anyway = job.save_anyway || job.operation.save_anyway;
    let batch = match &job.operation.check {
        Check::Batch { batch, .. } if anyway => *batch,
        _ => return Ok(Some(findings)),
    };
    if let Some(live) = next.live.get_mut(&batch) {
        let saved = &mut live.saved;
        saved
            .errors
            .extend(findings.errors.iter().map(|text| verifier(text)));
        saved
            .warnings
            .extend(findings.warnings.iter().map(|text| verifier(text)));
    }
    work.stage(next)?;
    work.progress(Code::SavedAnyway, &[])?;
    Ok(None)
}

/// A finding of the verifier as the batch keeps it when saved anyway.
fn verifier(text: &str) -> SavedFinding {
    SavedFinding {
        pdf: None,
        text: text.to_string(),
    }
}

/// Each PDF the change made, with its SHA-256, once its check passed: after the switch only these
/// are moved in.
fn mark_checked(work: &Work, operation: &Operation) -> Result<(), StoreError> {
    for make in &operation.make {
        let sha256 = sha256_of(&work.dir().join(&make.file))?;
        work.progress(Code::PdfChecked, &[sha256.as_str(), &make.file])?;
    }
    Ok(())
}

/// The copies, the PDFs and the check of `job`'s operation; the findings.
fn carry_out(job: &Job<'_>, work: &Work) -> Result<Findings, BatchError> {
    let operation = job.operation;
    if let Some(folder) = &operation.copy_out_to {
        copy_out(work.date_dir(), folder, &operation.remove)?;
        work.progress(Code::CopiedOut, &[])?;
    }
    let copies = operation.copy.len();
    for (done, copy) in operation.copy.iter().enumerate() {
        job.progress(SaveStage::CopyingInputs, done, copies);
        copy_in(copy, work.dir())?;
    }
    if copies > 0 {
        work.progress(Code::InputsCopied, &[])?;
    }
    let made = operation.make.len();
    for (done, make) in operation.make.iter().enumerate() {
        job.progress(SaveStage::Writing, done, made);
        let sources = make
            .sources
            .iter()
            .map(|source| source_path(work, operation, source))
            .collect();
        let pages = make
            .pages
            .iter()
            .map(|&[source, page]| (source as usize, page as usize))
            .collect();
        let worker = job
            .worker
            .ok_or_else(|| StoreError::Rejected("PDFs are made with no PDF worker".into()))?;
        copy_pages(worker, sources, pages, work.dir().join(&make.file))?;
        work.progress(Code::PdfMade, &[&make.file])?;
    }
    job.progress(SaveStage::Verifying, 0, 1);
    Ok(check(work, &operation.check))
}

/// Copy `pages` — `(source, page index from 0)` — in their order from `sources` into `target`.
fn copy_pages(
    worker: &PdfWorker,
    sources: Vec<PathBuf>,
    pages: Vec<(usize, usize)>,
    target: PathBuf,
) -> Result<(), BatchError> {
    worker.run(move |pdfium| {
        let opened = read::open_all(pdfium, &sources)?;
        write::copy_pages(pdfium, &opened, &pages, &target)
    })??;
    Ok(())
}

/// A source of a PDF to make: in the working folder when the change copies it in, else in its
/// date's folder.
fn source_path(work: &Work, operation: &Operation, source: &PdfSource) -> PathBuf {
    let copied = work.dir().join(&source.file);
    match source.date == operation.date && copied.is_file() {
        true => copied,
        false => work
            .data_dir()
            .join(source.date.to_string())
            .join(&source.file),
    }
}

/// An undo's input PDFs, the ones among `remove`, copied into its new folder.
fn copy_out(date_dir: &Path, folder: &Path, remove: &[String]) -> Result<(), StoreError> {
    fs::create_dir_all(folder).map_err(|error| StoreError::Io {
        path: folder.to_path_buf(),
        error,
    })?;
    for file in remove.iter().filter(|file| is_input_name(file)) {
        let source = date_dir.join(file);
        fs::copy(&source, folder.join(file)).map_err(|error| StoreError::Io {
            path: source,
            error,
        })?;
    }
    Ok(())
}

fn check(work: &Work, check: &Check) -> Findings {
    let (date_dir, work_dir) = (work.date_dir(), work.dir());
    match check {
        Check::None => Findings::default(),
        Check::Batch { batch, accounts } => {
            let accounts: Vec<Account> = accounts
                .iter()
                .map(|account| Account {
                    name: account.name.clone(),
                    shops: account.shops.clone(),
                })
                .collect();
            verify_batch(&BatchCheck {
                date_dir,
                work_dir,
                batch: batch.get(),
                accounts: &accounts,
            })
        }
        Check::Reprint { number, orders } => {
            let orders: Vec<ReprintSource> = orders
                .iter()
                .map(|order| ReprintSource {
                    order_id: order.order_id.clone(),
                    date: order.date.to_string(),
                })
                .collect();
            verify_reprint(&ReprintCheck {
                data_dir: work.data_dir(),
                work_dir,
                number: *number,
                orders: &orders,
            })
        }
        Check::Restore { file } => verify_restore(&RestoreCheck {
            date_dir,
            work_dir,
            file,
        }),
        Check::ReadAgain => verify_read_again(&ReadAgainCheck { date_dir, work_dir }),
    }
}
