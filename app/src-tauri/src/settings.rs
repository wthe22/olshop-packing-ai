//! The files the app keeps (data/README.md): `packing-app.toml` beside the program, the app's own
//! preferences (the data folder and the theme); and, inside the data folder, `parser.toml` (how
//! labels are read) and `config.toml` (the accounts and the sort rules), each written from the
//! bundled copy when it is missing and from then on the owner's. `app.toml` beside them is
//! `packing-store`'s to read and write.

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use packing_engine::accounts::Account;
use packing_engine::record::SCHEMA;
use packing_engine::schema::{Schema, SchemaFit};
use packing_engine::unknown::{UnknownKey, unknown_toml_keys};
use packing_engine::workflows::{
    APP_TOML, BUNDLED_CONFIG, BUNDLED_PARSER, CONFIG_FILE, PARSER_FILE, Workflows, WorkflowsError,
    convert_config, convert_parser, load_workflows, of_a_newer_version, older_config, older_parser,
    unknown_app_toml_keys, unknown_rules_keys, write_accounts,
};
use packing_store::app_toml_text;
use serde::{Deserialize, Serialize};

pub(crate) const APP_FILE: &str = "packing-app.toml";

/// The data folder a first start offers: `packing-data` inside the program's folder.
pub(crate) const DEFAULT_DATA_DIR: &str = "packing-data";

/// The window's colours: Windows' own choice, or always light or dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    fn as_str(self) -> &'static str {
        match self {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }
}

/// What this copy reads of `packing-app.toml`; a key it does not know is passed over.
#[derive(Default, Deserialize)]
struct Root {
    data_dir: Option<PathBuf>,
    #[serde(default)]
    theme: Theme,
}

/// `packing-app.toml`'s text; empty when the file is missing.
fn read_text(program: &Path) -> Result<String, String> {
    let path = program.join(APP_FILE);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
        Err(error) => Err(format!("Cannot read {}: {error}.", path.display())),
    }
}

/// `packing-app.toml` as read, of a version this copy reads; the defaults when it is missing.
fn read_root(program: &Path) -> Result<Root, String> {
    #[derive(Deserialize)]
    struct Version {
        schema: String,
    }
    let text = read_text(program)?;
    if text.is_empty() {
        return Ok(Root::default());
    }
    let error = |message: String| format!("{APP_FILE}: {message}");
    let found = toml::from_str::<Version>(&text)
        .map_err(|e| error(e.message().to_string()))?
        .schema;
    match Schema::parse(&found).map(|version| SCHEMA.fit(version)) {
        Some(SchemaFit::Reads) => {}
        Some(SchemaFit::Newer) => {
            return Err(error(format!(
                "schema {found} is of a newer format: this copy reads {}. Update this copy.",
                SCHEMA.family()
            )));
        }
        Some(SchemaFit::Older) | None => {
            return Err(error(format!(
                "schema {found} is not one this copy reads ({}).",
                SCHEMA.family()
            )));
        }
    }
    toml::from_str(&text).map_err(|e| error(e.message().to_string()))
}

/// Set `key` in `packing-app.toml`, or remove it with `None`, every other key kept as it is, a
/// newer copy's too; a new file starts with this copy's `schema`.
fn write_key(program: &Path, key: &str, value: Option<toml_edit::Value>) -> Result<(), String> {
    let mut doc: toml_edit::DocumentMut = read_text(program)?
        .parse()
        .map_err(|error| format!("{APP_FILE}: {error}"))?;
    if !doc.contains_key("schema") {
        doc["schema"] = toml_edit::value(SCHEMA.to_string());
    }
    match value {
        Some(value) => doc[key] = toml_edit::Item::Value(value),
        None => {
            doc.remove(key);
        }
    }
    let path = program.join(APP_FILE);
    fs::write(&path, doc.to_string())
        .map_err(|error| format!("Cannot write {}: {error}.", path.display()))
}

