//! The migration of a date's files to this copy's schema: which dates' `day.toml` are of an older
//! schema (3.x, or a lower Y of this copy's X), and a date written again as this copy writes it. It
//! runs only when the owner chooses it, never on its own; the app asks first and names the files.

use std::fs;
use std::io::Read;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::schema::Schema;

use crate::StoreError;
use crate::date::{DateFiles, DateFolder, read_text};
use crate::dates::dates;
use crate::day::v3::{V3_DAY_TOML_SCHEMA, read_v3};
use crate::day::{DAY_TOML, DAY_TOML_SCHEMA, Day, ORDER_CONTENTS_TOML, ORDERS_CSV, schema_of};
use crate::lock::DataLock;
use crate::working::{Operation, OperationKind};

/// A date whose `day.toml` is of an older schema than this copy writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StaleDate {
    pub date: Date,
    /// The schema its `day.toml` names (`3.0`).
    pub schema: String,
}

/// The `day.toml` schemas a date is migrated from, oldest first: 3.x, then every lower Y of this
/// copy's X. Only `day.toml` is looked at; the date's other files are written again with it.
pub fn migrated_schemas() -> Vec<Schema> {
    let mut older = V3_DAY_TOML_SCHEMA.behind();
    older.push(V3_DAY_TOML_SCHEMA);
    older.extend(DAY_TOML_SCHEMA.behind());
    older
}

fn is_stale(schema: &str) -> bool {
    Schema::parse(schema).is_some_and(|found| migrated_schemas().contains(&found))
}

/// Where a file's `schema` key is looked for: the first line `day.toml` is written with.
const HEAD: u64 = 128;

/// The dates whose `day.toml` is of an older Y than this copy writes, oldest first. Only the start
/// of each file is read, so a year of dates is looked at in moments; a date without `day.toml`, or
/// whose first line names no schema, is not one of them (opening it says what is wrong).
pub fn stale_dates(data_dir: &Path) -> Result<Vec<StaleDate>, StoreError> {
    let mut stale = Vec::new();
    for date in dates(data_dir)? {
        let path = DateFolder::new(data_dir, date).dir().join(DAY_TOML);
        let Some(schema) = first_line_schema(&path)? else {
            continue;
        };
        if is_stale(&schema) {
            stale.push(StaleDate { date, schema });
        }
    }
    Ok(stale)
}

/// The older schema a date's `day.toml` names, when it is behind this copy's (Check data); none
/// when it is this copy's, or names none.
pub fn stale_schema(folder: &DateFolder) -> Result<Option<String>, StoreError> {
    let schema = first_line_schema(&folder.dir().join(DAY_TOML))?;
    Ok(schema.filter(|schema| is_stale(schema)))
}

/// The `schema` a `day.toml` names on its first line; none when the file is not there or says none.
fn first_line_schema(path: &Path) -> Result<Option<String>, StoreError> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(StoreError::io(path, error)),
    };
    let mut head = Vec::new();
    (&mut file)
        .take(HEAD)
        .read_to_end(&mut head)
        .map_err(|error| StoreError::io(path, error))?;
    let head = String::from_utf8_lossy(&head);
    let line = head.lines().next().unwrap_or_default();
    Ok(line
        .strip_prefix("schema = \"")
        .and_then(|rest| rest.strip_suffix('"'))
        .map(str::to_string))
}

/// Write `date` again as this copy writes it, from its files alone: what they never held stays
/// empty. A date that is damaged, that another copy is writing, or that has a change left
/// unfinished, is not migrated and says why.
pub fn migrate_date(data_dir: &Path, date: Date) -> Result<Vec<StoreError>, StoreError> {
    let folder = DateFolder::new(data_dir, date);
    let day = read_older(&folder)?;
    write_migrated(data_dir, day)
}

/// Whether a date of this schema (`3.2`) lacks values its stored inputs can give: 4.0 and later hold
/// every one.
pub fn lacks_values(schema: &str) -> bool {
    Schema::parse(schema).is_some_and(|found| found <= V3_DAY_TOML_SCHEMA)
}

/// A date of an older schema as this copy holds it: every value its files saved, what they never
/// held empty. One of its files missing, or damaged, is not migrated.
pub fn read_older(folder: &DateFolder) -> Result<Day, StoreError> {
    let dir = folder.dir();
    let missing = |name: &str| {
        StoreError::Rejected(format!("{name} is missing. Put it back, then try again"))
    };
    let text = |name: &str| read_text(&dir.join(name))?.ok_or_else(|| missing(name));
    let day = text(DAY_TOML)?;
    if schema_of(&day).is_some_and(|schema| DAY_TOML_SCHEMA.is_behind(schema)) {
        let files = DateFiles::read(folder)?;
        if !files.writable()
            && let Some(gone) = files.changed().iter().find(|changed| changed.missing)
        {
            return Err(missing(gone.file));
        }
        files.check_writable()?;
        return Ok(files.day);
    }
    let (orders, contents) = (text(ORDERS_CSV)?, text(ORDER_CONTENTS_TOML)?);
    read_v3(folder.date(), &day, &orders, &contents).map_err(StoreError::Damaged)
}

/// Write `day`, read by [`read_older`], as this copy writes it, under the data folder's lock: a
/// change writes the six files whole and takes the older ones away. What failed after the switch is
/// returned: the date is migrated.
pub fn write_migrated(data_dir: &Path, day: Day) -> Result<Vec<StoreError>, StoreError> {
    let _lock = DataLock::acquire(data_dir)?;
    let folder = DateFolder::new(data_dir, day.date);
    let mut files = DateFiles::read(&folder)?;
    let mut operation = Operation::new(OperationKind::Migrate, &day);
    operation.remove = vec![ORDERS_CSV.to_string(), ORDER_CONTENTS_TOML.to_string()];
    let work = files.begin(operation)?;
    files.commit(&work, day).inspect_err(|_| {
        let _ = work.give_up();
    })
}
