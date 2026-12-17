//! A change of a date written whole (save.md, *A change*): begun by writing its `operation.toml` and
//! its three files into a working folder, then committed: the date's three files kept, the files it
//! takes away set aside, the rename of the working `day.toml` over the date's — the switch — and
//! the rest moved in.

use crate::StoreError;
use crate::date::{DateFiles, named_hashes, read_text};
use crate::day::{DAY_TOML, Day, unseal};
use crate::working::{
    Code, Operation, OperationKind, Work, keep_records, move_in, set_aside, start, switch_in,
};

impl DateFiles {
    /// Start `operation` on the date as read: refused on a date that may not be written (reading
    /// labels again: only on damage or another copy's commit) or that has a change left unfinished.
    pub fn begin(&self, mut operation: Operation) -> Result<Work, StoreError> {
        match operation.operation {
            OperationKind::ReadAgain => self.check_unchanged()?,
            _ => self.check_writable()?,
        }
        operation.began_from = self.seal.clone();
        start(self.folder.dir(), &operation)
    }

    /// Commit what `work` holds, `next` being its three files. An error before the switch leaves
    /// the date as it was and the change in its working folder, to be discarded or tried again;
    /// what fails after it is returned, not raised, as the change is saved.
    pub fn commit(&mut self, work: &Work, next: Day) -> Result<Vec<StoreError>, StoreError> {
        let dir = self.folder.dir().to_path_buf();
        self.check_unchanged()?;
        keep_records(work.dir(), &dir)?;
        work.progress(Code::RecordsKept, &[])?;
        set_aside(work.dir(), &dir, work.remove())?;
        work.progress(Code::SetAside, &[])?;
        let staged_text = read_text(&work.dir().join(DAY_TOML))?.unwrap_or_default();
        switch_in(work.dir(), &dir)?;
        self.seal = unseal(&staged_text).map(|(_, hex)| hex.to_string());
        self.seen = named_hashes(&staged_text).map_or([None, None], |hashes| hashes.map(Some));
        self.day = next;
        self.clear_changed();
        let after = [
            work.progress(Code::Switched, &[]),
            move_in(work.dir(), &dir).map(drop),
        ];
        Ok(after.into_iter().filter_map(Result::err).collect())
    }

    /// Give up a change before its switch: the date stays as it was.
    pub fn discard(&self, work: Work) -> Result<(), StoreError> {
        work.give_up()
    }

    /// A change that writes only the three files (a mark): begun and committed, or given up.
    pub fn change(&mut self, kind: OperationKind, next: Day) -> Result<(), StoreError> {
        let work = self.begin(Operation::new(kind, &next))?;
        match self.commit(&work, next) {
            Ok(_) => Ok(()),
            Err(error) => {
                let _ = work.give_up();
                Err(error)
            }
        }
    }

    /// No damage, no commit of another copy since the read, and neither `orders.csv` nor
    /// `order-contents.toml` missing: a write of the date's outputs may go ahead.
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
