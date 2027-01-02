//! Whether the orders the reminders wait for are printed (ui/reminders.md): marked by the change that
//! prints them, looked for on the dates each is for, newest first, when one is added, and where each
//! one is.
//! Printed means in a live batch of a date: a copy left out does not count. A date whose files cannot
//! be read as they are is passed over.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::ids::OrderId;
use packing_engine::reminders::Reminder;
use packing_engine::workflows::AppToml;

use crate::StoreError;
use crate::app_toml::change_app_toml;
use crate::archive::is_archived;
use crate::date::{DateFiles, DateFolder};
use crate::dates::dates;
use crate::day::{Day, LABEL_PAGES_CSV, PAGES_CSV};
use crate::found::{FoundOrder, find, printed};
use crate::inputs::live_inputs;

/// Mark the reminders whose order `day` prints now with its date, unless a newer date has it. The
/// caller holds the data folder's lock.
pub(crate) fn mark_found(data_dir: &Path, day: &Day) -> Result<(), StoreError> {
    change_app_toml(data_dir, |app| {
        for one in &mut app.reminders {
            if one.is_for(day.date)
                && one.found_date.is_none_or(|on| on < day.date)
                && find(day, &one.order_id).is_some()
            {
                one.found_date = Some(day.date);
            }
        }
    })
    .map_err(|error| StoreError::Reminders(Box::new(error)))
}

/// What looking for a reminder's order through the dates gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Looked {
    order_id: OrderId,
    /// Its `found_date` when the look began.
    was: Option<Date>,
    /// The newest date that prints it.
    found: Option<Date>,
}

/// Look for the orders of `reminders`, each on the dates it is for, newest first, one date read at a
/// time. Reads only: no lock is needed.
pub fn look_for(data_dir: &Path, reminders: &[Reminder]) -> Result<Vec<Looked>, StoreError> {
    let mut looked: Vec<Looked> = (reminders.iter())
        .map(|one| Looked {
            order_id: one.order_id.clone(),
            was: one.found_date,
            found: None,
        })
        .collect();
    for date in dates(data_dir)?.into_iter().rev() {
        let mut left: Vec<&mut Looked> = (looked.iter_mut().zip(reminders))
            .filter(|(looked, one)| looked.found.is_none() && one.is_for(date))
            .map(|(looked, _)| looked)
            .collect();
        if left.is_empty() {
            continue;
        }
        let folder = DateFolder::new(data_dir, date);
        let ids: Vec<&OrderId> = left.iter().map(|one| &one.order_id).collect();
        if !names_any(&folder, &ids)? {
            continue;
        }
        let files = DateFiles::read(&folder)?;
        if !files.writable() {
            continue;
        }
        for one in &mut left {
            one.found = find(files.day(), &one.order_id).map(|order| order.date);
        }
    }
    Ok(looked)
}

/// Whether the pages of the date, in `label-pages.csv` or an older `pages.csv`, have any of `ids` in their
/// text: most dates have none, and are not read further.
fn names_any(folder: &DateFolder, ids: &[&OrderId]) -> Result<bool, StoreError> {
    for name in [LABEL_PAGES_CSV, PAGES_CSV] {
        let path = folder.dir().join(name);
        let mut bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(StoreError::io(&path, error)),
        };
        bytes.make_ascii_lowercase();
        let text = String::from_utf8_lossy(&bytes);
        if (ids.iter()).any(|id| text.contains(&id.as_str().trim().to_ascii_lowercase())) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Write what a look gave into the reminders as they are now: one a change marked meanwhile, or
/// gone, is left as it is.
pub fn settle(app: &mut AppToml, looked: &[Looked]) {
    for look in looked {
        let same = |one: &&mut Reminder| one.order_id.same_as(&look.order_id);
        if let Some(one) =
            (app.reminders.iter_mut().find(same)).filter(|o| o.found_date == look.was)
        {
            one.found_date = look.found;
        }
    }
}

/// Where a reminder's order is.
#[derive(Clone, Debug, PartialEq)]
pub enum ReminderPlace {
    /// No date it is for printed it when it was last looked for.
    NotFound,
    /// Its `found_date` does not print it any more: it is to be looked for.
    NotThere,
    Found {
        date: Date,
        /// None: the date's files cannot be read as they are now.
        order: Option<Box<FoundOrder>>,
        /// The date's PDFs were all deleted.
        archived: bool,
    },
}

/// Where each reminder's order is, each `found_date` read once.
pub fn places(data_dir: &Path, reminders: &[Reminder]) -> Result<Vec<ReminderPlace>, StoreError> {
    let mut read: BTreeMap<Date, FoundDate> = BTreeMap::new();
    for one in reminders {
        if let Some(date) = one.found_date
            && !read.contains_key(&date)
        {
            read.insert(date, FoundDate::of(data_dir, date, reminders)?);
        }
    }
    Ok((reminders.iter())
        .map(
            |one| match one.found_date.map(|date| (date, &read[&date])) {
                None => ReminderPlace::NotFound,
                Some((date, on)) => on.place(date, &one.order_id),
            },
        )
        .collect())
}

/// What one date tells of the reminders found on it.
struct FoundDate {
    readable: bool,
    archived: bool,
    orders: Vec<FoundOrder>,
}

impl FoundDate {
    fn of(data_dir: &Path, date: Date, reminders: &[Reminder]) -> Result<Self, StoreError> {
        let folder = DateFolder::new(data_dir, date);
        let files = DateFiles::read(&folder)?;
        Ok(FoundDate {
            readable: files.writable(),
            archived: is_archived(folder.dir(), &live_inputs(files.day())),
            orders: printed(files.day(), |order| {
                reminders.iter().any(|one| order.is_of(&one.order_id))
            }),
        })
    }

    fn place(&self, date: Date, id: &OrderId) -> ReminderPlace {
        let order = self.orders.iter().find(|one| one.order.is_of(id));
        match (order, self.readable) {
            (None, true) => ReminderPlace::NotThere,
            (order, _) => ReminderPlace::Found {
                date,
                order: order.map(|order| Box::new(order.clone())),
                archived: self.archived,
            },
        }
    }
}
