//! `operation.toml`: the whole change, written once before anything else and never edited. With it
//! alone the change can be carried out again: the date's six files as they will be, each input PDF
//! to copy in and where from, the pages of each PDF to make, the files it takes away and the check
//! to run. Its last line is the SHA-256 of the text before it, as in `day.toml`.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::ids::BatchId;
use packing_engine::record::{Datetime, Sha256};
use serde::{Deserialize, Serialize};

use crate::StoreError;
use crate::day::{
    DAY_TOML, DateText, Day, LABEL_PAGES_CSV, PAGES_CSV, data_files, read_day, sealed, texts,
    unseal,
};
use crate::files::{sha256_of_bytes, write_replacing};

use super::progress::{self, Code};
use super::{OPERATION_TOML, remove_if_there};

/// 1.0: the change, its records, copies, PDFs to make and check.
pub const OPERATION_SCHEMA: &str = "1.0";

/// What the change is, as the question at start names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    Save,
    Amend,
    Undo,
    /// A group PDF written again.
    MakeAgain,
    /// The *Sent* mark or the **Printed** tick.
    Mark,
    /// Check data's **Fix**: the pages' values put right from the inputs read again.
    Fix,
    Migrate,
}

impl OperationKind {
    /// The kind as `operation.toml` and `progress.txt` write it.
    pub fn code(self) -> &'static str {
        match self {
            OperationKind::Save => "save",
            OperationKind::Amend => "amend",
            OperationKind::Undo => "undo",
            OperationKind::MakeAgain => "make_again",
            OperationKind::Mark => "mark",
            OperationKind::Fix => "fix",
            OperationKind::Migrate => "migrate",
        }
    }

    /// Whether it may print orders the date did not print before, or under another Order ID.
    pub(crate) fn prints_orders(self) -> bool {
        matches!(
            self,
            OperationKind::Save | OperationKind::Amend | OperationKind::Fix
        )
    }
}

/// The date's six files as the change leaves them, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Records {
    pub pages_csv: String,
    pub order_contents_csv: String,
    pub problems_toml: String,
    pub summary_toml: String,
    pub checksum_toml: String,
    pub day_toml: String,
}

impl Records {
    pub fn of(day: &Day) -> Self {
        let [
            (_, pages_csv),
            (_, order_contents_csv),
            (_, problems_toml),
            (_, summary_toml),
            (_, checksum_toml),
            (_, day_toml),
        ] = texts(day);
        Records {
            pages_csv,
            order_contents_csv,
            problems_toml,
            summary_toml,
            checksum_toml,
            day_toml,
        }
    }

    /// Each file by the name its format gives it, in the order a change writes them: `day.toml`
    /// last.
    pub fn files(&self) -> [(&'static str, &String); 6] {
        let [pages, contents, problems, summary, checksum] = data_files(&self.day_toml);
        [
            (pages, &self.pages_csv),
            (contents, &self.order_contents_csv),
            (problems, &self.problems_toml),
            (summary, &self.summary_toml),
            (checksum, &self.checksum_toml),
            (DAY_TOML, &self.day_toml),
        ]
    }
}

/// An input PDF copied into the working folder as `file` from `source`, whose bytes must hash to
/// `sha256`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyIn {
    pub file: String,
    pub source: PathBuf,
    pub sha256: Sha256,
    pub size: u64,
}

/// A stored PDF a made PDF takes pages from: in the working folder when the change copies it in,
/// else in its date's folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfSource {
    pub date: Date,
    pub file: String,
}

/// A PDF the change makes, `file` in the working folder: each page `[source, page from 0]`, in order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MakePdf {
    pub file: String,
    pub pages: Vec<[u32; 2]>,
    pub sources: Vec<PdfSource>,
}

/// An account as the batch check knows it: its name and the shop names it lists.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckedAccount {
    pub name: String,
    pub shops: Vec<String>,
}

/// The check the change runs before its switch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    None,
    Batch {
        batch: BatchId,
        accounts: Vec<CheckedAccount>,
    },
    Restore {
        file: String,
    },
    /// Check data's **Fix**: the verifier's V2 to V5 on every batch.
    Fix,
}

