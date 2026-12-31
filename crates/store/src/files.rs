//! File helpers the store shares: a file's SHA-256, a move that names a file Windows refuses to move, and a folder's size.

use std::fs::{self, DirEntry, FileType};
use std::io::{Read, Write};
use std::path::Path;

use packing_engine::record::Sha256;
use sha2::{Digest, Sha256 as Hasher};

use crate::StoreError;

/// The SHA-256 of a file's bytes.
pub fn sha256_of(path: &Path) -> Result<Sha256, StoreError> {
    let mut file = fs::File::open(path).map_err(|e| StoreError::io(path, e))?;
    let mut hasher = Hasher::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|e| StoreError::io(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(digest(hasher))
}

/// The SHA-256 of bytes in memory.
pub(crate) fn sha256_of_bytes(bytes: &[u8]) -> Sha256 {
    digest(Hasher::new_with_prefix(bytes))
}

fn digest(hasher: Hasher) -> Sha256 {
    let hex = format!("{:x}", hasher.finalize());
    Sha256::try_from(hex).expect("a SHA-256 digest is 64 hex characters")
}

/// What a file being written is named after its own name, until it is whole.
pub(crate) const TEMPORARY: &str = ".tmp";

/// Move `from` to `to`, replacing a file there. A move Windows refuses because a file is open
/// is `FileInUse`, naming the one of the two the owner must close.
pub(crate) fn move_file(from: &Path, to: &Path) -> Result<(), StoreError> {
    fs::rename(from, to).map_err(|error| {
        match to.is_file() {
            true => check_replaceable(to).err(),
            false => None,
        }
        .unwrap_or_else(|| StoreError::refused(from, error))
    })
}

/// Whether the file at `path` can be replaced or moved now: `FileInUse` names one another program
/// holds open. Only Windows holds a file so.
#[cfg(windows)]
pub(crate) fn check_replaceable(path: &Path) -> Result<(), StoreError> {
    use std::os::windows::fs::OpenOptionsExt;

    const DELETE: u32 = 0x0001_0000;
    (fs::OpenOptions::new().access_mode(DELETE).open(path))
        .map(drop)
        .map_err(|error| StoreError::refused(path, error))
}

#[cfg(not(windows))]
pub(crate) fn check_replaceable(_path: &Path) -> Result<(), StoreError> {
    Ok(())
}

/// Write `bytes` to `path` whole: into `{path}.tmp`, `sync_all`ed, then renamed over `path`, so the
/// file is the old one or the new one, never half of either. An error names `path`, the file the owner
/// knows.
pub fn write_replacing(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(TEMPORARY);
    let temporary = path.with_file_name(name);
    let mut file = fs::File::create(&temporary).map_err(|e| StoreError::io(path, e))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| StoreError::io(path, e))?;
    drop(file);
    move_file(&temporary, path)
}

/// The files directly inside `dir`, sorted by name; none when `dir` does not exist.
pub(crate) fn files_in(dir: &Path) -> Result<Vec<String>, StoreError> {
    names_in(dir, FileType::is_file)
}

/// The folders directly inside `dir`, sorted by name; none when `dir` does not exist.
pub(crate) fn folders_in(dir: &Path) -> Result<Vec<String>, StoreError> {
    names_in(dir, FileType::is_dir)
}

fn names_in(dir: &Path, wanted: fn(&FileType) -> bool) -> Result<Vec<String>, StoreError> {
    let mut names = Vec::new();
    for entry in entries_of(dir)? {
        let kind = entry.file_type().map_err(|e| StoreError::io(dir, e))?;
        if wanted(&kind) {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    Ok(names)
}

/// What is directly inside `dir`; nothing when it does not exist.
fn entries_of(dir: &Path) -> Result<Vec<DirEntry>, StoreError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(StoreError::io(dir, error)),
    };
    (entries.collect::<Result<_, _>>()).map_err(|e| StoreError::io(dir, e))
}

/// The size of every file in `dir` and its subfolders together; 0 when `dir` does not exist.
pub fn folder_size(dir: &Path) -> Result<u64, StoreError> {
    let mut total = 0;
    for entry in entries_of(dir)? {
        let meta = entry.metadata().map_err(|e| StoreError::io(dir, e))?;
        total += if meta.is_dir() {
            folder_size(&entry.path())?
        } else {
            meta.len()
        };
    }
    Ok(total)
}
