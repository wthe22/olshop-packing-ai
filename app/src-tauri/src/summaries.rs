//! Each date's summary (accounts.md, *Listing and opening dates*): every date's `day.toml` read on a
//! thread of its own when the data folder opens, so the window never waits for it; each commit's
//! date is taken in again. A date committed while they are read is applied when they are done, so
//! no commit is lost. A date another copy of the app committed to is found by the seal on the last
//! line of its `day.toml` and read again. Once every `day.toml` is read, each date's orders are
//! counted by shop on the same thread, newest first, for the Accounts screen; a date read again is
//! counted again with it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use jiff::civil::Date;
use packing_store::{DateShops, Day, StoreError, Summaries, date_seals};

/// How far a long run has come: `done` of `all` dates.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Progress {
    pub(crate) done: usize,
    pub(crate) all: usize,
}

enum Built {
    /// The dates read so far.
    Loading(Progress),
    Ready(Summaries),
    Failed(String),
}

impl Default for Built {
    fn default() -> Self {
        Built::Loading(Progress::default())
    }
}

#[derive(Default)]
struct Holder {
    /// The data folder they are read from.
    data_dir: Option<PathBuf>,
    built: Built,
    /// The dates committed while the build ran.
    pending: Vec<Day>,
    /// Each date's seal when its `day.toml` was last read.
    seals: BTreeMap<Date, Option<String>>,
    /// The dates whose shops are counted so far, while they are.
    counting: Option<Progress>,
}

impl Holder {
    /// The summaries of `data_dir`, once read; `None` when another folder is used now.
    fn ready(&mut self, data_dir: &Path) -> Option<&mut Summaries> {
        match (self.data_dir.as_deref() == Some(data_dir), &mut self.built) {
            (true, Built::Ready(summaries)) => Some(summaries),
            _ => None,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct DateSummaries(Arc<Mutex<Holder>>);

impl DateSummaries {
    /// Read every date of `data_dir` on a thread of its own; the summaries of the folder used before
    /// are dropped at once.
    pub(crate) fn rebuild(&self, data_dir: PathBuf) {
        *self.0.lock().unwrap() = Holder {
            data_dir: Some(data_dir.clone()),
            ..Holder::default()
        };
        let shared = self.0.clone();
        std::thread::spawn(move || {
            let read = |done, all| {
                let mut holder = shared.lock().unwrap();
                if let (true, Built::Loading(progress)) = (
                    holder.data_dir.as_ref() == Some(&data_dir),
                    &mut holder.built,
                ) {
                    *progress = Progress { done, all };
                }
            };
            let built = date_seals(&data_dir).and_then(|seals| {
                Summaries::build(&data_dir, read).map(|summaries| (summaries, seals))
            });
            let mut holder = shared.lock().unwrap();
            if holder.data_dir.as_ref() != Some(&data_dir) {
                return;
            }
            holder.built = match built {
                Ok((mut summaries, seals)) => {
                    for day in holder.pending.drain(..) {
                        summaries.refresh(&day);
                    }
                    holder.seals = seals;
                    Built::Ready(summaries)
                }
                Err(error) => Built::Failed(error.to_string()),
            };
            drop(holder);
            count_shops(&shared, &data_dir);
        });
    }

    /// How far the reading or the counting of the shops has come, while either runs.
    pub(crate) fn counting(&self) -> Option<Progress> {
        let holder = self.0.lock().unwrap();
        match holder.built {
            Built::Loading(progress) => Some(progress),
            _ => holder.counting,
        }
    }

    /// Take a committed date in again.
    pub(crate) fn refresh(&self, day: &Day) {
        let mut holder = self.0.lock().unwrap();
        match &mut holder.built {
            Built::Ready(summaries) => summaries.refresh(day),
            Built::Loading(_) => holder.pending.push(day.clone()),
            Built::Failed(_) => {}
        }
    }

    /// Read again each date whose `day.toml` changed since it was last read, this copy's commits
    /// included; whether a date came, went or changed. Nothing while they are being read.
    pub(crate) fn take_in_changes(&self, data_dir: &Path) -> Result<bool, StoreError> {
        let mut holder = self.0.lock().unwrap();
        let Holder {
            built: Built::Ready(summaries),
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
        let changed: BTreeSet<Date> = now
            .iter()
            .filter(|(date, seal)| seals.get(*date) != Some(*seal))
            .map(|(date, _)| *date)
            .chain(
                seals
                    .keys()
                    .filter(|date| !now.contains_key(*date))
                    .copied(),
            )
            .collect();
        for date in changed {
            summaries.take_in(data_dir, date)?;
            summaries.count(date, DateShops::read(data_dir, date)?);
        }
        *seals = now;
        Ok(true)
    }

    /// Run `f` on the summaries; `None` while they are being read.
    pub(crate) fn with<R>(&self, f: impl FnOnce(&Summaries) -> R) -> Result<Option<R>, String> {
        match &self.0.lock().unwrap().built {
            Built::Loading(_) => Ok(None),
            Built::Ready(summaries) => Ok(Some(f(summaries))),
            Built::Failed(error) => Err(format!("The dates could not be read: {error}")),
        }
    }

    /// How many dates have been read, while they are.
    pub(crate) fn building(&self) -> Option<Progress> {
        match self.0.lock().unwrap().built {
            Built::Loading(progress) => Some(progress),
            _ => None,
        }
    }

    /// Wait until every date is read and counted; for the tests, which search right after a start.
    #[cfg(test)]
    pub(crate) fn wait(&self) {
        while self.counting().is_some() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

/// Count each date's orders by shop, newest first, a date's files read with no lock held; a date
/// that cannot be read has none. It ends when another data folder is used.
fn count_shops(holder: &Mutex<Holder>, data_dir: &Path) {
    let uncounted = {
        let mut holder = holder.lock().unwrap();
        let Some(summaries) = holder.ready(data_dir) else {
            return;
        };
        let uncounted = summaries.uncounted();
        holder.counting = Some(Progress {
            done: 0,
            all: uncounted.len(),
        });
        uncounted
    };
    for (done, date) in uncounted.iter().enumerate() {
        let shops = DateShops::read(data_dir, *date).unwrap_or_default();
        let mut holder = holder.lock().unwrap();
        let Some(summaries) = holder.ready(data_dir) else {
            return;
        };
        summaries.count(*date, shops);
        holder.counting = Some(Progress {
            done: done + 1,
            all: uncounted.len(),
        });
    }
    holder.lock().unwrap().counting = None;
}
