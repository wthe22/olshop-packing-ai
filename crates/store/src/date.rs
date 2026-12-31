//! A date folder, its files as read when it opens (save.md, *When a date opens*): each file checked
//! against `checksum.toml`, the files read, the inputs and the outputs checked. An archived date has
//! no inputs and outputs to check.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::schema::Schema;

use crate::StoreError;
use crate::archive::is_archived;
use crate::day::{
    CHECKED_FILES, CHECKSUM_TOML, DAY_TOML, DAY_TOML_SCHEMA, Damage, DateText, Day,
    ORDER_CONTENTS_CSV, ORDER_CONTENTS_CSV_SCHEMA, PAGES_CSV, PAGES_CSV_SCHEMA, PROBLEMS_TOML,
    PROBLEMS_TOML_SCHEMA, RECORD_FILES, SUMMARY_TOML, checksum_named, read_day, read_day_head,
    seal_holds, unseal,
};
use crate::files::sha256_of_bytes;
use crate::inputs::{InputProblem, check_inputs, live_inputs};
use crate::outputs::{MissingOutput, missing_outputs};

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

    /// The data folder the date folder is in.
    pub fn data_dir(&self) -> &Path {
        self.dir.parent().unwrap_or(&self.dir)
    }
}

/// A file of the date changed outside the program, or missing: `day.toml` whose seal does not hold,
/// a file `checksum.toml` names that is not as it says, or one of the five beside `day.toml` gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub file: &'static str,
    pub missing: bool,
}

/// The files beside `day.toml`, as `DateFiles::seen` holds their SHA-256.
pub const DATA_FILES: [&str; 5] = [
    PAGES_CSV,
    ORDER_CONTENTS_CSV,
    PROBLEMS_TOML,
    SUMMARY_TOML,
    CHECKSUM_TOML,
];

/// A date's files as read: its [`Day`], or the damage that stops it.
pub struct DateFiles {
    pub(crate) folder: DateFolder,
    pub(crate) day: Day,
    /// The SHA-256 the last line of `day.toml` named when it was read; none: no `day.toml`.
    pub(crate) seal: Option<String>,
    /// The SHA-256 of each of [`DATA_FILES`] as read; none: not there.
    pub(crate) seen: [Option<String>; 5],
    damage: Option<Damage>,
    changed: Vec<ChangedFile>,
    /// One of the files is of a newer minor version than this copy writes.
    pub(crate) newer: bool,
}

impl DateFiles {
    /// After a commit the files are as `day.toml` says.
    pub(crate) fn clear_changed(&mut self) {
        self.changed.clear();
    }

