//! The migration of a date (save.md): every value its files saved kept, what those of 3.x never held
//! taken from its stored inputs (a value saved empty, the warnings of its printed pages), then
//! written as the six files. A date whose inputs are not all there is written from its files alone.
//! It runs when the owner chooses it, on the dev PC: a date of 3.x has every input read.

use std::path::Path;

use jiff::civil::Date;
use packing_store::{
    DateFolder, StoreError, lacks_values, read_older, stale_schema, write_migrated,
};

use crate::BatchError;
use crate::fix::{CheckRequest, fill_from_inputs};

/// Migrate `date` of the data folder `data_dir`, reading its inputs with `request` when its files
/// lack values; what failed after it was written.
pub fn migrate_date(
    request: &CheckRequest<'_>,
    data_dir: &Path,
    date: Date,
) -> Result<Vec<StoreError>, BatchError> {
    let folder = DateFolder::new(data_dir, date);
    let mut day = read_older(&folder)?;
    if stale_schema(&folder)?.is_some_and(|schema| lacks_values(&schema)) {
        day = fill_from_inputs(request, &folder, day)?;
    }
    Ok(write_migrated(data_dir, day)?)
}
