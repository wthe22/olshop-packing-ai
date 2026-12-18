//! The batch steps of the workflow over the crates that do the work: the chosen files read into a
//! draft (steps 3–10), the draft saved into the date's files (11–15), and what follows a save —
//! the marks, revert and the amend's read (16–18) — reprint and restore (19–20), the labels read
//! again (21) and the summaries.
//! The app and the command line both call them.

mod after;
mod amend;
mod carry;
mod correct;
mod differences;
mod draft;
mod error;
mod files;
mod pairing;
mod range;
mod read_again;
mod reprint;
mod reprinted;
mod restore;
mod resume;
mod reverted;
mod save;
mod summaries;
mod values;

pub use after::{
    Reverted, revert, set_printed, set_sent, without_label_order, write_legacy_orders,
};
pub use amend::{Amend, amend};
pub use carry::{SaveProgress, SaveStage};
pub use correct::Unseen;
pub use differences::{Difference, Field};
pub use draft::{Draft, FirstRead, ReadRequest, read_draft, read_draft_first};
pub use error::BatchError;
pub use files::{
    CheckedFiles, ChosenFile, FileProblem, UnreadableFile, check_files, look_at_files,
};
pub use pairing::{PageNow, PageRead, Reads};
pub use range::{RangeRequest, RangeSummary, range_summary, save_range_summary};
pub use read_again::{
    ReadAgain, ReadAgainOutcome, ReadAgainRequest, ReadAgainStep, commit_read_again,
    read_labels_again,
};
pub use reprint::{ReprintOutcome, ReprintRequest, reprint, restore_reprint};
pub use restore::{RestoreOutcome, RestoreRequest, restore};
pub use resume::{ResumeRequest, Resumed, discard, resume};
pub use reverted::RevertedPdfs;
pub use save::{SaveOutcome, SaveRequest, Saved, save};
pub use summaries::{SummaryOutcome, SummaryRequest, save_summary, summary_parts};
pub use values::{Problem, ProblemKind, value_problems};
