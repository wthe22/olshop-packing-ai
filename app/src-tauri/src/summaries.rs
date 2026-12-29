//! Each date's summary (accounts.md, *Listing and opening dates*): nothing is read when the data
//! folder opens; a date's `day.toml` is read the first time the panel asks for it, and kept, so it is
//! never read twice; each commit's date is taken in again. A kept date another copy of the app
//! committed to is found by the seal on the last line of its `day.toml` and read again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use jiff::civil::Date;
use packing_store::{DateRead, Day, StoreError, Summaries, date_seal};

/// How far a long run has come: `done` of `all` dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Progress {
    pub(crate) done: usize,
    pub(crate) all: usize,
}

#[derive(Default)]
struct Holder {
    /// The data folder they are read from.
    data_dir: Option<PathBuf>,
    summaries: Summaries,
    /// Each date's seal when its `day.toml` was read; a date a commit of this copy took in has none,
    /// so the next look reads it again.
    seals: BTreeMap<Date, Option<String>>,
}

#[derive(Default)]
pub(crate) struct DateSummaries(Mutex<Holder>);

impl DateSummaries {
    fn holder(&self) -> MutexGuard<'_, Holder> {
        self.0.lock().unwrap()
    }

    /// Use the dates of `data_dir`, none read yet; the summaries of the folder used before are dropped.
    pub(crate) fn reset(&self, data_dir: PathBuf) {
        *self.holder() = Holder {
            data_dir: Some(data_dir),
            ..Holder::default()
        };
    }

    /// Read the summaries of `dates` not read yet. Each file is read without holding the summaries,
    /// so a commit or another reader never waits on it; a date taken in meanwhile keeps what it was
    /// given.
    pub(crate) fn read(&self, dates: &[Date]) -> Result<(), StoreError> {
        let (data_dir, missing) = {
            let holder = self.holder();
            let Some(data_dir) = holder.data_dir.clone() else {
                return Ok(());
            };
            let missing: Vec<Date> = dates
                .iter()
                .copied()
                .filter(|date| !holder.summaries.has_read(*date))
                .collect();
            (data_dir, missing)
        };
        for date in missing {
            // The seal first: a commit between the two reads leaves a seal that differs, and the
            // next look reads the date again.
            let seal = date_seal(&data_dir, date)?;
            let read = DateRead::of(&data_dir, date)?;
            let mut holder = self.holder();
            if holder.data_dir.as_ref() == Some(&data_dir) && !holder.summaries.has_read(date) {
                holder.summaries.take(read);
                holder.seals.insert(date, seal);
            }
        }
        Ok(())
    }

    /// Take a committed date in again.
    pub(crate) fn refresh(&self, day: &Day) {
        let mut holder = self.holder();
        holder.summaries.refresh(day);
        holder.seals.remove(&day.date);
    }

    /// Read again each kept date whose `day.toml` changed since it was read, this copy's commits
    /// included; whether one came, went or changed. As [`Self::read`] it holds the summaries for no
    /// file.
    pub(crate) fn take_in_changes(&self, data_dir: &Path) -> Result<bool, StoreError> {
        let kept: Vec<_> = {
            let holder = self.holder();
            if holder.data_dir.as_deref() != Some(data_dir) {
                return Ok(false);
            }
            (holder.summaries.read_dates().into_iter())
                .map(|date| (date, holder.seals.get(&date).cloned()))
                .collect()
        };
        let mut changed = false;
        for (date, old) in kept {
            let seal = date_seal(data_dir, date)?;
            if old.as_ref() == Some(&seal) {
                continue;
            }
            let read = DateRead::of(data_dir, date)?;
            let mut holder = self.holder();
            // Taken in meanwhile by a commit of this copy: its summary is the newer.
            if holder.data_dir.as_deref() == Some(data_dir)
                && holder.seals.get(&date) == old.as_ref()
            {
                holder.summaries.take(read);
                holder.seals.insert(date, seal);
                changed = true;
            }
        }
        Ok(changed)
    }

    /// Run `f` on the summaries read so far.
    pub(crate) fn with<R>(&self, f: impl FnOnce(&Summaries) -> R) -> R {
        f(&self.holder().summaries)
    }
}