    /// Read the date's files; damage is kept, not returned, so the date can still be viewed. A file
    /// changed outside the program is read as it is, and named in [`DateFiles::changed`]; with
    /// `pages.csv`, `order-contents.csv` or `problems.toml` missing the batches show without their
    /// pages.
    pub fn read(folder: &DateFolder) -> Result<Self, StoreError> {
        let mut files = DateFiles {
            folder: folder.clone(),
            day: Day::new(folder.date()),
            seal: None,
            seen: Default::default(),
            damage: None,
            changed: Vec::new(),
            newer: false,
        };
        let dir = folder.dir();
        let Some(day_text) = read_text(&dir.join(DAY_TOML))? else {
            files.damage = missing_day_toml(dir);
            return Ok(files);
        };
        files.seal = unseal(&day_text).map(|(_, hex)| hex.to_string());
        let mut read: Vec<Option<DataFile>> = Vec::new();
        for name in DATA_FILES {
            read.push(read_data_file(&dir.join(name))?);
        }
        for (at, file) in read.iter().enumerate() {
            files.seen[at] = file.as_ref().map(|f| f.sha256.clone());
        }
        files.changed = changed(&day_text, &read);
        let versions = [
            (Some(day_text.as_str()), DAY_TOML_SCHEMA),
            (text_of(&read[0]), PAGES_CSV_SCHEMA),
            (text_of(&read[1]), ORDER_CONTENTS_CSV_SCHEMA),
            (text_of(&read[2]), PROBLEMS_TOML_SCHEMA),
        ];
        files.newer = (versions.into_iter())
            .any(|(text, ours)| text.and_then(schema_of).is_some_and(|v| ours.is_ahead(v)));
        let not_text = (DATA_FILES.iter().zip(&read).take(3))
            .find(|(_, file)| file.as_ref().is_some_and(|f| f.text.is_none()));
        let date = folder.date();
        let result = match (text_of(&read[0]), text_of(&read[1]), text_of(&read[2])) {
            _ if not_text.is_some() => Err(Damage {
                file: not_text.map_or(PAGES_CSV, |(file, _)| file),
                line: None,
                reason: "it is not UTF-8 text; save it again as CSV UTF-8".into(),
            }),
            (Some(pages), Some(contents), Some(problems)) => read_day(
                date,
                &DateText {
                    day: &day_text,
                    pages,
                    contents,
                    problems,
                },
            ),
            _ => read_day_head(date, &day_text),
        };
        match result {
            Ok(day) => files.day = day,
            Err(damage) => files.damage = Some(damage),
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

    /// The files changed outside the program or missing, until a commit writes them again.
    pub fn changed(&self) -> &[ChangedFile] {
        &self.changed
    }

    /// The SHA-256 of `checksum.toml` as read; none: not there.
    pub(crate) fn checksum_seen(&self) -> Option<String> {
        self.seen[4].clone()
    }

    /// Whether a change may be written: no damage, and none of `pages.csv`, `order-contents.csv`
    /// and `problems.toml` missing. A file changed outside the program, or `summary.toml` or
    /// `checksum.toml` missing, is only warned about: the change writes it again.
    pub fn writable(&self) -> bool {
        self.damage.is_none()
            && (self.changed.iter())
                .all(|changed| !changed.missing || !CHECKED_FILES.contains(&changed.file))
    }

    /// Whether a file of the date on disk is no longer the one read: another copy of the app
    /// committed to the date, or a file was changed outside the program. A file that cannot be
    /// read counts as changed, so the read that follows names it.
    pub fn changed_on_disk(&self) -> bool {
        let dir = self.folder.dir();
        let day = match read_text(&dir.join(DAY_TOML)) {
            Ok(text) => text
                .as_deref()
                .and_then(|t| unseal(t).map(|(_, hex)| hex.to_string())),
            Err(_) => return true,
        };
        if day != self.seal {
            return true;
        }
        DATA_FILES.iter().zip(&self.seen).any(|(name, seen)| {
            match read_data_file(&dir.join(name)) {
                Ok(file) => file.map(|f| f.sha256) != *seen,
                Err(_) => true,
            }
        })
    }

    /// After a commit: the seal and SHA-256 of the files the change wrote.
    pub(crate) fn wrote(&mut self, texts: &[(&'static str, String); 6], next: Day) {
        let sha = |text: &String| sha256_of_bytes(text.as_bytes()).as_str().to_string();
        for (at, name) in DATA_FILES.iter().enumerate() {
            self.seen[at] = (texts.iter())
                .find(|(file, _)| file == name)
                .map(|(_, t)| sha(t));
        }
        let day = &texts[5].1;
        self.seal = unseal(day).map(|(_, hex)| hex.to_string());
        self.day = next;
        self.clear_changed();
    }
}

/// An opened date: its files and what the open-time checks found and did.
pub struct OpenedDate {
    pub files: DateFiles,
    /// Its PDFs were removed (archive.md): its inputs and outputs are not checked.
    pub archived: bool,
    pub inputs: Vec<InputProblem>,
    pub outputs: Vec<MissingOutput>,
}

/// Open a date: its files read, and its inputs and outputs checked unless it is archived. Nothing is
/// written: a change left unfinished is asked about at start.
pub fn open_date(folder: &DateFolder) -> Result<OpenedDate, StoreError> {
    let dir = folder.dir();
    let files = DateFiles::read(folder)?;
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
    })
}

/// A file beside `day.toml` as on disk: the SHA-256 of its bytes, and its text when it is UTF-8.
struct DataFile {
    sha256: String,
    text: Option<String>,
}

/// The version a file's text says it is of: a TOML file's `schema` key, or the last column of a CSV
/// file's header.
fn schema_of(text: &str) -> Option<Schema> {
    let named = text.lines().take(10).find_map(|line| {
        (line.strip_prefix("schema = ")).or_else(|| Some(line.rsplit_once(",schema:")?.1))
    })?;
    Schema::parse(named.trim().trim_matches('"'))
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

/// `day.toml` when its seal does not hold; each file beside it that is missing; each file
/// `checksum.toml` names whose SHA-256 is not the one it names.
fn changed(day: &str, read: &[Option<DataFile>]) -> Vec<ChangedFile> {
    let mut changed: Vec<ChangedFile> = Vec::new();
    if !seal_holds(day) {
        changed.push(ChangedFile {
            file: DAY_TOML,
            missing: false,
        });
    }
    let named = text_of(&read[4])
        .and_then(checksum_named)
        .unwrap_or_default();
    for (name, file) in DATA_FILES.iter().zip(read) {
        let differs = match (file, named.get(*name)) {
            (None, _) => true,
            (Some(file), Some(want)) => file.sha256 != *want,
            (Some(_), None) => false,
        };
        if differs {
            changed.push(ChangedFile {
                file: name,
                missing: file.is_none(),
            });
        }
    }
    changed
}

/// The damage of a date folder without `day.toml`: none unless its other files are there.
pub(crate) fn missing_day_toml(dir: &Path) -> Option<Damage> {
    (RECORD_FILES.iter())
        .filter(|f| **f != DAY_TOML)
        .any(|f| dir.join(f).exists())
        .then(|| Damage {
            file: DAY_TOML,
            line: None,
            reason: "it is missing".into(),
        })
}

pub(crate) fn read_text(path: &Path) -> Result<Option<String>, StoreError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(StoreError::io(path, error)),
    }
}
