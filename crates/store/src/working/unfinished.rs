//! A change left in `working/` when the program stopped: what it is, whether it passed the switch,
//! and whether it can be resumed or discarded, each decided from the files. Looked at, resumed and
//! discarded only while this copy holds the data folder's lock.
//!
//! The working `day.toml` leaves the working folder only by the switch, and `replaced/day.toml` is
//! written just before it: so the change has switched exactly when the first is gone and the second
//! is there. `operation.toml` is used only when it is whole and `progress.txt` names it.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::ids::BatchId;

use crate::StoreError;
use crate::dates::date_seal;
use crate::day::{
    CHECKED_FILES, CHECKSUM_TOML, DAY_TOML, Day, RECORD_FILES, checksum_named, read_day_head,
    unseal,
};
use crate::files::{files_in, folders_in, move_file, sha256_of, sha256_of_bytes, write_replacing};
use crate::inputs::{copy_in, live_inputs};
use crate::reminders::mark_found;

use super::operation::{self, Operation};
use super::progress::{self, Code, Step};
use super::switch::{put_back, remove_copies, return_set_aside};
use super::{REPLACED, Work, parse_name, remove_done, remove_folder, remove_work, working_dir};

/// Why a change cannot be resumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotResume {
    /// `operation.toml` is missing, damaged, or `progress.txt` does not name it.
    NoOperation,
    /// The date's `day.toml` or `checksum.toml` is no longer the one the change began from.
    DateChanged,
}

/// Why a change cannot be discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotDiscard {
    /// After the switch: the copy of this file of the date as it was is damaged or gone.
    KeptRecordsDamaged(&'static str),
}

/// A change of a date that did not finish.
#[derive(Clone, Debug)]
pub struct Unfinished {
    /// Its folder's name in `working/`.
    pub name: String,
    pub date: Date,
    pub batch: Option<BatchId>,
    /// `operation.toml`, when whole and named by `progress.txt`.
    pub operation: Option<Operation>,
    /// The date's `day.toml` is already the change's.
    pub switched: bool,
    pub steps: Vec<Step>,
    pub resume: Result<(), CannotResume>,
    pub discard: Result<(), CannotDiscard>,
}

/// Every change left in `data_dir`'s `working/`, oldest name first.
pub fn unfinished(data_dir: &Path) -> Result<Vec<Unfinished>, StoreError> {
    // One Windows does not let go of is no change, and goes at a later start.
    let _ = remove_done(data_dir);
    let mut found = Vec::new();
    for name in folders_in(&working_dir(data_dir))? {
        if let Some(left) = look(data_dir, &name)? {
            found.push(left);
        }
    }
    Ok(found)
}

fn look(data_dir: &Path, name: &str) -> Result<Option<Unfinished>, StoreError> {
    let Some((date, batch)) = parse_name(name) else {
        return Ok(None);
    };
    let dir = working_dir(data_dir).join(name);
    let date_dir = data_dir.join(date.to_string());
    let steps = progress::read(&dir);
    let operation = operation::read(&dir)
        .filter(|(_, seal)| progress::names_operation(&steps, seal))
        .map(|(operation, _)| operation);
    let switched = has_switched(&dir);
    let (resume, discard) = match switched {
        true => (
            operation
                .as_ref()
                .map(drop)
                .ok_or(CannotResume::NoOperation),
            kept_records_whole(&dir),
        ),
        false => (
            match &operation {
                None => Err(CannotResume::NoOperation),
                Some(op)
                    if date_seal(data_dir, date)? != op.began_from
                        || hash_of(&date_dir.join(CHECKSUM_TOML)) != op.began_from_checksum =>
                {
                    Err(CannotResume::DateChanged)
                }
                Some(_) => Ok(()),
            },
            Ok(()),
        ),
    };
    Ok(Some(Unfinished {
        name: name.to_string(),
        date,
        batch,
        operation,
        switched,
        steps,
        resume,
        discard,
    }))
}

