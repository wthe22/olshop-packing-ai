//! The independent verifier (verification.md): checks a change's outputs against the date's files
//! about to be committed (`day.toml`, `label-pages.csv`, `order-contents.csv`, `problems.toml` in the
//! change's working folder). It reads them, and the date's current files, into types of its own,
//! takes its expected side from the inputs and those files, never from the files it checks, and
//! uses no other crate of the workspace and no PDFium.

mod csv;
mod date_files;
mod digest;
mod files;
mod fix;
mod ledger;
mod record;
mod restore;
mod summary;

use std::num::NonZeroUsize;
use std::path::Path;

use date_files::DateFiles;

/// The account of an order whose shop no account lists (accounts.md, *No account*).
pub const NO_ACCOUNT: &str = "No account";

/// An account of `config.toml`: its name and the shop names it lists. An order's account is the one
/// that lists its shop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Account {
    pub name: String,
    pub shops: Vec<String>,
}

/// What a batch is checked against: the date folder, which holds the date's current files (none on
/// a date's first save), and the working folder, which holds the batch's inputs, the new group PDFs
/// and the three files as they will be. The batch is a new one (the newest live + 1, or 1) or an
/// amend of the newest live batch.
pub struct BatchCheck<'a> {
    pub date_dir: &'a Path,
    pub work_dir: &'a Path,
    pub batch: u8,
    pub accounts: &'a [Account],
}

/// What a restored output is checked against: the date folder, which holds the inputs and the
/// date's current files, the working folder, which holds the file written again, and the output's name (a
/// group PDF's `output_path` or a `summary_pdf_path`).
pub struct RestoreCheck<'a> {
    pub date_dir: &'a Path,
    pub work_dir: &'a Path,
    pub file: &'a str,
}

/// What a date after Check data's Fix is checked against: the date folder, which holds the inputs
/// and the group PDFs as they are, and the working folder, which holds the date's files as they
/// will be.
pub struct FixCheck<'a> {
    pub date_dir: &'a Path,
    pub work_dir: &'a Path,
}

/// What a batch's summary saved on request is checked against: the date folder with its current
/// files, the live batch, the account (none: all accounts), the accounts of `config.toml` and the
/// file written.
pub struct BatchSummaryCheck<'a> {
    pub date_dir: &'a Path,
    pub batch: u8,
    pub account: Option<&'a str>,
    pub accounts: &'a [Account],
    pub path: &'a Path,
}

/// The verifier's types of finding, as `problems.toml` stores a batch saved anyway: something the
/// record writes that is not there; something there more than once; an Order ID saved twice; an
/// input missing or not as saved; a page in another group PDF than the record puts it; and, a
/// warning only, a group PDF whose pages are all there in another order.
pub const MISSING: &str = "missing";
pub const DOUBLED: &str = "doubled";
pub const ORDER_ID_TWICE: &str = "order_id_twice";
pub const NO_INPUT: &str = "no_input";
pub const SPLIT_OVER_FILES: &str = "split_over_files";
pub const OTHER_ORDER_OF_PAGES: &str = "other_order_of_pages";

/// A finding: its type (one of the six above), the input or the group PDF it is about, if one,
/// and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub kind: &'static str,
    pub pdf: Option<u8>,
    pub group: Option<String>,
    pub text: String,
}

/// What a finding is about: the batch, one of its inputs, or one of its group PDFs.
#[derive(Clone, Copy)]
pub(crate) enum About<'a> {
    Batch,
    Input(u8),
    Group(&'a str),
}

/// The findings, errors and warnings apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Findings {
    pub errors: Vec<Found>,
    /// A group PDF in another order, an input changed since it was saved.
    pub warnings: Vec<Found>,
}

impl Findings {
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty() && self.warnings.is_empty()
    }

    /// The words of each error, in order.
    pub fn error_texts(&self) -> Vec<String> {
        self.errors.iter().map(|found| found.text.clone()).collect()
    }

    /// The words of each warning, in order.
    pub fn warning_texts(&self) -> Vec<String> {
        self.warnings
            .iter()
            .map(|found| found.text.clone())
            .collect()
    }

    pub(crate) fn error(&mut self, kind: &'static str, about: About<'_>, text: String) {
        self.errors.push(found(kind, about, text));
    }

    pub(crate) fn warning(&mut self, kind: &'static str, about: About<'_>, text: String) {
        self.warnings.push(found(kind, about, text));
    }
}

