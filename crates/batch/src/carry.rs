//! A change carried out as its `operation.toml` says (save.md, *A change*): an undo's input PDFs
//! copied out, the inputs copied in, each PDF made, then its check; committed when the check
//! passes, or with its findings when the owner chose *Save anyway*. The same for a change begun
//! now and for one resumed at start.

use std::fs;
use std::path::{Path, PathBuf};

use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{BatchSaved, FindingKind, SavedFinding};
use packing_pdf::worker::PdfWorker;
use packing_pdf::{PdfError, read, write};
use packing_store::{
    Check, Code, CopyIn, DateFiles, Day, Operation, PdfSource, StoreError, VERIFIER_TYPES, Work,
    copy_in, is_input_name, sha256_of,
};
use packing_verify::{
    Account, BatchCheck, Findings, FixCheck, Found, RestoreCheck, verify_batch, verify_fix,
    verify_restore,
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
                    // What stopped the change is said, not what its clean-up met.
                    let _ = job.stop(files, work);
                    Err(error.into())
                }
            }
        }
        Err(error) => {
            let _ = job.stop(files, work);
            Err(error)
        }
    }
}

/// Findings stop the change, unless it is a save the owner chose *Save anyway* for: then they are
/// kept with the batch and its files written again. A Fix's are noted on their batches and do not
/// stop it, but for files that do not read.
fn settle_findings(
    job: &Job<'_>,
    work: &Work,
    next: &mut Day,
    checked: Checked,
) -> Result<Option<Findings>, BatchError> {
    let findings = match checked {
        Checked::Once(findings) => findings,
        Checked::ByBatch(by_batch) => return note_fix_findings(work, next, by_batch),
    };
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
        saved.errors.extend(findings.errors.iter().map(verifier));
        saved
            .warnings
            .extend(findings.warnings.iter().map(verifier));
    }
    work.stage(next)?;
    work.progress(Code::SavedAnyway, &[])?;
    Ok(None)
}

/// A Fix's findings, each on its batch: they replace the verifier's findings the batch kept, but
/// those about a group PDF not in the date folder, which the Fix did not look at. Findings on no
/// batch (the files written do not read) stop it.
fn note_fix_findings(
    work: &Work,
    next: &mut Day,
    by_batch: Vec<(u8, Findings)>,
) -> Result<Option<Findings>, BatchError> {
    if let Some((_, findings)) = by_batch.iter().find(|(batch, _)| *batch == 0) {
        return Ok(Some(findings.clone()));
    }
    let mut changed = false;
    for (batch, findings) in by_batch {
        let Some(live) = next.live.get_mut(&BatchId::new(batch)) else {
            continue;
        };
        let saved = &mut live.saved;
        let unseen = |finding: &SavedFinding| not_looked_at(work, saved, finding);
        let kept = |list: &[SavedFinding]| -> Vec<SavedFinding> {
            let verifier = |f: &SavedFinding| VERIFIER_TYPES.contains(&f.kind.as_str());
            (list.iter())
                .filter(|f| !verifier(f) || unseen(f))
                .cloned()
                .collect()
        };
        let mut errors = kept(&saved.errors);
        errors.extend(findings.errors.iter().map(verifier));
        let mut warnings = kept(&saved.warnings);
        warnings.extend(findings.warnings.iter().map(verifier));
        if (&errors, &warnings) != (&saved.errors, &saved.warnings) {
            (saved.errors, saved.warnings) = (errors, warnings);
            changed = true;
        }
    }
    if changed {
        work.stage(next)?;
    }
    Ok(None)
}

/// Whether `finding` is about a group PDF of `saved` that is not in the date folder.
fn not_looked_at(work: &Work, saved: &BatchSaved, finding: &SavedFinding) -> bool {
    let Some(code) = &finding.group else {
        return false;
    };
    let file = (saved.outputs.iter()).find(|output| output.group.as_ref() == Some(code));
    file.is_some_and(|output| !work.date_dir().join(&output.file).is_file())
}

/// A finding of the verifier as the batch keeps it: its type, the input or group PDF it is about,
/// and its words.
fn verifier(found: &Found) -> SavedFinding {
    SavedFinding {
        kind: FindingKind::new(found.kind),
        pdf: found.pdf.map(PdfId::new),
        page: None,
        order_id: None,
        group: found.group.clone(),
        answer: None,
        text: found.text.clone(),
    }
}

