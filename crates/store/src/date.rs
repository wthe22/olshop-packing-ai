//! A date folder, its files as read when it opens (save.md, *When a date opens*): `.partial/`
//! settled, the hashes of `orders.csv` and `order-contents.toml`, the three files read, the inputs
//! and the outputs checked. An archived date has no inputs and outputs to check.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use serde::Deserialize;

use crate::StoreError;
use crate::archive::is_archived;
use crate::day::{
    DAY_TOML, Damage, DateText, Day, ORDER_CONTENTS_TOML, ORDERS_CSV, auto_increment_of, read_day,
    unseal,
};
use crate::files::sha256_of_bytes;
use crate::inputs::{InputProblem, check_inputs, live_inputs};
use crate::outputs::{MissingOutput, missing_outputs};
use crate::partial::{Settled, settle_partial};

/// Where the dates of v0.8.0-beta.4 and older kept their history; `tools/migrate-journal.py`
/// moves it out when it converts the date.
pub const JOURNAL: &str = "journal.jsonl";

/// `{data_dir}/{date}/`: the work of one date for every account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateFolder {
    date: Date,
    dir: PathBuf,
}

impl DateFolder {
    pub fn new(data_dir: &Path, date: Date) -> Self {
        Self {
            date,
            dir: data_dir.join(date.to_string()),
        }
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

/// `orders.csv` or `order-contents.toml` not as `day.toml` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub file: &'static str,
    pub missing: bool,
}

/// A date's files as read: its [`Day`], or the damage that stops it.
pub struct DateFiles {
    pub(crate) folder: DateFolder,
    pub(crate) day: Day,
    /// The SHA-256 the last line of `day.toml` named when it was read; none: no `day.toml`.
    pub(crate) seal: Option<String>,
    /// The SHA-256 of `orders.csv` and `order-contents.toml` as read; none: not there.
    pub(crate) seen: [Option<String>; 2],
    damage: Option<Damage>,
    changed: Vec<ChangedFile>,
    accepted: bool,
}

impl DateFiles {
    /// After a commit the files are as `day.toml` says.
    pub(crate) fn clear_changed(&mut self) {
        self.changed.clear();
    }

    /// Read the date's files; damage is kept, not returned, so the date can still be viewed.
    /// `accept` takes a changed file as it is.
    pub fn read(folder: &DateFolder, accept: bool) -> Result<Self, StoreError> {
        let mut files = DateFiles {
            folder: folder.clone(),
            day: Day::new(folder.date()),
            seal: None,
            seen: [None, None],
            damage: None,
            changed: Vec::new(),
            accepted: accept,
        };
        let dir = folder.dir();
        if dir.join(JOURNAL).is_file() {
            files.damage = Some(Damage {
                file: JOURNAL,
                line: None,
                reason: "this date is still in the format of v0.8.0-beta.4 and older; close \
                         Packing and run tools/migrate-journal.py convert on the data folder"
                    .into(),
            });
            return Ok(files);
        }
        let Some(day_text) = read_text(&dir.join(DAY_TOML))? else {
            if [ORDERS_CSV, ORDER_CONTENTS_TOML]
                .iter()
                .any(|f| dir.join(f).exists())
            {
                files.damage = Some(Damage {
                    file: DAY_TOML,
                    line: None,
                    reason: "it is missing beside orders.csv and order-contents.toml".into(),
                });
            }
            return Ok(files);
        };
        files.seal = unseal(&day_text).map(|(_, hex)| hex.to_string());
        let orders = read_data_file(&dir.join(ORDERS_CSV))?;
        let contents = read_data_file(&dir.join(ORDER_CONTENTS_TOML))?;
        files.seen = [&orders, &contents].map(|file| file.as_ref().map(|f| f.sha256.clone()));
        files.changed = changed(&day_text, [&orders, &contents]);
        let not_text = [(ORDERS_CSV, &orders), (ORDER_CONTENTS_TOML, &contents)]
            .into_iter()
            .find(|(_, file)| file.as_ref().is_some_and(|f| f.text.is_none()));
        let both = text_of(&orders).zip(text_of(&contents));
        let read = |orders_and_contents| {
            read_day(
                folder.date(),
                &DateText {
                    day: &day_text,
                    orders_and_contents,
                },
            )
        };
        let result = match both {
            _ if accept && not_text.is_some() => Err(Damage {
                file: not_text.map_or(ORDERS_CSV, |(file, _)| file),
                line: None,
                reason: "it is not UTF-8 text; save it again as CSV UTF-8".into(),
            }),
            Some(_) if files.changed.is_empty() || accept => read(both),
            // A changed file that does not read is damage only once accepted.
            Some(_) => read(both).or_else(|_| read(None)),
            None => read(None),
        };
        match result {
            Ok(day) => files.day = day,
            Err(damage) => files.damage = Some(damage),
        }
        if let Some(next) = text_of(&contents).and_then(auto_increment_of) {
            files.day.keep_content_ids_from(next);
        }
        Ok(files)
    }

    pub fn day(&self) -> &Day {
        &self.day
    }

    pub fn folder(&self) -> &DateFolder {
        &self.folder
    }

    pub fn damage(&self) -> Option<&Damage> {
        self.damage.as_ref()
    }