fn found(kind: &'static str, about: About<'_>, text: String) -> Found {
    let (pdf, group) = match about {
        About::Batch => (None, None),
        About::Input(pdf) => (Some(pdf), None),
        About::Group(code) => (None, Some(code.to_string())),
    };
    Found {
        kind,
        pdf,
        group,
        text,
    }
}

/// Run V2 to V6 on a batch before its commit.
pub fn verify_batch(check: &BatchCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    let Some(new) = read_staged(check.work_dir, &mut findings) else {
        return findings;
    };
    let Some(batch) = new.batch(check.batch) else {
        let text = format!("the new day.toml holds no batch {}", check.batch);
        findings.error(MISSING, About::Batch, text);
        return findings;
    };
    let mut live = match DateFiles::read(check.date_dir) {
        Ok(current) => current.map(|current| current.live()).unwrap_or_default(),
        Err(why) => {
            findings.error(MISSING, About::Batch, why);
            return findings;
        }
    };
    let newest = live.keys().next_back().copied();
    if newest == Some(batch.id) {
        live.remove(&batch.id);
    }
    let inputs = files::check_inputs(&batch, &[check.work_dir, check.date_dir], &mut findings);
    ledger::check_ledger(&batch, &mut findings);
    ledger::check_number(batch.id, newest, &mut findings);
    ledger::check_orders(&batch, &live, &mut findings);
    ledger::check_accounts(check.accounts, &mut findings);
    files::check_group_pdfs(
        &batch,
        &inputs,
        check.work_dir,
        files::GroupPdfs::Every,
        &mut findings,
    );
    findings
}

/// V6 on a summary of a live batch saved on request: of all accounts, or of the account's orders
/// only. A summary on request is no save: its findings are shown, never stored, and each is a
/// [`MISSING`].
pub fn verify_batch_summary(check: &BatchSummaryCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    match DateFiles::read(check.date_dir) {
        Ok(date) => match date.and_then(|date| date.batch(check.batch)) {
            Some(batch) => summary::check_batch_summary(&batch, check, &mut findings),
            None => {
                let text = format!("batch {} is not a saved batch of this date", check.batch);
                findings.error(MISSING, About::Batch, text);
            }
        },
        Err(why) => findings.error(MISSING, About::Batch, why),
    }
    findings
}

/// The checks of the save for the one output a restore writes again.
pub fn verify_restore(check: &RestoreCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    match DateFiles::read(check.date_dir) {
        Ok(Some(date)) => restore::check_restore(check, &date, &mut findings),
        Ok(None) => {
            let text = format!(
                "{} is not an output PDF of a saved batch of this date",
                check.file
            );
            findings.error(MISSING, About::Batch, text);
        }
        Err(why) => findings.error(MISSING, About::Batch, why),
    }
    findings
}

/// V2 to V5 on every live batch of a date after Check data's Fix, before its commit, each finding
/// with the batch it is of.
pub fn verify_fix(check: &FixCheck<'_>) -> Vec<(u8, Findings)> {
    let mut findings = Findings::default();
    match read_staged(check.work_dir, &mut findings) {
        Some(new) => fix::check_fix(check, &new),
        None => vec![(0, findings)],
    }
}

/// The files of the working folder; a finding when they do not read or are not there.
fn read_staged(work_dir: &Path, findings: &mut Findings) -> Option<DateFiles> {
    match DateFiles::read(work_dir) {
        Ok(Some(files)) => Some(files),
        Ok(None) => {
            let text = format!(
                "{} was not written",
                work_dir.join(date_files::DAY).display()
            );
            findings.error(MISSING, About::Batch, text);
            None
        }
        Err(why) => {
            findings.error(MISSING, About::Batch, why);
            None
        }
    }
}

/// The page digests of a PDF, in page order: what a page draws, however it is stored.
pub fn page_digests(path: &Path) -> Option<Vec<u64>> {
    let doc = lopdf::Document::load(path).ok()?;
    Some(digest::Digester::new(&doc, &digest::Unpacked::default()).pages())
}

/// The check of a reprint: whether page *k* of `copy` draws what page `pages[k]`, counted from 1, of
/// the PDF at `source` does, with no page more or less.
pub fn is_reprint_of(source: &Path, pages: &[NonZeroUsize], copy: &[u8]) -> bool {
    let (Ok(source), Ok(copy)) = (
        lopdf::Document::load(source),
        lopdf::Document::load_mem(copy),
    ) else {
        return false;
    };
    let unpacked = digest::Unpacked::default();
    let wanted = digest::Digester::new(&source, &unpacked).pages_at(pages);
    wanted == Some(digest::Digester::new(&copy, &unpacked).pages())
}
