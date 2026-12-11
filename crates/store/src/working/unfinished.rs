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
use crate::date::named_hashes;
use crate::dates::date_seal;
use crate::day::{DAY_TOML, Day, ORDER_CONTENTS_TOML, ORDERS_CSV, read_day_head, unseal};
use crate::files::{files_in, move_file, sha256_of, sha256_of_bytes, write_replacing};
use crate::inputs::{copy_in, live_inputs};

use super::operation::{self, Operation};
use super::progress::{self, Code, Step};
use super::switch::{put_back, remove_copies};
use super::{REPLACED, Work, folders_in, parse_name, remove_work, working_dir};

/// Why a change cannot be resumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CannotResume {
    /// `operation.toml` is missing, damaged, or `progress.txt` does not name it.
    NoOperation,
    /// The date's `day.toml` is no longer the one the change began from.
    DateChanged,
    /// After the switch: this file, as the date's `day.toml` names it, is nowhere to be had.
    RecordsGone(&'static str),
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
            records_to_be_had(&dir, &date_dir, operation.as_ref()),
            kept_records_whole(&dir, &date_dir),
        ),
        false => (
            match &operation {
                None => Err(CannotResume::NoOperation),
                Some(op) if date_seal(data_dir, date)? != op.began_from => {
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

fn has_switched(dir: &Path) -> bool {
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

/// After the switch: each of `orders.csv` and `order-contents.toml` the date's `day.toml` names is in
/// the date folder, in the working folder, or in `operation.toml`.
fn records_to_be_had(
    dir: &Path,
    date_dir: &Path,
    operation: Option<&Operation>,
) -> Result<(), CannotResume> {
    let named = whole_day_toml(&date_dir.join(DAY_TOML))
        .and_then(|text| named_hashes(&text))
        .ok_or(CannotResume::RecordsGone(DAY_TOML))?;
    for ((name, want), from_operation) in [ORDERS_CSV, ORDER_CONTENTS_TOML]
        .into_iter()
        .zip(named)
        .zip(operation_texts(operation))
    {
        let there = [date_dir.join(name), dir.join(name)]
            .iter()
            .any(|path| hash_of(path).as_deref() == Some(want.as_str()));
        let written =
            from_operation.is_some_and(|text| sha256_of_bytes(text.as_bytes()).as_str() == want);
        if !there && !written {
            return Err(CannotResume::RecordsGone(name));
        }
    }
    Ok(())
}

fn operation_texts(operation: Option<&Operation>) -> [Option<&String>; 2] {
    operation.map_or([None, None], |op| {
        [
            Some(&op.records.orders_csv),
            Some(&op.records.order_contents_toml),
        ]
    })
}

/// After the switch: the kept `day.toml` is empty (the date had none) or whole, and the
/// `orders.csv` and `order-contents.toml` it names are kept, or already back in the date folder
/// (a discard stopped halfway).
fn kept_records_whole(dir: &Path, date_dir: &Path) -> Result<(), CannotDiscard> {
    let kept = dir.join(REPLACED);
    let damaged = CannotDiscard::KeptRecordsDamaged;
    let path = kept.join(DAY_TOML);
    if fs::metadata(&path).is_ok_and(|meta| meta.len() == 0) {
        return Ok(());
    }
    let named = whole_day_toml(&path)
        .and_then(|text| named_hashes(&text))
        .ok_or(damaged(DAY_TOML))?;
    for (name, want) in [ORDERS_CSV, ORDER_CONTENTS_TOML].into_iter().zip(named) {
        let kept_file = kept.join(name);
        let whole = match kept_file.exists() {
            true => hash_of(&kept_file),
            false => hash_of(&date_dir.join(name)),
        };
        if whole.as_deref() != Some(want.as_str()) {
            return Err(damaged(name));
        }
    }
    Ok(())
}

fn find(data_dir: &Path, name: &str) -> Result<Unfinished, StoreError> {
    look(data_dir, name)?
        .ok_or_else(|| StoreError::Rejected(format!("{name} is not an unfinished change")))
}

/// Resume a change that did not reach the switch: the files it set aside put back, its three files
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
    let kept = dir.join(REPLACED);
    for file in files_in(&kept)? {
        if ![ORDERS_CSV, ORDER_CONTENTS_TOML, DAY_TOML].contains(&file.as_str()) {
            move_file(&kept.join(&file), &date_dir.join(&file))?;
        }
    }
    remove_work(&kept)?;
    let records = &operation.records;
    for (file, text) in [
        (ORDERS_CSV, &records.orders_csv),
        (ORDER_CONTENTS_TOML, &records.order_contents_toml),
        (DAY_TOML, &records.day_toml),
    ] {
        write_replacing(&dir.join(file), text.as_bytes())?;
    }
    progress::append(&dir, Code::Resumed, &[])?;
    Ok((Work::of(dir, &date_dir, &operation), operation))
}

/// What finishing a switched change left out: PDFs it made that could not be proven whole, which
/// the date then shows as not in the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finished {
    pub left_out: Vec<String>,
}

/// Resume a change past its switch: its remaining files checked and moved in.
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
    complete_records(&dir, &date_dir, left.operation.as_ref())?;
    let inputs: BTreeSet<String> = live_inputs(&day).into_iter().collect();
    let mut finished = Finished::default();
    for file in files_in(&dir)? {
        if [ORDERS_CSV, ORDER_CONTENTS_TOML].contains(&file.as_str())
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
    progress::append(&dir, Code::Finished, &[])?;
    super::switch::move_in(&dir, &date_dir)?;
    Ok(finished)
}

fn switched_day(date_dir: &Path, date: Date) -> Result<Day, StoreError> {
    let text = whole_day_toml(&date_dir.join(DAY_TOML))
        .ok_or_else(|| StoreError::Rejected("the date's day.toml is not whole".into()))?;
    read_day_head(date, &text)
        .map(|(day, _)| day)
        .map_err(StoreError::Damaged)
}

/// `orders.csv` and `order-contents.toml` as the date's `day.toml` names them: left in the date
/// folder when there, else taken from the working folder or written from `operation.toml`.
fn complete_records(
    dir: &Path,
    date_dir: &Path,
    operation: Option<&Operation>,
) -> Result<(), StoreError> {
    let text = whole_day_toml(&date_dir.join(DAY_TOML)).unwrap_or_default();
    let named = named_hashes(&text)
        .ok_or_else(|| StoreError::Rejected("the date's day.toml is not whole".into()))?;
    for ((name, want), from_operation) in [ORDERS_CSV, ORDER_CONTENTS_TOML]
        .into_iter()
        .zip(named)
        .zip(operation_texts(operation))
    {
        let working = dir.join(name);
        if hash_of(&date_dir.join(name)).as_deref() == Some(want.as_str()) {
            if working.exists() {
                fs::remove_file(&working).map_err(|e| StoreError::io(&working, e))?;
            }
        } else if hash_of(&working).as_deref() != Some(want.as_str()) {
            match from_operation {
                Some(text) if sha256_of_bytes(text.as_bytes()).as_str() == want => {
                    write_replacing(&working, text.as_bytes())?;
                }
                _ => return Err(StoreError::Rejected(format!("{name} is nowhere to be had"))),
            }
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
/// it took away and the date's three files as they were put back over the change's, `day.toml`
/// last. Run again after a stop, the first part is not done twice once the second has begun.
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
        for file in brought_in(date_dir, date, &before_text, operation)? {
            let path = date_dir.join(&file);
            if !kept.join(&file).exists() && path.is_file() {
                move_file(&path, &dir.join(&file))?;
            }
        }
        progress::append(dir, Code::TakenOut, &[])?;
    }
    for file in files_in(&kept)? {
        if ![ORDERS_CSV, ORDER_CONTENTS_TOML, DAY_TOML].contains(&file.as_str()) {
            move_file(&kept.join(&file), &date_dir.join(&file))?;
        }
    }
    let had_none = before_text.is_empty();
    for name in [ORDERS_CSV, ORDER_CONTENTS_TOML] {
        let (from, to) = (kept.join(name), date_dir.join(name));
        if from.is_file() {
            move_file(&from, &to)?;
        } else if had_none {
            remove_if_there(&to)?;
        }
    }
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
        false => named_files(
            &read_day_head(date, before_text)
                .map_err(StoreError::Damaged)?
                .0,
        ),
    };
    let after = match whole_day_toml(&date_dir.join(DAY_TOML)) {
        Some(text) => named_files(&read_day_head(date, &text).map_err(StoreError::Damaged)?.0),
        None => BTreeSet::new(),
    };
    Ok(after.difference(&before).cloned().collect())
}

/// The files a date's records name: each live batch's input PDFs and group PDFs, and the reprints.
fn named_files(day: &Day) -> BTreeSet<String> {
    live_inputs(day)
        .into_iter()
        .chain(day.live.values().flat_map(|live| live.output_files()))
        .chain(day.reprints.iter().map(|reprint| reprint.file.clone()))
        .collect()
}