/// Whether the change in `dir` is past its switch: its `day.toml` is the date's now.
pub(super) fn has_switched(dir: &Path) -> bool {
    !dir.join(DAY_TOML).exists() && dir.join(REPLACED).join(DAY_TOML).is_file()
}

/// The text of a whole `day.toml`: its last line the SHA-256 of the text before it.
fn whole_day_toml(path: &Path) -> Option<String> {
    let text = String::from_utf8(fs::read(path).ok()?).ok()?;
    let (body, seal) = unseal(&text)?;
    (sha256_of_bytes(body.as_bytes()).as_str() == seal).then_some(text)
}

fn hash_of(path: &Path) -> Option<String> {
    sha256_of(path).ok().map(|sha| sha.as_str().to_string())
}

/// After the switch: the kept `day.toml` is empty (the date had none) or whole.
fn kept_records_whole(dir: &Path) -> Result<(), CannotDiscard> {
    let path = dir.join(REPLACED).join(DAY_TOML);
    let empty = fs::metadata(&path).is_ok_and(|meta| meta.len() == 0);
    match empty || whole_day_toml(&path).is_some() {
        true => Ok(()),
        false => Err(CannotDiscard::KeptRecordsDamaged(DAY_TOML)),
    }
}

fn find(data_dir: &Path, name: &str) -> Result<Unfinished, StoreError> {
    look(data_dir, name)?
        .ok_or_else(|| StoreError::Rejected(format!("{name} is not an unfinished change")))
}

/// Resume a change that did not reach the switch: the files it set aside put back, its six files
/// written again from `operation.toml`; its copies, PDFs, check and commit are the caller's.
pub fn reopen_unfinished(data_dir: &Path, name: &str) -> Result<(Work, Operation), StoreError> {
    let left = find(data_dir, name)?;
    let refused = |why: &str| StoreError::Rejected(format!("{name} cannot be resumed: {why}"));
    if left.switched {
        return Err(refused("it already switched"));
    }
    left.resume.map_err(|why| refused(&format!("{why:?}")))?;
    let operation = left.operation.expect("resumable");
    let dir = working_dir(data_dir).join(name);
    let date_dir = data_dir.join(left.date.to_string());
    return_set_aside(&dir, &date_dir)?;
    remove_folder(&dir.join(REPLACED))?;
    super::write_records(&dir, operation.records.files())?;
    progress::append(&dir, Code::Resumed, &[])?;
    Ok((Work::of(dir, &date_dir, &operation), operation))
}

/// What finishing a switched change could not do.
#[derive(Debug, Default)]
pub struct Finished {
    /// PDFs it made that could not be proven whole, which the date then shows as not in the folder.
    pub left_out: Vec<String>,
    /// What failed beside the date, which is whole.
    pub after_commit: Vec<StoreError>,
}

/// Resume a change past its switch: its remaining files checked, the reminders whose order it prints
/// marked found, and the files moved in.
pub fn finish_unfinished(data_dir: &Path, name: &str) -> Result<Finished, StoreError> {
    let left = find(data_dir, name)?;
    if !left.switched {
        return Err(StoreError::Rejected(format!("{name} has not switched")));
    }
    left.resume
        .map_err(|why| StoreError::Rejected(format!("{name} cannot be finished: {why:?}")))?;
    let dir = working_dir(data_dir).join(name);
    let date_dir = data_dir.join(left.date.to_string());
    let day = switched_day(&date_dir, left.date)?;
    let operation = left.operation.as_ref().expect("resumable");
    complete_records(&dir, &date_dir, operation)?;
    let inputs: BTreeSet<String> = live_inputs(&day).into_iter().collect();
    let mut finished = Finished::default();
    for file in files_in(&dir)? {
        if RECORD_FILES.contains(&file.as_str())
            || [super::OPERATION_TOML, super::PROGRESS_TXT].contains(&file.as_str())
        {
            continue;
        }
        let path = dir.join(&file);
        if inputs.contains(&file) {
            check_input(&path, &file, &day, left.operation.as_ref())?;
        } else if progress::checked_hash(&left.steps, &file) != hash_of(&path).as_deref() {
            fs::remove_file(&path).map_err(|e| StoreError::io(&path, e))?;
            finished.left_out.push(file);
        }
    }
    if operation.operation.prints_orders() {
        let marked = operation
            .next_day()
            .and_then(|day| mark_found(data_dir, &day));
        finished.after_commit.extend(marked.err());
    }
    progress::append(&dir, Code::Finished, &[])?;
    super::switch::move_in(&dir, &date_dir)?;
    Ok(finished)
}

