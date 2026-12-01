//! The search index of the data folder (reprint.md): built on its own thread when the data folder
//! opens, so the window never waits for it; each commit's date is taken in again. A date committed
//! while the build runs is applied when the build ends, so no commit is lost. A date another copy of
//! the app committed to is found by the seal on the last line of its `day.toml` and taken in again.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use jiff::civil::Date;
use packing_store::{DateFiles, DateFolder, Day, SearchIndex, StoreError, date_seals};

/// How far a long run has come: `done` of `all` dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub(crate) struct Progress {
    pub(crate) done: usize,
    pub(crate) all: usize,
}

enum Built {
    /// The dates read so far.
    Loading(Progress),
    Ready(SearchIndex),
    Failed(String),
}

impl Default for Built {
    fn default() -> Self {
        Built::Loading(Progress::default())
    }
}

#[derive(Default)]
struct Holder {
    /// The data folder it is built from.
    data_dir: Option<PathBuf>,
    built: Built,
    /// The dates committed while the build ran.
    pending: Vec<Day>,
    /// Each date's seal when the index last read it.
    seals: BTreeMap<Date, Option<String>>,
}

#[derive(Clone, Default)]
pub(crate) struct Index(Arc<Mutex<Holder>>);

impl Index {
    /// Read every date of `data_dir` on a thread of its own; the index of the folder used before
    /// is dropped at once.
    pub(crate) fn rebuild(&self, data_dir: PathBuf) {
        *self.0.lock().unwrap() = Holder {
            data_dir: Some(data_dir.clone()),
            ..Holder::default()
        };
        let holder = self.0.clone();
        std::thread::spawn(move || {
            let read = |done, all| {
                let mut holder = holder.lock().unwrap();
                if let (true, Built::Loading(progress)) = (
                    holder.data_dir.as_ref() == Some(&data_dir),
                    &mut holder.built,
                ) {
                    *progress = Progress { done, all };
                }
            };
            let built = date_seals(&data_dir)
                .and_then(|seals| SearchIndex::build(&data_dir, read).map(|index| (index, seals)));
            let mut holder = holder.lock().unwrap();
            if holder.data_dir.as_ref() != Some(&data_dir) {
                return;
            }
            holder.built = match built {
                Ok((mut index, seals)) => {
                    for day in holder.pending.drain(..) {
                        index.refresh(&day);
                    }
                    holder.seals = seals;
                    Built::Ready(index)
                }
                Err(error) => Built::Failed(error.to_string()),
            };
        });
    }

    /// Take a committed date in again.
    pub(crate) fn refresh(&self, day: &Day) {
        let mut holder = self.0.lock().unwrap();
        match &mut holder.built {
            Built::Ready(index) => index.refresh(day),
            Built::Loading(_) => holder.pending.push(day.clone()),
            Built::Failed(_) => {}
        }
    }

    /// Take in again each date whose `day.toml` changed since the index last read it, this copy's
    /// commits included; whether a date came, went or changed. Nothing while the index is built.
    pub(crate) fn take_in_changes(&self, data_dir: &Path) -> Result<bool, StoreError> {
        let mut holder = self.0.lock().unwrap();
        let Holder {
            built: Built::Ready(index),
            seals,
            ..
        } = &mut *holder
        else {
            return Ok(false);
        };
        let now = date_seals(data_dir)?;
        if now == *seals {
            return Ok(false);
        }
        for (date, seal) in &now {
            if seals.get(date) != Some(seal) {
                index.take_in(&DateFiles::read(&DateFolder::new(data_dir, *date), false)?);
            }
        }
        *seals = now;
        Ok(true)
    }

    /// Run `f` on the index; `None` while it is being built.
    pub(crate) fn with<R>(&self, f: impl FnOnce(&SearchIndex) -> R) -> Result<Option<R>, String> {
        match &self.0.lock().unwrap().built {
            Built::Loading(_) => Ok(None),
            Built::Ready(index) => Ok(Some(f(index))),
            Built::Failed(error) => Err(format!("The search index could not be built: {error}")),
        }
    }

    /// How many dates the build has read, while it runs.
    pub(crate) fn building(&self) -> Option<Progress> {
        match self.0.lock().unwrap().built {
            Built::Loading(progress) => Some(progress),
            _ => None,
        }
    }

    /// Wait until the build has ended; for the tests, which search right after a start.
    #[cfg(test)]
    pub(crate) fn wait(&self) {
        while matches!(self.0.lock().unwrap().built, Built::Loading(_)) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}
