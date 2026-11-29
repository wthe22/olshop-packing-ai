//! A change of a date written whole (save.md, *A commit*): `.partial/day.toml` first, the outputs
//! and the three files into `.partial/`, the files replaced moved aside, then the rename of
//! `.partial/day.toml` over `day.toml` — the commit — and the moves of the rest.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::StoreError;
use crate::date::{DateFiles, named_hashes, read_text};
use crate::day::{DAY_TOML, Day, texts, unseal};
use crate::files::move_file;
use crate::partial::{move_aside, move_back, move_forward, partial_dir, settle_partial};

impl DateFiles {
    /// Start a change: `.partial/` made, with `day.toml` in it, so a stop before the commit
    /// settles back. A date that may not be written, or that another copy committed to since it
    /// was read, is refused.
    pub fn begin(&self) -> Result<PathBuf, StoreError> {
        self.check_writable()?;
        self.start()
    }

    /// Start a change that writes `orders.csv` and `order-contents.toml` again whatever they hold
    /// now (Read labels again): refused only on damage or another copy's commit.
    pub fn begin_rewrite(&self) -> Result<PathBuf, StoreError> {
        self.check_unchanged()?;
        self.start()
    }

    fn start(&self) -> Result<PathBuf, StoreError> {
        let dir = self.folder.dir();
        settle_partial(dir)?;
        let partial = partial_dir(dir);
        fs::create_dir_all(&partial).map_err(|e| StoreError::io(&partial, e))?;
        let now = read_text(&dir.join(DAY_TOML))?.unwrap_or_default();
        write_synced(&partial.join(DAY_TOML), now.as_bytes())?;
        Ok(partial)
    }

    /// The three files of `next` written into `.partial/`, `day.toml` last.
    pub fn stage(&self, next: &Day) -> Result<(), StoreError> {
        let partial = partial_dir(self.folder.dir());
        for (name, text) in texts(next) {
            write_synced(&partial.join(name), text.as_bytes())?;
        }
        Ok(())
    }

    /// Commit what [`DateFiles::stage`] wrote: `replaced` moved aside, the rename of
    /// `.partial/day.toml`, then the other files moved in. What fails after the rename is
    /// returned, not raised: the change is saved, and the next open settles it.
    pub fn commit(
        &mut self,
        next: Day,
        replaced: &[String],
    ) -> Result<Vec<StoreError>, StoreError> {
        let dir = self.folder.dir().to_path_buf();
        let undo = |error: StoreError| {
            let _ = move_back(&dir);
            error
        };
        self.check_unchanged().map_err(undo)?;
        move_aside(&dir, replaced).map_err(undo)?;
        let staged = partial_dir(&dir).join(DAY_TOML);
        let staged_text = read_text(&staged).map_err(undo)?.unwrap_or_default();
        let seal = unseal(&staged_text).map(|(_, hex)| hex.to_string());
        let seen = named_hashes(&staged_text).map_or([None, None], |hashes| hashes.map(Some));
        move_file(&staged, &dir.join(DAY_TOML)).map_err(undo)?;
        self.day = next;
        self.seal = seal;
        self.seen = seen;
        self.clear_changed();
        let mut after = Vec::new();
        if let Err(error) = move_forward(&dir) {
            after.push(error);
        }
        Ok(after)
    }

    /// A change that writes only the three files (a mark): begin, stage, commit.
    pub fn change(&mut self, next: Day) -> Result<(), StoreError> {
        self.begin()?;
        if let Err(error) = self.stage(&next) {
            let _ = self.discard();
            return Err(error);
        }
        self.commit(next, &[])?;
        Ok(())
    }

    /// Give up a change before its commit: `.partial/` settles back.
    pub fn discard(&self) -> Result<(), StoreError> {
        settle_partial(self.folder.dir()).map(|_| ())
    }

    /// No damage, no commit of another copy since the read, and no file changed outside the
    /// program unless accepted: a write of the date's outputs may go ahead.
    pub fn check_writable(&self) -> Result<(), StoreError> {
        self.check_unchanged()?;
        if !self.writable() {
            return Err(StoreError::FilesChanged);
        }
        Ok(())
    }

    /// No damage, and no commit of another copy since the date was read: what [`DateFiles::begin`]
    /// checked still holds at the commit.
    fn check_unchanged(&self) -> Result<(), StoreError> {
        if let Some(damage) = self.damage() {
            return Err(StoreError::Damaged(damage.clone()));
        }
        if self.changed_on_disk() {
            return Err(StoreError::DateChanged {
                path: self.folder.dir().join(DAY_TOML),
            });
        }
        Ok(())
    }
}

/// Write `bytes` to `path` and `sync_all`: `.partial/` is the scratch the rename commits from.
fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let mut file = fs::File::create(path).map_err(|e| StoreError::io(path, e))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| StoreError::io(path, e))
}
