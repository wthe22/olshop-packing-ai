//! A read that stopped, as New batch shows it. A page never stops a read: what stops it is a chosen
//! file it cannot read (the list greys *Read labels* for one first), a rules file that does not
//! load, a cancel, or a disk error.

use packing_batch::{BatchError, ChosenFile, FileProblem, UnreadableFile};
use packing_engine::ids::BatchId;
use serde::Serialize;

use crate::settings::RulesFault;

/// A read that stopped, with every problem it found; the file list shows each under its file.
#[derive(Debug, Serialize)]
pub struct ReadStop {
    pub(super) problems: Vec<ReadProblem>,
    /// A rules file that does not load, with its line.
    pub(super) rules: Option<Box<RulesFault>>,
    /// The whole stop in the back end's words, for a caller that shows one line.
    #[serde(skip)]
    pub(super) message: String,
}

/// One problem of a stopped read: the chosen file it is about, by the path it was chosen from as
/// the file list holds it (none when it is about no one file), and what is wrong.
#[derive(Debug, Serialize)]
pub struct ReadProblem {
    pub(super) path: Option<String>,
    #[serde(flatten)]
    pub(super) kind: ProblemKind,
}

/// What is wrong, tagged by `kind`; the screen words each kind.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProblemKind {
    NotPdf,
    Locked,
    Damaged,
    /// The same bytes as the file listed at `other`.
    SameFile {
        other: String,
    },
    /// The same bytes as an input of a saved batch of the date.
    UsedIn {
        batch: BatchId,
    },
    /// Any other stop, in the back end's words.
    Other {
        message: String,
    },
}

impl From<String> for ReadStop {
    fn from(message: String) -> Self {
        Self {
            problems: vec![ReadProblem {
                path: None,
                kind: ProblemKind::Other {
                    message: message.clone(),
                },
            }],
            rules: None,
            message,
        }
    }
}

impl From<BatchError> for ReadStop {
    fn from(error: BatchError) -> Self {
        Self::from(error.to_string())
    }
}

impl From<RulesFault> for ReadStop {
    fn from(fault: RulesFault) -> Self {
        Self {
            message: match fault.line {
                0 => fault.reason.clone(),
                line => format!("{}, line {line}: {}", fault.file, fault.reason),
            },
            problems: Vec::new(),
            rules: Some(Box::new(fault)),
        }
    }
}

impl ReadStop {
    /// The chosen files that cannot be read: those that do not open, the second of the same bytes,
    /// and those a saved batch of the date read; none when every file can be.
    pub(super) fn files(readable: &[ChosenFile], unreadable: &[UnreadableFile]) -> Option<Self> {
        let path = |file: &ChosenFile| Some(file.path.display().to_string());
        let mut problems: Vec<ReadProblem> = unreadable
            .iter()
            .map(|unreadable| ReadProblem {
                path: path(&unreadable.file),
                kind: match unreadable.problem {
                    FileProblem::NotPdf => ProblemKind::NotPdf,
                    FileProblem::Locked => ProblemKind::Locked,
                    FileProblem::Damaged => ProblemKind::Damaged,
                },
            })
            .collect();
        for (at, file) in readable.iter().enumerate() {
            let first = readable[..at]
                .iter()
                .find(|other| other.sha256 == file.sha256);
            if let Some(first) = first {
                problems.push(ReadProblem {
                    path: path(file),
                    kind: ProblemKind::SameFile {
                        other: first.path.display().to_string(),
                    },
                });
            } else if let Some(batch) = file.used_in {
                problems.push(ReadProblem {
                    path: path(file),
                    kind: ProblemKind::UsedIn { batch },
                });
            }
        }
        (!problems.is_empty()).then(|| Self {
            message: format!(
                "{} chosen files cannot be read. Remove them.",
                problems.len()
            ),
            problems,
            rules: None,
        })
    }
}
