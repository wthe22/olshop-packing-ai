//! Start (program.md): the data folder `packing-app.toml` names, its lock and the rules in it; *About*, the version, and opening a file or folder in Explorer.

use std::path::{Path, PathBuf};
use std::process::Command;

use packing_engine::record::SCHEMA;
use packing_engine::schema::Schema;
use packing_engine::workflows::{
    APP_TOML, APP_TOML_SCHEMA, AppToml, CONFIG_FILE, CONFIG_SCHEMA, PARSER_FILE, PARSER_SCHEMA,
    newer_app_toml,
};
use packing_pdf::PDFIUM_VERSION;
use packing_store::{
    CHECKSUM_TOML, CHECKSUM_TOML_SCHEMA, DAY_TOML, DAY_TOML_SCHEMA, LABEL_PAGES_CSV,
    LABEL_PAGES_CSV_SCHEMA, ORDER_CONTENTS_CSV, ORDER_CONTENTS_CSV_SCHEMA, PROBLEMS_TOML,
    PROBLEMS_TOML_SCHEMA, SUMMARY_TOML, SUMMARY_TOML_SCHEMA, StoreError, app_toml_text,
    migrated_schemas,
};

use serde::Serialize;
use tauri::State;

use crate::commands::migrate::{self, Migration};
use crate::commands::unfinished::{self, UnfinishedChange};
use crate::settings::{self, APP_FILE, DEFAULT_DATA_DIR, Theme};
use crate::{AppState, Data, today};

/// The program's name as the window title and the title bar show it.
pub(crate) const PROGRAM_NAME: &str = "Packing";

/// When the program was compiled, `2026-10-30 09:15` in the PC's time zone (set by `build.rs`).
pub(crate) const BUILT: &str = env!("PACKING_BUILT");

/// The shown form of the program's version: `v` + the Cargo workspace's `version` (`0.3.3` → `v0.3.3`). The
/// app inherits that version, so the root `Cargo.toml` is the one place; the window title,
/// the title bar and *About* all take this text.
pub(crate) fn version_text() -> String {
    format!("v{}", crate::APP_VERSION)
}

/// The OS window title and the title bar's brand text.
pub(crate) fn window_title() -> String {
    format!("{PROGRAM_NAME} {}", version_text())
}

/// What the window needs to open the Start prompt or the Day screen.
#[derive(Serialize)]
pub struct StartInfo {
    /// Where the program is: a first start offers its `data` folder.
    exe_dir: String,
    /// The data folder in use; none until `packing-app.toml` names one.
    data_folder: Option<String>,
    /// Why the data folder could not be opened as usual: the window offers **Open in Read-only**.
    pub(crate) problem: Option<String>,
    /// It is not there, so there is no data to view: **Choose another folder** is offered instead.
    pub(crate) folder_missing: bool,
    /// The owner chose to look at the data folder without changing it.
    pub(crate) read_only: bool,
    /// The changes that did not finish: the window asks about each before anything else.
    pub(crate) unfinished: Vec<UnfinishedChange>,
    /// The dates saved by an older schema: the window asks before it writes them again.
    pub(crate) migration: Option<Migration>,
    /// Today's date on the PC (`YYYY-MM-DD`); the Day screen opens there.
    today: String,
    version: String,
    theme: Theme,
}

/// Open the data folder `packing-app.toml` names, as at start: the lock taken, the rules of its
/// two files checked; no date is read yet. A folder that does not open names why.
pub(crate) fn start_information(state: &AppState) -> Result<StartInfo, String> {
    let program = state.program();
    let mut problem = None;
    if !state.has_data()
        && let Some(dir) = settings::data_dir(program)?
    {
        problem = open_data(state, dir).err();
    }
    let data_folder = match state.with_data(|data| Ok(data.dir.clone())) {
        Ok(dir) => Some(dir),
        Err(_) => settings::data_dir(program)?,
    };
    let (unfinished, migration) = match problem {
        None if state.has_data() => (unfinished::pending(state)?, migrate::pending(state)?),
        _ => (Vec::new(), None),
    };
    state.ensure_worker();
    Ok(StartInfo {
        exe_dir: program.display().to_string(),
        folder_missing: problem.is_some()
            && data_folder.as_deref().is_some_and(|dir| !dir.is_dir()),
        data_folder: data_folder.map(|dir| dir.display().to_string()),
        problem,
        read_only: state.with_data(|data| Ok(data.read_only)).unwrap_or(false),
        unfinished,
        migration,
        today: today().to_string(),
        version: version_text(),
        theme: settings::theme(program)?,
    })
}