/// The whole change of a date.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    pub schema: String,
    pub operation: OperationKind,
    pub date: Date,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<BatchId>,
    /// The PDF a *make again* writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The SHA-256 the date's `day.toml` named when the change began; none: there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub began_from: Option<String>,
    /// The SHA-256 of the date's `checksum.toml` when the change began; none: there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub began_from_checksum: Option<String>,
    pub start_time: Datetime,
    pub app_version: String,
    /// The owner chose *Save anyway*: the check's findings are kept with the batch.
    #[serde(default)]
    pub save_anyway: bool,
    /// An undo's new folder that the input PDFs among `remove` are copied into first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_out_to: Option<PathBuf>,
    /// The files of the date the change takes away.
    #[serde(default)]
    pub remove: Vec<String>,
    pub check: Check,
    pub records: Records,
    #[serde(default)]
    pub copy: Vec<CopyIn>,
    #[serde(default)]
    pub make: Vec<MakePdf>,
}

impl Operation {
    /// A change of `next`'s date to `next`, begun now, that copies, makes and takes away nothing.
    pub fn new(operation: OperationKind, next: &Day) -> Self {
        Operation {
            schema: OPERATION_SCHEMA.to_string(),
            operation,
            date: next.date,
            batch: None,
            file: None,
            began_from: None,
            began_from_checksum: None,
            start_time: Datetime::now(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            save_anyway: false,
            copy_out_to: None,
            remove: Vec::new(),
            check: Check::None,
            records: Records::of(next),
            copy: Vec::new(),
            make: Vec::new(),
        }
    }
}

impl Operation {
    /// The date as the change leaves it, read from its records.
    pub fn next_day(&self) -> Result<Day, StoreError> {
        let records = &self.records;
        let text = DateText {
            day: &records.day_toml,
            pages: &records.pages_csv,
            contents: &records.order_contents_csv,
            problems: &records.problems_toml,
        };
        read_day(self.date, &text).map_err(StoreError::Damaged)
    }
}

/// Write `operation.toml` whole, sealed, through a temporary file; its SHA-256.
pub(crate) fn write(dir: &Path, operation: &Operation) -> Result<String, StoreError> {
    let (text, seal) = text_of(operation)?;
    write_replacing(&dir.join(OPERATION_TOML), text.as_bytes())?;
    Ok(seal)
}

/// `operation.toml`, sealed, and its SHA-256.
fn text_of(operation: &Operation) -> Result<(String, String), StoreError> {
    let text = toml::to_string(operation).map_err(|error| {
        StoreError::Rejected(format!("the change cannot be written down: {error}"))
    })?;
    let seal = sha256_of_bytes(text.as_bytes());
    Ok((sealed(text, &seal), seal.as_str().to_string()))
}

/// A change not switched yet, begun when a date's pages were in `pages.csv`, as this copy writes a
/// date; any other is itself. `progress.txt` names the new `operation.toml` before it replaces the
/// older one, so a stop between the two leaves a change that can still be resumed.
pub(crate) fn in_this_format(
    dir: &Path,
    mut operation: Operation,
) -> Result<Operation, StoreError> {
    if operation.records.files()[0].0 == LABEL_PAGES_CSV {
        return Ok(operation);
    }
    operation.records = Records::of(&operation.next_day()?);
    let (text, seal) = text_of(&operation)?;
    progress::append(dir, Code::OperationWritten, &[&seal])?;
    write_replacing(&dir.join(OPERATION_TOML), text.as_bytes())?;
    remove_if_there(&dir.join(PAGES_CSV))?;
    Ok(operation)
}

/// `operation.toml` of `dir` and its SHA-256, when it is there, whole and reads; none otherwise.
pub(crate) fn read(dir: &Path) -> Option<(Operation, String)> {
    let bytes = fs::read(dir.join(OPERATION_TOML)).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let (body, seal) = unseal(&text)?;
    if sha256_of_bytes(body.as_bytes()).as_str() != seal {
        return None;
    }
    let operation = toml::from_str::<Operation>(body).ok()?;
    Some((operation, seal.to_string()))
}
