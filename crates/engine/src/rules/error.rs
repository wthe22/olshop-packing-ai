//! Why a filter's text or its boxes are no filter.

use std::fmt;

/// What is wrong with a filter, and where in its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterError {
    /// The line and the column, from 1; none for boxes, which have no text yet.
    pub at: Option<(usize, usize)>,
    pub message: String,
}

impl FilterError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        Self {
            at: None,
            message: message.into(),
        }
    }

    pub(super) fn at(line: usize, col: usize, message: impl Into<String>) -> Self {
        Self {
            at: Some((line, col)),
            message: message.into(),
        }
    }
}

impl fmt::Display for FilterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((line, col)) = self.at {
            write!(f, "line {line}, column {col}: ")?;
        }
        f.write_str(&self.message)
    }
}

impl std::error::Error for FilterError {}