/// Open `dir`; a folder that cannot be written stops here, and so does a file in it that does not
/// load (`parser.toml` and `config.toml` are written from the bundled copies when missing). An
/// `app.toml` of a newer format does not: the Reminders page and Settings say so.
pub(crate) fn open_data(state: &AppState, dir: PathBuf) -> Result<(), String> {
    let data = Data::new(dir).map_err(|error| match error {
        StoreError::NoDataFolder(dir) => format!(
            "{} was not found. If it was moved or renamed, choose it where it is now. If its drive is not connected, connect the drive and start the app again.",
            dir.display()
        ),
        error => error.to_string(),
    })?;
    settings::ensure_files(state.program())?;
    settings::workflows(state.program())?;
    let app = app_toml_text(&data.dir).map_err(|error| error.to_string())?;
    if !newer_app_toml(&app) {
        AppToml::read(&app).map_err(|error| error.to_string())?;
    }
    state.summaries().reset(data.dir.clone());
    state.set_data(data);
    Ok(())
}

/// The data folder chosen, and why it could not be opened as usual.
#[derive(Debug, Serialize)]
pub struct FolderChoice {
    pub(crate) data_folder: String,
    /// The window offers **Open in Read-only**, as at start.
    pub(crate) problem: Option<String>,
    /// It is not there and cannot be made: **Choose another folder** is offered instead, as at start.
    pub(crate) folder_missing: bool,
    /// The folder in use was chosen again and stays read-only.
    pub(crate) read_only: bool,
    /// The changes that did not finish: the window asks about each before anything else.
    pub(crate) unfinished: Vec<UnfinishedChange>,
    /// The dates saved by an older schema: the window asks before it writes them again.
    pub(crate) migration: Option<Migration>,
}

/// Write `packing-app.toml` naming `dir`, made when it is not there, and open it. The folder in use is
/// kept as it is.
pub(crate) fn use_folder(state: &AppState, dir: &Path) -> Result<FolderChoice, String> {
    let dir = settings::set_data_dir(state.program(), dir)?;
    let in_use = state.with_data(|data| Ok(data.dir == dir)).unwrap_or(false);
    let mut problem = None;
    if !in_use {
        // What was prepared in the folder before is not saved into this one.
        state.clear_draft();
        problem = std::fs::create_dir_all(&dir)
            .map_err(|error| settings::refused("create", &dir, &error))
            .and_then(|()| open_data(state, dir.clone()))
            .err();
        if problem.is_some() {
            state.clear_data();
        }
    }
    let (unfinished, migration) = match problem {
        None => (unfinished::pending(state)?, migrate::pending(state)?),
        Some(_) => (Vec::new(), None),
    };
    Ok(FolderChoice {
        data_folder: dir.display().to_string(),
        folder_missing: problem.is_some() && !dir.is_dir(),
        problem,
        read_only: state.with_data(|data| Ok(data.read_only)).unwrap_or(false),
        unfinished,
        migration,
    })
}

#[tauri::command(async)]
pub fn start_info(state: State<'_, AppState>) -> Result<StartInfo, String> {
    start_information(&state)
}

/// *Use this folder*: the `data` folder inside the program's folder.
#[tauri::command(async)]
pub fn use_program_folder(state: State<'_, AppState>) -> Result<FolderChoice, String> {
    let dir = state.program().join(DEFAULT_DATA_DIR);
    use_folder(&state, &dir)
}