/// The data folder `packing-app.toml` names, a relative path taken from the program's folder;
/// none when the file or its `data_dir` is missing.
pub(crate) fn data_dir(program: &Path) -> Result<Option<PathBuf>, String> {
    Ok(read_root(program)?.data_dir.map(|dir| program.join(dir)))
}

/// Write `packing-app.toml` naming `dir`, relative to the program's folder when it is inside it.
/// Returns the folder as the app uses it.
pub(crate) fn set_data_dir(program: &Path, dir: &Path) -> Result<PathBuf, String> {
    let stored = dir
        .strip_prefix(program)
        .map_or_else(|_| dir.to_path_buf(), Path::to_path_buf);
    read_root(program)?;
    write_key(
        program,
        "data_dir",
        Some(stored.to_string_lossy().as_ref().into()),
    )?;
    Ok(program.join(stored))
}

/// The theme `packing-app.toml` names; `system` when it names none.
pub(crate) fn theme(program: &Path) -> Result<Theme, String> {
    Ok(read_root(program)?.theme)
}

/// Write the theme into `packing-app.toml`, the data folder kept.
pub(crate) fn set_theme(program: &Path, theme: Theme) -> Result<(), String> {
    read_root(program)?;
    write_key(program, "theme", Some(theme.as_str().into()))
}

/// The keys of `packing-app.toml`, `parser.toml`, `config.toml` and `app.toml` this version does not know, as
/// Settings names them: each is kept and not used. A file of a newer version is expected to hold
/// some and names none; a rules file that does not load names none (its error does).
pub(crate) fn unknown_keys(program: &Path) -> Result<Vec<String>, String> {
    let app = read_text(program)?;
    let mut found: Vec<(&str, UnknownKey)> = Vec::new();
    if !of_a_newer_version(&app) {
        // `schema` is read on its own, before the rest.
        found.extend(
            unknown_toml_keys::<Root>(&app)
                .into_iter()
                .filter(|key| key.path != "schema")
                .map(|key| (APP_FILE, key)),
        );
    }
    if data_dir(program)?.is_some() {
        let (parser, config) = texts(program)?;
        found.extend(unknown_rules_keys(&parser, &config));
        let kept = app_toml_text(&data_folder(program)?).map_err(|error| error.to_string())?;
        found.extend((unknown_app_toml_keys(&kept).into_iter()).map(|key| (APP_TOML, key)));
    }
    Ok(found
        .into_iter()
        .map(|(file, key)| {
            format!("{file}, {key} is not a key this version knows. It is kept and not used.")
        })
        .collect())
}

/// The data folder in use, which holds `parser.toml` and `config.toml`.
fn data_folder(program: &Path) -> Result<PathBuf, String> {
    data_dir(program)?.ok_or_else(|| "No data folder is set yet.".to_string())
}