    /// The date still keeps its journal: only `tools/migrate-journal.py` reads it.
    pub fn has_journal(&self) -> bool {
        self.damage.as_ref().is_some_and(|d| d.file == JOURNAL)
    }

    /// The files changed outside the program or missing, until a commit writes them again.
    pub fn changed(&self) -> &[ChangedFile] {
        &self.changed
    }

    /// The SHA-256 of `orders.csv` and `order-contents.toml` as read; none: not there.
    pub fn seen(&self) -> &[Option<String>; 2] {
        &self.seen
    }

    pub fn accepted(&self) -> bool {
        self.accepted
    }

    /// Whether a change may be written: no damage, and no file changed outside the program unless
    /// it was accepted (a missing one never is).
    pub fn writable(&self) -> bool {
        self.damage.is_none()
            && self
                .changed
                .iter()
                .all(|changed| self.accepted && !changed.missing)
    }

    /// Whether a file of the date on disk is no longer the one read: another copy of the app
    /// committed to the date, or a file was changed outside the program. A file that cannot be
    /// read counts as changed, so the read that follows names it.
    pub fn changed_on_disk(&self) -> bool {
        let dir = self.folder.dir();
        let seal = |text: Option<String>| {
            text.as_deref()
                .and_then(|t| unseal(t).map(|(_, hex)| hex.to_string()))
        };
        let now = |name| read_data_file(&dir.join(name)).map(|file| file.map(|f| f.sha256));
        match (
            read_text(&dir.join(DAY_TOML)),
            now(ORDERS_CSV),
            now(ORDER_CONTENTS_TOML),
        ) {
            (Ok(day), Ok(orders), Ok(contents)) => {
                seal(day) != self.seal || [orders, contents] != self.seen
            }
            _ => true,
        }
    }
}

/// An opened date: its files and what the open-time checks found and did.
pub struct OpenedDate {
    pub files: DateFiles,
    /// Its PDFs were removed (archive.md): its inputs and outputs are not checked.
    pub archived: bool,
    pub inputs: Vec<InputProblem>,
    pub settled: Settled,
    pub outputs: Vec<MissingOutput>,
}

/// Open a date while this copy holds the data folder's lock: `.partial/` is settled first.
pub fn open_date(folder: &DateFolder, accept: bool) -> Result<OpenedDate, StoreError> {
    open(folder, accept, true)
}

/// Open a date for viewing only: nothing is written, `.partial/` is left to the copy that writes.
pub fn view_date(folder: &DateFolder, accept: bool) -> Result<OpenedDate, StoreError> {
    open(folder, accept, false)
}

fn open(folder: &DateFolder, accept: bool, may_write: bool) -> Result<OpenedDate, StoreError> {
    let dir = folder.dir();
    let settled = if may_write && !dir.join(JOURNAL).is_file() {
        settle_partial(dir)?
    } else {
        Settled::Nothing
    };
    let files = DateFiles::read(folder, accept)?;
    let day = &files.day;
    let archived = is_archived(dir, &live_inputs(day));
    let checked = !archived && files.damage.is_none();
    Ok(OpenedDate {
        inputs: if checked {
            check_inputs(folder, day)?
        } else {
            Vec::new()
        },
        outputs: if checked {
            missing_outputs(dir, day)
        } else {
            Vec::new()
        },
        files,
        archived,
        settled,
    })
}

/// Each of `orders.csv` and `order-contents.toml` that is missing, or whose SHA-256 is not the
/// one `day.toml` holds. A `day.toml` that does not read names none: the read names it.
/// `orders.csv` or `order-contents.toml` as on disk: the SHA-256 of its bytes, and its text when it
/// is UTF-8.
struct DataFile {
    sha256: String,
    text: Option<String>,
}

fn text_of(file: &Option<DataFile>) -> Option<&str> {
    file.as_ref().and_then(|f| f.text.as_deref())
}

fn read_data_file(path: &Path) -> Result<Option<DataFile>, StoreError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(DataFile {
            sha256: sha256_of_bytes(&bytes).as_str().to_string(),
            text: String::from_utf8(bytes).ok(),
        })),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StoreError::io(path, error)),
    }
}

/// The SHA-256 `day.toml` names for `orders.csv` and `order-contents.toml`.
pub(crate) fn named_hashes(day: &str) -> Option<[String; 2]> {
    #[derive(Deserialize)]
    struct Hashes {
        orders_csv_sha256: String,
        order_contents_sha256: String,
    }
    let hashes = unseal(day).and_then(|(body, _)| toml::from_str::<Hashes>(body).ok())?;
    Some([hashes.orders_csv_sha256, hashes.order_contents_sha256])
}

fn changed(day: &str, [orders, contents]: [&Option<DataFile>; 2]) -> Vec<ChangedFile> {
    let Some([orders_want, contents_want]) = named_hashes(day) else {
        return Vec::new();
    };
    [
        (ORDERS_CSV, orders, orders_want),
        (ORDER_CONTENTS_TOML, contents, contents_want),
    ]
    .into_iter()
    .filter_map(|(file, read, want)| match read {
        None => Some(ChangedFile {
            file,
            missing: true,
        }),
        Some(read) if read.sha256 != want => Some(ChangedFile {
            file,
            missing: false,
        }),
        Some(_) => None,
    })
    .collect()
}

/// A file's text; none when it is not there.
pub(crate) fn read_text(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StoreError::io(path, error)),
    }
}