/// The data folder chosen at the start or in Settings.
#[tauri::command(async)]
pub fn choose_data_folder(
    state: State<'_, AppState>,
    path: String,
) -> Result<FolderChoice, String> {
    use_folder(&state, Path::new(&path))
}

/// The OS title bar's theme; `None` follows Windows.
pub(crate) fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

/// The theme menu: the choice is written into `packing-app.toml` and the OS title bar
/// follows it.
#[tauri::command]
pub fn set_theme(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    theme: Theme,
) -> Result<(), String> {
    settings::set_theme(state.program(), theme)?;
    window
        .set_theme(window_theme(theme))
        .map_err(|error| error.to_string())
}

/// Settings › *About*.
#[derive(Serialize)]
pub struct About {
    version: String,
    built: String,
    pdfium: String,
    /// The schema this copy writes, of each stored file: a date's six, then the data folder's
    /// three and `packing-app.toml`.
    schemas: Vec<FileSchema>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct FileSchema {
    file: &'static str,
    schema: String,
    /// The older schemas of the file this copy migrates, oldest first; none when it migrates none.
    migrates: Vec<String>,
}

#[tauri::command]
pub fn about() -> About {
    let schemas = [
        (DAY_TOML, DAY_TOML_SCHEMA, migrated_schemas()),
        (LABEL_PAGES_CSV, LABEL_PAGES_CSV_SCHEMA, Vec::new()),
        (ORDER_CONTENTS_CSV, ORDER_CONTENTS_CSV_SCHEMA, Vec::new()),
        (PROBLEMS_TOML, PROBLEMS_TOML_SCHEMA, Vec::new()),
        (SUMMARY_TOML, SUMMARY_TOML_SCHEMA, Vec::new()),
        (CHECKSUM_TOML, CHECKSUM_TOML_SCHEMA, Vec::new()),
        (PARSER_FILE, PARSER_SCHEMA, vec![Schema::new(1, 0)]),
        (
            CONFIG_FILE,
            CONFIG_SCHEMA,
            vec![Schema::new(1, 0), Schema::new(2, 0)],
        ),
        (APP_TOML, APP_TOML_SCHEMA, Vec::new()),
        (APP_FILE, SCHEMA, Vec::new()),
    ];
    About {
        version: version_text(),
        built: BUILT.to_string(),
        pdfium: PDFIUM_VERSION.to_string(),
        schemas: schemas
            .into_iter()
            .map(|(file, schema, migrates)| FileSchema {
                file,
                schema: schema.to_string(),
                migrates: migrates.iter().map(ToString::to_string).collect(),
            })
            .collect(),
    }
}

/// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
#[tauri::command(async)]
pub fn unknown_keys(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    settings::unknown_keys(state.program())
}

/// The Explorer command for `path` (separate so a test can read its arguments back).
fn explorer_command(path: &str) -> Command {
    let mut command = Command::new("explorer");
    command.arg(path);
    command
}

/// Open a file with the PC's default program, or a folder as a folder in Explorer. The path is
/// Explorer's **only** argument: Explorer parses `/select,<path>` itself and does not understand
/// the quotes Rust puts around an argument that holds a space, so it opened *Documents* instead.
/// A path that is not there is refused: Explorer would open its home page. Why Explorer did not start is
/// left out: Windows' reason is about Explorer and would read as one about `path`.
pub(crate) fn open_with_explorer(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return Err(format!("Cannot open {path}: it was not found."));
    }
    explorer_command(path)
        .spawn()
        .map(|_| ())
        .map_err(|_| match Path::new(path).is_dir() {
            true => format!("Cannot open {path}."),
            false => format!("Cannot open {path} with the default app."),
        })
}

#[tauri::command(async)]
pub fn show_in_folder(path: String) -> Result<(), String> {
    open_with_explorer(&path)
}

#[cfg(test)]
mod tests;
