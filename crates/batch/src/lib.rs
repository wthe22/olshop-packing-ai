//! The batch steps of the workflow over the crates that do the work: the chosen files read into a
//! draft (steps 3–10), the draft saved into the date's files (11–15), and what follows a save —
//! the marks, revert and the amend's read (16–18) — reprint and restore (19–20), the labels read
//! again (21) and the summaries.
//! The app and the command line both call them.

mod after;
mod amend;
mod draft;
mod error;
mod files;
mod read_again;
mod reprint;
mod restore;
mod reverted;
mod save;
mod summaries;
mod written;

pub use after::{Reverted, revert, set_printed, set_sent};
pub use amend::{Amend, amend};
pub use draft::{Draft, ReadRequest, read_draft};
pub use error::BatchError;
pub use files::{CheckedFiles, ChosenFile, check_files, look_at_files};
pub use read_again::{
    Column, EmptyCell, ReadAgain, ReadAgainOutcome, ReadAgainRequest, ReadAgainStep,
    commit_read_again, empty_cells, read_labels_again,
};
pub use reprint::{ReprintOutcome, ReprintRequest, reprint};
pub use restore::{RestoreOutcome, RestoreRequest, restore};
pub use reverted::RevertedPdfs;
pub use save::{SaveOutcome, SaveProgress, SaveRequest, SaveStage, Saved, save};
pub use summaries::{
    AccountSummaryOutcome, AccountSummaryRequest, BatchSummaryRequest, DAY_SUMMARY_PDF,
    DaySummaryRequest, account_summary, account_summary_file, batch_summary_parts, day_summary,
    day_summary_file, day_summary_parts,
};
