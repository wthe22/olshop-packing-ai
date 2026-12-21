//! `app.toml` of the data folder (data/README.md): read whole and written whole, read again first, so
//! two copies of the app never lose each other's change.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use packing_engine::workflows::{APP_TOML, AppToml};

use crate::StoreError;
use crate::files::write_replacing;

/// The text of `app.toml`; empty when the file is not there.
pub fn app_toml_text(data_dir: &Path) -> Result<String, StoreError> {
    let path = data_dir.join(APP_TOML);
    match fs::read_to_string(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        read => read.map_err(|error| StoreError::io(&path, error)),
    }
}

/// What `app.toml` holds; nothing when the file is not there.
pub fn read_app_toml(data_dir: &Path) -> Result<AppToml, StoreError> {
    AppToml::read(&app_toml_text(data_dir)?).map_err(StoreError::AppToml)
}

/// Change `app.toml` as it is now; the caller holds the data folder's lock. A file that does not
/// read, or is of a newer format, is not written over, and one `change` leaves as it is is not
/// written.
pub fn change_app_toml<R>(
    data_dir: &Path,
    change: impl FnOnce(&mut AppToml) -> R,
) -> Result<R, StoreError> {
    let text = app_toml_text(data_dir)?;
    let before = AppToml::read(&text).map_err(StoreError::AppToml)?;
    let mut next = before.clone();
    let changed = change(&mut next);
    if next != before {
        let written = next.written(&text).map_err(StoreError::AppToml)?;
        write_replacing(&data_dir.join(APP_TOML), written.as_bytes())?;
    }
    Ok(changed)
}