fn switched_day(date_dir: &Path, date: Date) -> Result<Day, StoreError> {
    let text = whole_day_toml(&date_dir.join(DAY_TOML))
        .ok_or_else(|| StoreError::Rejected("the date's day.toml is not whole".into()))?;
    read_day_head(date, &text).map_err(StoreError::Damaged)
}

/// Whether the files the change wrote last are all there, in the working folder or moved in: each is
/// as the change's own `checksum.toml` names it. They hold what the check found, which
/// `operation.toml`, written before it, does not.
fn written_whole(dir: &Path, date_dir: &Path) -> bool {
    let hash = |name: &str| hash_of(&dir.join(name)).or_else(|| hash_of(&date_dir.join(name)));
    let ours = dir.join(CHECKSUM_TOML).is_file()
        || hash(CHECKSUM_TOML) != hash_of(&dir.join(REPLACED).join(CHECKSUM_TOML));
    let checksum = fs::read_to_string(dir.join(CHECKSUM_TOML))
        .or_else(|_| fs::read_to_string(date_dir.join(CHECKSUM_TOML)));
    let named = checksum.ok().and_then(|text| checksum_named(&text));
    ours && named.is_some_and(|named| {
        (CHECKED_FILES.iter())
            .all(|name| hash(name).is_some() && hash(name) == named.get(*name).cloned())
    })
}

/// The files of the change but `day.toml`: as it wrote them last when they are all there, else each
/// as `operation.toml` holds it: left in the date folder when there, else taken from the working
/// folder or written from `operation.toml`.
fn complete_records(dir: &Path, date_dir: &Path, operation: &Operation) -> Result<(), StoreError> {
    if written_whole(dir, date_dir) {
        return Ok(());
    }
    for (name, text) in operation.records.files() {
        if name == DAY_TOML {
            continue;
        }
        let want = sha256_of_bytes(text.as_bytes()).as_str().to_string();
        let working = dir.join(name);
        if hash_of(&date_dir.join(name)).as_deref() == Some(want.as_str()) {
            if working.exists() {
                fs::remove_file(&working).map_err(|e| StoreError::io(&working, e))?;
            }
        } else if hash_of(&working).as_deref() != Some(want.as_str()) {
            write_replacing(&working, text.as_bytes())?;
        }
    }
    Ok(())
}

/// An input PDF the change copied in: its bytes as the date's records hash them, else copied again
/// from where `operation.toml` says it came from.
fn check_input(
    path: &Path,
    file: &str,
    day: &Day,
    operation: Option<&Operation>,
) -> Result<(), StoreError> {
    let want = day
        .inputs
        .values()
        .find(|input| file.ends_with(&format!(" {}.pdf", input.sha256.short())))
        .map(|input| input.sha256.clone());
    if want.is_some() && hash_of(path).as_deref() == want.as_ref().map(|sha| sha.as_str()) {
        return Ok(());
    }
    let copy = operation
        .and_then(|op| op.copy.iter().find(|copy| copy.file == file))
        .ok_or_else(|| StoreError::InputChanged {
            path: path.to_path_buf(),
        })?;
    fs::remove_file(path).map_err(|e| StoreError::io(path, e))?;
    copy_in(copy, path.parent().unwrap_or(path))
}

