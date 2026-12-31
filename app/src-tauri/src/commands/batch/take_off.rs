//! × on a file of the read (new-batch.md, *After the read*): the file taken out of the open
//! draft, its pages, the values given on them and the copies picked in it with it, and the batch
//! worked out again from the pages already read. No file is read again.

use std::path::Path;

use crate::settings;
use crate::{AppState, OpenDraft};

use super::questions::changed;
use super::views::ReadResult;

/// The file at `path` taken out of the batch; the read as it now is.
pub(super) fn take_off(state: &AppState, path: &Path) -> Result<ReadResult, String> {
    let (_, workflows) = settings::workflows(state.program())?;
    state.with_draft(|open: &mut OpenDraft| {
        let file = (open.draft.files.iter())
            .position(|file| file.path == path)
            .ok_or_else(|| {
                "The file was removed from the list only. It was not in the batch.".to_string()
            })?;
        open.draft
            .take_off(file, &workflows)
            .map_err(|error| error.to_string())?;
        changed(state, open, &workflows)
    })
}
