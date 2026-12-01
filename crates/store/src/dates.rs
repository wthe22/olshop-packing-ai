//! The dates of the data folder (accounts.md, *Listing and opening dates*): one folder per date for
//! every account, and what the panel and New batch read from their files.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use jiff::civil::Date;
use packing_engine::sorting::is_custom_rule_name;

use crate::StoreError;
use crate::date::{DateFiles, DateFolder};
use crate::day::{DAY_TOML, unseal};

/// The dates that have a folder, oldest first.
pub fn dates(data_dir: &Path) -> Result<Vec<Date>, StoreError> {
    let mut dates: Vec<Date> = subfolders(data_dir)?
        .iter()
        .filter_map(|name| date_named(name))
        .collect();
    dates.sort();
    Ok(dates)
}

/// The date a folder's name is, written as the app writes it (`2026-10-07`).
pub(crate) fn date_named(name: &str) -> Option<Date> {
    name.parse::<Date>()
        .ok()
        .filter(|date| date.to_string() == name)
}

/// Each date with the seal of its `day.toml` (none before its first commit): a date another copy
/// of the app committed to has a new one. Only each file's end is read, so a year of dates is looked
/// at in moments.
pub fn date_seals(data_dir: &Path) -> Result<BTreeMap<Date, Option<String>>, StoreError> {
    let mut seals = BTreeMap::new();
    for date in dates(data_dir)? {
        let path = DateFolder::new(data_dir, date).dir().join(DAY_TOML);
        seals.insert(date, seal_of(&path)?);
    }
    Ok(seals)
}

/// The seal on the last line of `day.toml`; none when it is missing or its last line is no seal.
fn seal_of(path: &Path) -> Result<Option<String>, StoreError> {
    const TAIL: u64 = 256;
    let io = |error| StoreError::io(path, error);
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io(error)),
    };
    let size = file.metadata().map_err(io)?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(TAIL)))
        .map_err(io)?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).map_err(io)?;
    let tail = String::from_utf8_lossy(&tail);
    // The tail may start inside a line: only its last full line counts.
    let text = match (size > TAIL, tail.find('\n')) {
        (true, Some(at)) => &tail[at + 1..],
        _ => &tail[..],
    };
    Ok(unseal(text).map(|(_, hex)| hex.to_string()))
}

/// The sort rule of the newest batch saved under a rule's name (a plan changed for one batch is
/// not a rule used). A damaged date is passed over, as Search passes it over.
pub fn newest_batch_rule(data_dir: &Path) -> Result<Option<String>, StoreError> {
    for date in dates(data_dir)?.into_iter().rev() {
        let files = DateFiles::read(&DateFolder::new(data_dir, date), false)?;
        if files.damage().is_some() {
            continue;
        }
        let named = files
            .day()
            .live
            .values()
            .rev()
            .map(|live| &live.saved.sort_rule.name)
            .find(|name| !is_custom_rule_name(name));
        if let Some(name) = named {
            return Ok(Some(name.clone()));
        }
    }
    Ok(None)
}

/// The names of the folders in `dir`; none when it is not there.
pub(crate) fn subfolders(dir: &Path) -> Result<Vec<String>, StoreError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(StoreError::io(dir, error)),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| StoreError::io(dir, e))?;
        if entry
            .file_type()
            .map_err(|e| StoreError::io(dir, e))?
            .is_dir()
        {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort_by_key(|name| name.to_lowercase());
    Ok(names)
}
