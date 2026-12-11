//! The independent verifier (verification.md): checks a change's outputs against the date's files
//! about to be committed (`day.toml`, `orders.csv`, `order-contents.toml` in `.partial/`). It reads
//! them, and the date's current files, into types of its own, takes its expected side from the
//! inputs and those files, never from the files it checks, and uses no other crate of the
//! workspace and no PDFium.

mod date_files;
mod digest;
mod files;
mod ledger;
mod orders_csv;
mod read_again;
mod record;
mod reprint;
mod restore;
mod summary;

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

/// What a batch is checked against: the date folder, which holds the inputs and the date's current
/// files (none on a date's first save), and `.partial/`, which holds the new group PDFs, summary
/// PDF and the three files as they will be. The batch is a new one (the newest live + 1, or 1) or
/// an amend of the newest live batch.
pub struct BatchCheck<'a> {
    pub date_dir: &'a Path,
    pub partial_dir: &'a Path,
    pub batch: u8,
    pub accounts: &'a [Account],
}

/// What a reprint is checked against: the data folder (each order's date folder is
/// `data_dir/<date>/`), today's `.partial/` with the reprint file and today's three files as they
/// will be, the reprint's number there and its orders in printing order.
pub struct ReprintCheck<'a> {
    pub data_dir: &'a Path,
    pub partial_dir: &'a Path,
    pub number: u8,
    pub orders: &'a [ReprintSource],
}

/// An order reprinted and the date it was saved on (`2026-10-07`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReprintSource {
    pub order_id: String,
    pub date: String,
}

/// What a restored output is checked against: the date folder, which holds the inputs and the
/// date's current files, `.partial/`, which holds the file written again, and the output's name (a
/// group PDF's `output_path` or a `summary_pdf_path`).
pub struct RestoreCheck<'a> {
    pub date_dir: &'a Path,
    pub partial_dir: &'a Path,
    pub file: &'a str,
}

/// What a date's labels read again are checked against: the date folder, which holds the inputs and
/// the group PDFs as they are, and `.partial/`, which holds the three files as they will be.
pub struct ReadAgainCheck<'a> {
    pub date_dir: &'a Path,
    pub partial_dir: &'a Path,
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

/// The findings, errors and warnings apart, each in plain words.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Findings {
    pub errors: Vec<String>,
    /// Only the right pages of a group PDF in another order.
    pub warnings: Vec<String>,
}

impl Findings {
    pub fn is_clean(&self) -> bool {
        self.errors.is_empty() && self.warnings.is_empty()
    }

    pub(crate) fn error(&mut self, text: String) {
        self.errors.push(text);
    }

    pub(crate) fn warning(&mut self, text: String) {
        self.warnings.push(text);
    }
}

/// Run V2 to V6 on a batch before its commit.
pub fn verify_batch(check: &BatchCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    let Some(new) = read_partial(check.partial_dir, &mut findings) else {
        return findings;
    };
    let Some(batch) = new.batch(check.batch) else {
        findings.error(format!("the new day.toml holds no batch {}", check.batch));
        return findings;
    };
    let mut live = match DateFiles::read(check.date_dir) {
        Ok(current) => current.map(|current| current.live()).unwrap_or_default(),
        Err(why) => {
            findings.error(why);
            return findings;
        }
    };
    let newest = live.keys().next_back().copied();
    if newest == Some(batch.id) {
        live.remove(&batch.id);
    }
    let inputs = files::check_inputs(&batch, check.date_dir, &mut findings);
    ledger::check_ledger(&batch, &mut findings);
    ledger::check_number(batch.id, newest, &mut findings);
    ledger::check_orders(&batch, &live, &mut findings);
    ledger::check_accounts(check.accounts, &mut findings);
    files::check_group_pdfs(
        &batch,
        &inputs,
        check.partial_dir,
        files::GroupPdfs::Every,
        &mut findings,
    );
    summary::check_summary(&batch, check.partial_dir, &mut findings);
    findings
}

/// V6 on a summary of a live batch saved on request: of all accounts, or of the account's orders
/// only.
pub fn verify_batch_summary(check: &BatchSummaryCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    match DateFiles::read(check.date_dir) {
        Ok(date) => match date.and_then(|date| date.batch(check.batch)) {
            Some(batch) => summary::check_batch_summary(&batch, check, &mut findings),
            None => findings.error(format!("batch {} is not live", check.batch)),
        },
        Err(why) => findings.error(why),
    }
    findings
}

/// V2 and V5 on a reprint before its commit.
pub fn verify_reprint(check: &ReprintCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    if let Some(today) = read_partial(check.partial_dir, &mut findings) {
        reprint::check_reprint(check, &today, &mut findings);
    }
    findings
}

/// The checks of the save for the one output a restore writes again.
pub fn verify_restore(check: &RestoreCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    match DateFiles::read(check.date_dir) {
        Ok(Some(date)) => restore::check_restore(check, &date, &mut findings),
        Ok(None) => findings.error(format!("{} is not an output of a live batch", check.file)),
        Err(why) => findings.error(why),
    }
    findings
}

/// V2 to V5 on every live batch of a date whose labels were read again, before its commit.
pub fn verify_read_again(check: &ReadAgainCheck<'_>) -> Findings {
    let mut findings = Findings::default();
    if let Some(new) = read_partial(check.partial_dir, &mut findings) {
        read_again::check_read_again(check, &new, &mut findings);
    }
    findings
}

/// The three files of `.partial/`; a finding when they do not read or are not there.
fn read_partial(partial_dir: &Path, findings: &mut Findings) -> Option<DateFiles> {
    match DateFiles::read(partial_dir) {
        Ok(Some(files)) => Some(files),
        Ok(None) => {
            findings.error(format!(
                "{} was not written",
                partial_dir.join(date_files::DAY).display()
            ));
            None
        }
        Err(why) => {
            findings.error(why);
            None
        }
    }
}

/// The page digests of a PDF, in page order: what a page draws, however it is stored.
pub fn page_digests(path: &Path) -> Option<Vec<u64>> {
    let doc = lopdf::Document::load(path).ok()?;
    Some(digest::Digester::new(&doc).pages())
}
