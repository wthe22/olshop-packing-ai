use std::fmt;

use jiff::civil::Date;
use packing_engine::repeats::ChoiceError;
use packing_engine::rules::FilterError;
use packing_engine::sorting::FileNameError;
use packing_pdf::PdfError;
use packing_store::StoreError;

/// Why a batch step stopped. Nothing of the date changed, except where a variant says so.
#[derive(Debug)]
pub enum BatchError {
    Pdf(PdfError),
    Store(StoreError),
    Choice(ChoiceError),
    /// The draft keeps no order: each was saved earlier, left out or not read.
    NoOrders,
    /// Chosen files that do not open as a PDF, by name.
    Unreadable {
        files: Vec<String>,
    },
    /// A chosen file's bytes are not the ones that were read.
    FileChanged {
        file: String,
    },
    FileName(FileNameError),
    /// The date has no live batch to revert or amend.
    NoBatch,
    /// The draft amends a batch that is no longer the newest live one.
    NotNewest,
    /// Another copy of the app saved or reverted a batch of the date after the draft was read,
    /// and the draft's orders would differ.
    DateChanged,
    /// A filter of the sort rule an amend takes from the batch's record does not parse.
    Rule(FilterError),
    /// An input Check data or the migration reads is missing.
    InputChanged {
        file: String,
        date: Date,
    },
    /// A restore names a file that is no output of a live batch.
    NoOutput {
        file: String,
    },
    /// The pages copied for a reprint are not the group PDF's.
    NotReprinted {
        file: String,
    },
    /// An input Check data reads has another page count than saved: another file's bytes.
    PageCount {
        file: String,
        saved: u16,
        now: u16,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchError::Pdf(error) => error.fmt(f),
            BatchError::Store(error) => error.fmt(f),
            BatchError::Choice(error) => error.fmt(f),
            BatchError::NoOrders => {
                f.write_str("Every order is left out, so there is nothing to save.")
            }
            BatchError::Unreadable { files } => write!(
                f,
                "{} cannot be read as a PDF. Remove it to read the labels.",
                files.join(", ")
            ),
            BatchError::FileChanged { file } => write!(
                f,
                "{file} changed after it was read. Read the labels again."
            ),
            BatchError::FileName(error) => error.fmt(f),
            BatchError::NoBatch => f.write_str("This date has no saved batch."),
            BatchError::NotNewest => f.write_str(
                "Nothing was saved. Another copy of the app changed this date: the batch being \
                 amended is no longer the newest.",
            ),
            BatchError::DateChanged => f.write_str(
                "Nothing was saved: another copy of the app changed this date. Read the labels again.",
            ),
            BatchError::Rule(error) => write!(f, "The batch's sort rule has an error: {error}"),
            BatchError::InputChanged { file, date } => write!(
                f,
                "{file} of {} is missing, so its labels cannot be read.",
                date.strftime("%a, %-d %b %Y")
            ),
            BatchError::NoOutput { file } => {
                write!(f, "{file} is not a file of a saved batch of this date.")
            }
            BatchError::NotReprinted { file } => write!(
                f,
                "The pages to print did not match {file}. Nothing was printed."
            ),
            BatchError::PageCount { file, saved, now } => write!(
                f,
                "{file} has {now} pages, but had {saved} when it was saved, so its labels cannot be \
                 read."
            ),
        }
    }
}

impl std::error::Error for BatchError {}

impl From<PdfError> for BatchError {
    fn from(error: PdfError) -> Self {
        BatchError::Pdf(error)
    }
}

impl From<StoreError> for BatchError {
    fn from(error: StoreError) -> Self {
        BatchError::Store(error)
    }
}

impl From<ChoiceError> for BatchError {
    fn from(error: ChoiceError) -> Self {
        BatchError::Choice(error)
    }
}