/// What a change's check found: once, or for a Fix by batch (0: on none).
pub(crate) enum Checked {
    Once(Findings),
    ByBatch(Vec<(u8, Findings)>),
}

/// Each PDF the change made, with its SHA-256, once its check passed and it is on the disk: after the
/// switch only these are moved in.
fn mark_checked(work: &Work, operation: &Operation) -> Result<(), StoreError> {
    for make in &operation.make {
        let path = work.dir().join(&make.file);
        (fs::OpenOptions::new().write(true).open(&path))
            .and_then(|file| file.sync_all())
            .map_err(|error| StoreError::refused(&path, error))?;
        let sha256 = sha256_of(&path)?;
        work.progress(Code::PdfChecked, &[sha256.as_str(), &make.file])?;
    }
    Ok(())
}

/// The copies, the PDFs and the check of `job`'s operation; the findings.
fn carry_out(job: &Job<'_>, work: &Work) -> Result<Checked, BatchError> {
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
    make_pdfs(job, work)?;
    job.progress(SaveStage::Verifying, 0, 1);
    Ok(check(work, &operation.check))
}

/// Make each PDF of the operation from its sources, opened and joined once for all of them.
fn make_pdfs(job: &Job<'_>, work: &Work) -> Result<(), BatchError> {
    let operation = job.operation;
    if operation.make.is_empty() {
        return Ok(());
    }
    let worker = job
        .worker
        .ok_or_else(|| StoreError::Rejected("PDFs are made with no PDF worker".into()))?;
    let mut sources: Vec<PathBuf> = Vec::new();
    let mut wanted = Vec::with_capacity(operation.make.len());
    for make in &operation.make {
        let mut opened = vec![None; make.sources.len()];
        let mut pages = Vec::with_capacity(make.pages.len());
        for &[source, page] in &make.pages {
            let source = source as usize;
            let known = opened.get_mut(source).ok_or_else(|| {
                StoreError::Rejected(format!("{} names a source it does not list", make.file))
            })?;
            let at = *known.get_or_insert_with(|| {
                let path = source_path(work, operation, &make.sources[source]);
                let at = sources.iter().position(|other| *other == path);
                at.unwrap_or_else(|| {
                    sources.push(path);
                    sources.len() - 1
                })
            });
            pages.push((at, page as usize));
        }
        wanted.push((pages, work.dir().join(&make.file)));
    }
    let made = wanted.len();
    job.progress(SaveStage::Writing, 0, made);
    let mut noted = Ok(());
    worker.run_telling(
        move |pdfium, tell| -> Result<(), PdfError> {
            let joined = write::Joined::of(pdfium, &read::open_all(pdfium, &sources)?)?;
            for (at, (pages, target)) in wanted.iter().enumerate() {
                joined.copy_pages(pages, target)?;
                // Nobody listens any more only when the save is over.
                let _ = tell.send(at);
            }
            Ok(())
        },
        &mut |at: usize| {
            if noted.is_ok() {
                noted = work.progress(Code::PdfMade, &[&operation.make[at].file]);
            }
            if at + 1 < made {
                job.progress(SaveStage::Writing, at + 1, made);
            }
        },
    )??;
    Ok(noted?)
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

/// An undo's input PDFs, the ones among `remove`, copied into its new folder, each on the disk and
/// compared with the original before that one goes.
fn copy_out(date_dir: &Path, folder: &Path, remove: &[String]) -> Result<(), StoreError> {
    fs::create_dir_all(folder).map_err(|error| StoreError::Io {
        path: folder.to_path_buf(),
        error,
    })?;
    for file in remove.iter().filter(|file| is_input_name(file)) {
        let source = date_dir.join(file);
        let copy = CopyIn {
            file: file.clone(),
            sha256: sha256_of(&source)?,
            size: fs::metadata(&source)
                .map_err(|error| StoreError::Io {
                    path: source.clone(),
                    error,
                })?
                .len(),
            source,
        };
        copy_in(&copy, folder)?;
    }
    Ok(())
}

fn check(work: &Work, check: &Check) -> Checked {
    let (date_dir, work_dir) = (work.date_dir(), work.dir());
    let once = match check {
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
        Check::Restore { file } => verify_restore(&RestoreCheck {
            date_dir,
            work_dir,
            file,
        }),
        Check::Fix => return Checked::ByBatch(verify_fix(&FixCheck { date_dir, work_dir })),
    };
    Checked::Once(once)
}
