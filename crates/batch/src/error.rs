use std::fmt;

use jiff::civil::Date;
use packing_engine::copies::CopiesStop;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::repeats::ChoiceError;
use packing_engine::rules::RulesError;
use packing_engine::sorting::FileNameError;
use packing_pdf::PdfError;
use packing_store::StoreError;

/// Why a batch step stopped. Nothing of the date changed, except where a variant says so.
#[derive(Debug)]
pub enum BatchError {
    Pdf(PdfError),
    Store(StoreError),
    /// A page that cannot be placed.
    Stop(CopiesStop),
    Choice(ChoiceError),
    AllSavedEarlier {
        orders: usize,
    },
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
    Rule(RulesError),
    /// A reprint names an order no live batch of that date holds.
    NotSaved {
        order_id: OrderId,
        date: Date,
    },
    /// An input a reprint needs is missing or not the bytes the date's files name.
    InputUnusable {
        file: String,
        date: Date,
    },
    /// An input Read labels again reads is missing or not the bytes the date's files name.
    InputChanged {
        file: String,
        date: Date,
    },
    /// A restore names a file that is no output of a live batch.
    NoOutput {
        file: String,
    },
    TooManyReprints,
    /// An order of the batch has no account yet: the shop prompt is not answered.
    NoAccount {
        order_id: OrderId,
    },
    /// A batch whose labels, read again, do not give back its group PDFs as they are.
    NotReadAgain {
        batch: BatchId,
        why: String,
    },
    /// An undo or amend would take out orders this reprint holds.
    Reprinted {
        number: u8,
        date: Date,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchError::Pdf(error) => error.fmt(f),
            BatchError::Store(error) => error.fmt(f),
            BatchError::Stop(stop) => stop.fmt(f),
            BatchError::Choice(error) => error.fmt(f),
            BatchError::AllSavedEarlier { orders } => {
                write!(f, "All {orders} orders were already saved today.")
            }
            BatchError::Unreadable { files } => write!(
                f,
                "{} cannot be read as a PDF. It may be damaged or still downloading. Download it again.",
                files.join(", ")
            ),
            BatchError::FileChanged { file } => write!(
                f,
                "{file} changed after it was read. Read the labels again."
            ),
            BatchError::FileName(error) => error.fmt(f),
            BatchError::NoBatch => f.write_str("This date has no saved batch."),
            BatchError::NotNewest => {
                f.write_str("The batch being amended is no longer the newest one.")
            }
            BatchError::DateChanged => f.write_str(
                "Another copy of the app saved or reverted a batch of this date after these labels were read. Nothing was saved: read the labels again.",
            ),
            BatchError::Rule(error) => write!(f, "the batch's sort rule: {error}"),
            BatchError::NotSaved { order_id, date } => {
                write!(f, "Order {order_id} is not saved on {date}.")
            }
            BatchError::InputUnusable { file, date } => write!(
                f,
                "{file}, an input of {date}, is missing or has changed. It cannot be printed again."
            ),
            BatchError::InputChanged { file, date } => write!(
                f,
                "{file}, an input of {date}, is missing or has changed: its labels cannot be read."
            ),
            BatchError::NoOutput { file } => {
                write!(f, "{file} is not a file of a saved batch of this date.")
            }
            BatchError::TooManyReprints => f.write_str("This date has too many reprints."),
            BatchError::NoAccount { order_id } => {
                write!(f, "Order {order_id} has no account yet: answer which account its shop belongs to.")
            }
            BatchError::NotReadAgain { batch, why } => {
                write!(f, "Batch {batch} cannot be read again: {why}. Nothing was written.")
            }
            BatchError::Reprinted { number, date } => write!(
                f,
                "Reprint {number} of {date} holds orders of this batch, so they cannot be taken out of it."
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

impl From<CopiesStop> for BatchError {
    fn from(stop: CopiesStop) -> Self {
        BatchError::Stop(stop)
    }
}

impl From<ChoiceError> for BatchError {
    fn from(error: ChoiceError) -> Self {
        BatchError::Choice(error)
    }
}
