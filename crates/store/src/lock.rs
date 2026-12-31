//! The data folder's write lock. Copies of the app, on this PC or another, share one data folder;
//! `.lock` is held with `File::try_lock` only while one of them writes (a commit and the file moves
//! around it, a summary made on request, a write of the accounts), and `.lock-holder` beside it says which copy
//! holds it (Windows refuses to read a locked file).

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use packing_engine::record::Datetime;

use crate::StoreError;

pub const LOCK: &str = ".lock";
pub const LOCK_HOLDER: &str = ".lock-holder";

/// How long a write waits for another copy's write to end: longer than the save of a big batch.
const WAIT: Duration = Duration::from_secs(60);
const RETRY: Duration = Duration::from_millis(100);

/// The data folder's lock; released when dropped.
pub struct DataLock {
    _file: File,
}

impl DataLock {
    /// Take the lock, waiting while another copy writes; after a minute the error names it.
    pub fn acquire(data_dir: &Path) -> Result<Self, StoreError> {
        let start = Instant::now();
        loop {
            if let Some(lock) = Self::try_acquire(data_dir)? {
                return Ok(lock);
            }
            if start.elapsed() >= WAIT {
                return Err(StoreError::LockHeld {
                    holder: holder(data_dir),
                });
            }
            thread::sleep(RETRY);
        }
    }

    /// Take the lock if no other copy is writing; `None` while one is. A data folder that is not there is
    /// never made here: one moved or renamed would come back empty.
    pub fn try_acquire(data_dir: &Path) -> Result<Option<Self>, StoreError> {
        let path = data_dir.join(LOCK);
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|e| match data_dir.is_dir() {
                true => StoreError::io(&path, e),
                false => StoreError::NoDataFolder(data_dir.to_path_buf()),
            })?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(StoreError::io(&path, error)),
        }
        let holder_path = data_dir.join(LOCK_HOLDER);
        fs::write(&holder_path, holder_text()).map_err(|e| StoreError::io(&holder_path, e))?;
        Ok(Some(Self { _file: file }))
    }
}

/// What `.lock-holder` says, as the message shows it; none while it is being written.
fn holder(data_dir: &Path) -> Option<String> {
    fs::read_to_string(data_dir.join(LOCK_HOLDER))
        .map(|text| text.trim().to_string())
        .ok()
        .filter(|text| !text.is_empty())
        .map(|text| shown(&text))
}

/// `PC-2, process 4242, since 2026-10-07T10:42:13+07:00` as `PC-2, since 10:42`; a holder of
/// another shape as it is.
fn shown(holder: &str) -> String {
    let short = holder
        .split_once(", process ")
        .and_then(|(computer, rest)| {
            let (_, since) = rest.split_once(", since ")?;
            let since = Datetime::parse(since).ok()?;
            Some(format!(
                "{computer}, since {}",
                since.zoned().strftime("%H:%M")
            ))
        });
    short.unwrap_or_else(|| holder.to_string())
}

/// `<computer>, process <pid>, since <time>`.
fn holder_text() -> String {
    let computer = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "this PC".to_string());
    format!(
        "{computer}, process {}, since {}\n",
        std::process::id(),
        Datetime::now()
    )
}

#[cfg(test)]
mod tests {
    use testkit::TempDir;

    use super::*;

    #[test]
    fn the_holder_shows_its_computer_and_time_of_day() {
        let cases = [
            (
                "PC-2, process 4242, since 2026-10-07T10:42:13+07:00",
                "PC-2, since 10:42",
            ),
            (
                "PC-2, process 4242, since yesterday",
                "PC-2, process 4242, since yesterday",
            ),
            ("PC-2", "PC-2"),
        ];
        for (written, wanted) in cases {
            assert_eq!(shown(written), wanted, "{written}");
        }
        let held = StoreError::LockHeld {
            holder: Some(shown(cases[0].0)),
        };
        assert_eq!(
            held.to_string(),
            "Another copy of the app (PC-2, since 10:42) is still saving to the data folder, so \
             nothing was changed. Try again in a moment."
        );
    }

    #[test]
    fn a_holder_that_cannot_be_read_is_not_named() {
        let dir = TempDir::new("lock-holder");
        assert_eq!(holder(dir.path()), None, "no file yet");
        fs::write(dir.path().join(LOCK_HOLDER), "\n").unwrap();
        assert_eq!(holder(dir.path()), None, "being written");
        assert_eq!(
            StoreError::LockHeld { holder: None }.to_string(),
            "Another copy of the app is still saving to the data folder, so nothing was changed. Try \
             again in a moment."
        );
    }
}
