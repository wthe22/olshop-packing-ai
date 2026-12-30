//! The batch steps of the workflow over the crates that do the work: the chosen files read into a
//! draft (steps 3–10), the draft saved into the date's files (11–15), and what follows a save —
//! the marks, a reprint, revert and the amend's read (16–18) — a missing group PDF made again (20), Check
//! data's Check and Fix (21), the migration of a date of 3.x and the summaries.
//! The app and the command line both call them.

mod after;
mod amend;
mod carry;
mod correct;
mod differences;
mod draft;
mod error;
mod files;
mod fix;
mod migrate;
mod pairing;
mod range;
mod reprint;
mod restore;
mod resume;
mod reverted;
mod save;
mod summaries;
mod values;

pub use after::{Reverted, revert, set_printed, set_sent};
pub use amend::{Amend, Interrupted, amend, interrupted};
pub use carry::{SaveProgress, SaveStage};
pub use correct::Unseen;
pub use differences::{Difference, Field};
pub use draft::{Draft, FirstRead, ReadRequest, read_draft, read_draft_first};
pub use error::BatchError;
pub use files::{
    CheckedFiles, ChosenFile, FileProblem, UnreadableFile, check_files, look_at_files,
};
pub use fix::{CheckRequest, CheckStep, Checked, FixOutcome, check_date, commit_fix};
pub use migrate::migrate_date;
pub use pairing::{PageNow, PageRead, Reads};
pub use range::{RangeRequest, RangeSummary, range_summary, save_range_summary};
pub use reprint::reprint;
pub use restore::{RestoreOutcome, RestoreRequest, restore};
pub use resume::{ResumeRequest, Resumed, discard, resume};
pub use reverted::RevertedPdfs;
pub use save::{SaveOutcome, SaveRequest, Saved, save};
pub use summaries::{SummaryOutcome, SummaryRequest, save_summary, summary_parts};
pub use values::{Problem, ProblemKind, value_problems};
