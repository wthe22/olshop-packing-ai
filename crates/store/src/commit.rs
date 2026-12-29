//! A change of a date (save.md, *A change*): begun by writing its `operation.toml` and its six files
//! into a working folder, then committed: the date's files kept, the files it takes away set aside,
//! the rename of the working `day.toml` over the date's — the switch — the reminders whose order it
//! prints marked found, and the rest moved in, each only when it differs from the date's.

use crate::StoreError;
use crate::date::DateFiles;
use crate::day::{DAY_TOML, Day, texts};
use crate::reminders::mark_found;
use crate::working::{
    Code, Operation, OperationKind, Work, check_free, keep_records, move_in, set_aside, start,
    switch_in,
};

impl DateFiles {
    /// Start `operation` on the date as read: refused on a date that may not be written or that
    /// has a change left unfinished. A migration reads the date's older files itself.
    pub fn begin(&self, mut operation: Operation) -> Result<Work, StoreError> {
        if operation.operation != OperationKind::Migrate {
            self.check_writable()?;
        }
        operation.began_from = self.seal.clone();
        operation.began_from_checksum = self.checksum_seen();
        start(self.folder.dir(), &operation)
    }

    /// Commit what `work` holds, `next` being its files. An error before the switch leaves
    /// the date as it was and the change in its working folder, to be discarded or tried again;
    /// what fails after it is returned, not raised, as the change is saved.
    pub fn commit(&mut self, work: &Work, next: Day) -> Result<Vec<StoreError>, StoreError> {
        let dir = self.folder.dir().to_path_buf();
        self.check_unchanged_but(work)?;
        check_free(work.dir(), &dir)?;
        keep_records(work.dir(), &dir)?;
        work.progress(Code::RecordsKept, &[])?;
        set_aside(work.dir(), &dir, work.remove())?;
        work.progress(Code::SetAside, &[])?;
        let written = texts(&next);
        switch_in(work.dir(), &dir)?;
        self.wrote(&written, next);
        let after = [
            work.progress(Code::Switched, &[]),
            match work.prints_orders() {
                true => mark_found(work.data_dir(), &self.day),
                false => Ok(()),
            },
            move_in(work.dir(), &dir).map(drop),
        ];
        Ok(after.into_iter().filter_map(Result::err).collect())
    }

    /// Give up a change before its switch: the date stays as it was.
    pub fn discard(&self, work: Work) -> Result<(), StoreError> {
        work.give_up()
    }

    /// A change that writes only the date's files (a mark): begun and committed, or given up. What
    /// failed after the switch is returned, as [`DateFiles::commit`] does.
    pub fn change(
        &mut self,
        kind: OperationKind,
        next: Day,
    ) -> Result<Vec<StoreError>, StoreError> {
        let work = self.begin(Operation::new(kind, &next))?;
        self.commit(&work, next).inspect_err(|_| {
            let _ = work.give_up();
        })
    }

    /// No damage, no commit of another copy since the read, and none of `pages.csv`,
    /// `order-contents.csv` and `problems.toml` missing: a write of the date may go ahead.
    pub fn check_writable(&self) -> Result<(), StoreError> {
        self.check_unchanged()?;
        if !self.writable() {
            return Err(StoreError::FilesChanged);
        }
        Ok(())
    }

    /// What [`DateFiles::check_unchanged`] checks, but for a migration's damage: its date is of an
    /// older format, which this copy does not read.
    fn check_unchanged_but(&self, work: &Work) -> Result<(), StoreError> {
        match work.migrates() {
            true if self.changed_on_disk() => Err(StoreError::DateChanged {
                path: self.folder.dir().join(DAY_TOML),
            }),
            true => Ok(()),
            false => self.check_unchanged(),
        }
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