/// Write `text` to `path` unless a file is there already, so a copy that starts at the same time
/// never replaces the other's file.
fn write_if_missing(path: &Path, text: &str) -> Result<(), String> {
    let created = OpenOptions::new().write(true).create_new(true).open(path);
    match created {
        Ok(mut file) => file.write_all(text.as_bytes()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    }
    .map_err(|error| format!("Cannot write {}: {error}.", path.display()))
}

/// Write `parser.toml` and `config.toml` from the bundled copies where missing; the data folder
/// opened for writing has both.
pub(crate) fn ensure_files(program: &Path) -> Result<(), String> {
    let dir = data_folder(program)?;
    let (parser, config) = (dir.join(PARSER_FILE), dir.join(CONFIG_FILE));
    if !parser.is_file() || !config.is_file() {
        fs::create_dir_all(&dir)
            .map_err(|error| format!("Cannot create {}: {error}.", dir.display()))?;
        write_if_missing(&parser, BUNDLED_PARSER)?;
        write_if_missing(&config, BUNDLED_CONFIG)?;
    }
    Ok(())
}

/// The texts of `parser.toml` and `config.toml` as the files hold them; a missing file reads as its
/// bundled copy and is not written.
fn raw_texts(program: &Path) -> Result<(String, String), String> {
    let dir = data_folder(program)?;
    let read = |name: &str, bundled: &str| {
        let path = dir.join(name);
        match fs::read_to_string(&path) {
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(bundled.to_string()),
            read => read.map_err(|error| format!("Cannot read {}: {error}.", path.display())),
        }
    };
    Ok((
        read(PARSER_FILE, BUNDLED_PARSER)?,
        read(CONFIG_FILE, BUNDLED_CONFIG)?,
    ))
}

/// The texts of the two files for reading: a file of an older format is converted in memory, and
/// written only by the owner's migration at start.
fn texts(program: &Path) -> Result<(String, String), String> {
    let (parser, config) = raw_texts(program)?;
    let (parser, config) = (
        in_memory(&parser, PARSER_FILE),
        in_memory(&config, CONFIG_FILE),
    );
    Ok((
        parser.map_err(|e| e.to_string())?,
        config.map_err(|e| e.to_string())?,
    ))
}

/// The text of `file` as this copy reads it: converted when it is of an older format.
fn in_memory(text: &str, file: &str) -> Result<String, WorkflowsError> {
    match file {
        PARSER_FILE if older_parser(text).is_some() => convert_parser(text),
        CONFIG_FILE if older_config(text).is_some() => convert_config(text),
        _ => Ok(text.to_string()),
    }
}

/// The schema of `file`'s `text` when it is of an older format, which this copy converts in memory.
fn older(text: &str, file: &str) -> Option<String> {
    match file {
        PARSER_FILE => older_parser(text),
        _ => older_config(text),
    }
}

/// The days *Delete output PDFs* waits as a `config.toml` of format 1.x holds them; none in any
/// other.
pub(crate) fn older_delete_days(program: &Path) -> Result<Option<u16>, String> {
    let (_, config) = raw_texts(program)?;
    packing_engine::workflows::older_delete_days(&config).map_err(|error| error.to_string())
}

/// An edit of `file` refused while it is of an older format: the migration at start writes it.
fn refuse_older(text: &str, file: &str) -> Result<(), String> {
    match older(text, file) {
        Some(schema) => Err(format!(
            "{file} is of format {schema}: Packing migrates it when it starts."
        )),
        None => Ok(()),
    }
}

/// The rules of the data folder, with the text of `config.toml` (the sort rules and the accounts)
/// they were read from. A file that does not load stops with its name, line and column.
pub(crate) fn workflows(program: &Path) -> Result<(String, Workflows), String> {
    let (parser, config) = texts(program)?;
    let rules = load_workflows(&parser, &config).map_err(|error| error.to_string())?;
    Ok((config, rules))
}

/// A rules file that does not load, as New batch shows it: the file, where it is, the line (0:
/// none), that line as written, and why.
#[derive(Debug, Serialize)]
pub(crate) struct RulesFault {
    pub file: &'static str,
    pub path: String,
    pub line: usize,
    pub text: String,
    pub reason: String,
}

/// What is wrong in the rules files, or none when they load. A file of an older format is shown
/// as converted, which the reason says.
pub(crate) fn rules_fault(program: &Path) -> Option<RulesFault> {
    let (raw_parser, raw_config) = raw_texts(program).ok()?;
    // A conversion that fails names a line of the old text; one that loads wrongly, of the new.
    let (parser, config, error) = match (
        in_memory(&raw_parser, PARSER_FILE),
        in_memory(&raw_config, CONFIG_FILE),
    ) {
        (Err(error), _) => (raw_parser.clone(), raw_config.clone(), error),
        (_, Err(error)) => (raw_parser.clone(), raw_config.clone(), error),
        (Ok(parser), Ok(config)) => {
            let error = load_workflows(&parser, &config).err()?;
            (parser, config, error)
        }
    };
    let (written, raw) = if error.file == PARSER_FILE {
        (&parser, &raw_parser)
    } else {
        (&config, &raw_config)
    };
    let why = error.message.lines().next().unwrap_or_default();
    let text = written
        .lines()
        .nth(error.line.saturating_sub(1))
        .unwrap_or_default();
    Some(RulesFault {
        file: error.file,
        path: data_folder(program)
            .ok()?
            .join(error.file)
            .display()
            .to_string(),
        line: error.line,
        text: text.trim().to_string(),
        reason: match older(raw, error.file) {
            Some(schema) => format!("{} {schema} could not be migrated: {why}", error.file),
            None => why.to_string(),
        },
    })
}

/// The text of `parser.toml`, which the checks of `config.toml` read.
pub(crate) fn parser_text(program: &Path) -> Result<String, String> {
    let (parser, _) = raw_texts(program)?;
    in_memory(&parser, PARSER_FILE).map_err(|e| e.to_string())
}

/// Replace `config.toml` with `text`, through a temporary file renamed into place.
pub(crate) fn write_config(program: &Path, text: &str) -> Result<(), String> {
    replace(&data_folder(program)?.join(CONFIG_FILE), text)
}

/// Replace `parser.toml` with `text`, through a temporary file renamed into place.
pub(crate) fn write_parser(program: &Path, text: &str) -> Result<(), String> {
    replace(&data_folder(program)?.join(PARSER_FILE), text)
}

pub(crate) fn replace(path: &Path, text: &str) -> Result<(), String> {
    let temporary = path.with_extension("toml.partial");
    fs::write(&temporary, text)
        .and_then(|()| fs::rename(&temporary, path))
        .map_err(|error| format!("Cannot write {}: {error}.", path.display()))
}

/// The accounts `config.toml` lists, in the order they were made.
pub(crate) fn accounts(program: &Path) -> Result<Vec<Account>, String> {
    Ok(workflows(program)?.1.accounts)
}

/// Change the accounts of `config.toml` as it is now, so another copy's change is kept; the
/// caller holds the data folder's lock. Nothing is written when `change` refuses. Returns the
/// accounts written.
pub(crate) fn change_accounts(
    program: &Path,
    change: impl FnOnce(&mut Vec<Account>) -> Result<(), String>,
) -> Result<Vec<Account>, String> {
    refuse_older(&raw_texts(program)?.1, CONFIG_FILE)?;
    let (parser, config) = texts(program)?;
    let mut accounts = load_workflows(&parser, &config)
        .map_err(|error| error.to_string())?
        .accounts;
    change(&mut accounts)?;
    let (written, rules) =
        write_accounts(&parser, &config, &accounts).map_err(|error| error.to_string())?;
    write_config(program, &written)?;
    Ok(rules.accounts)
}

/// Change `config.toml` as it is now with `edit`, which gets the two files' texts and returns the
/// new config and the rules it holds; the caller holds the data folder's lock. Nothing is written
/// when `edit` refuses. Returns the rules as they were and as they are now.
pub(crate) fn change_config(
    program: &Path,
    edit: impl FnOnce(&str, &str) -> Result<(String, Workflows), String>,
) -> Result<(Workflows, Workflows), String> {
    refuse_older(&raw_texts(program)?.1, CONFIG_FILE)?;
    let (parser, config) = texts(program)?;
    let before = load_workflows(&parser, &config).map_err(|error| error.to_string())?;
    let (written, after) = edit(&parser, &config)?;
    write_config(program, &written)?;
    Ok((before, after))
}

/// Change `parser.toml` as it is now with `edit`, which gets the two files' texts and returns the
/// new parser and the rules it holds; the caller holds the data folder's lock. Returns the rules.
pub(crate) fn change_parser(
    program: &Path,
    edit: impl FnOnce(&str, &str) -> Result<(String, Workflows), String>,
) -> Result<Workflows, String> {
    let (parser, _) = raw_texts(program)?;
    refuse_older(&parser, PARSER_FILE)?;
    let (_, config) = texts(program)?;
    let (written, rules) = edit(&parser, &config)?;
    write_parser(program, &written)?;
    Ok(rules)
}