/// Discard a change: before the switch the date is as it was once the set-aside files are back;
/// after it the date is put back as it was. An undo's copies of its input PDFs are deleted.
pub fn discard_unfinished(data_dir: &Path, name: &str) -> Result<(), StoreError> {
    let left = find(data_dir, name)?;
    let dir = working_dir(data_dir).join(name);
    let date_dir = data_dir.join(left.date.to_string());
    if left.switched {
        left.discard
            .map_err(|why| StoreError::Rejected(format!("{name} cannot be discarded: {why:?}")))?;
        take_back(&dir, &date_dir, left.date, left.operation.as_ref())?;
    } else {
        put_back(&dir, &date_dir)?;
    }
    match left.operation {
        Some(Operation {
            copy_out_to: Some(folder),
            remove,
            ..
        }) => remove_copies(&folder, &remove),
        _ => Ok(()),
    }
}

/// After the switch: the files the change brought in that replaced none taken out, then the files
/// it took away and the date's files as they were put back over the change's, `day.toml` last.
/// Run again after a stop, the first part is not done twice once the second has begun.
fn take_back(
    dir: &Path,
    date_dir: &Path,
    date: Date,
    operation: Option<&Operation>,
) -> Result<(), StoreError> {
    let kept = dir.join(REPLACED);
    let before_text = fs::read_to_string(kept.join(DAY_TOML)).unwrap_or_default();
    let steps = progress::read(dir);
    if !steps.iter().any(|step| step.code == Code::TakenOut) {
        let records = (RECORD_FILES.iter())
            .filter(|name| **name != DAY_TOML)
            .map(|n| n.to_string());
        for file in brought_in(date_dir, date, &before_text, operation)?
            .into_iter()
            .chain(records)
        {
            let path = date_dir.join(&file);
            if !kept.join(&file).exists() && path.is_file() {
                move_file(&path, &dir.join(&file))?;
            }
        }
        progress::append(dir, Code::TakenOut, &[])?;
    }
    for file in files_in(&kept)? {
        if file != DAY_TOML {
            move_file(&kept.join(&file), &date_dir.join(&file))?;
        }
    }
    let had_none = before_text.is_empty();
    let (from, to) = (kept.join(DAY_TOML), date_dir.join(DAY_TOML));
    match had_none {
        true => {
            remove_if_there(&to)?;
            remove_if_there(&from)?;
        }
        false => move_file(&from, &to)?,
    }
    remove_work(dir)
}

fn remove_if_there(path: &Path) -> Result<(), StoreError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StoreError::io(path, error)),
    }
}

/// The files the change brought into the date folder: the ones `operation.toml` copies and makes;
/// without it, the files the date's records name now and did not before.
fn brought_in(
    date_dir: &Path,
    date: Date,
    before_text: &str,
    operation: Option<&Operation>,
) -> Result<BTreeSet<String>, StoreError> {
    if let Some(operation) = operation {
        let copied = operation.copy.iter().map(|copy| copy.file.clone());
        let made = operation.make.iter().map(|make| make.file.clone());
        return Ok(copied.chain(made).collect());
    }
    let before = match before_text.is_empty() {
        true => BTreeSet::new(),
        false => named_files(&read_day_head(date, before_text).map_err(StoreError::Damaged)?),
    };
    let after = match whole_day_toml(&date_dir.join(DAY_TOML)) {
        Some(text) => named_files(&read_day_head(date, &text).map_err(StoreError::Damaged)?),
        None => BTreeSet::new(),
    };
    Ok(after.difference(&before).cloned().collect())
}

/// The files a date's records name: each live batch's input PDFs and group PDFs.
fn named_files(day: &Day) -> BTreeSet<String> {
    live_inputs(day)
        .into_iter()
        .chain(day.live.values().flat_map(|live| live.output_files()))
        .collect()
}
