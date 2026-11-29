//! Start (program.md): the data folder `packing-app.toml` names, its lock and the rules in it; *About*, the version, and opening a file or folder in Explorer.

use std::path::{Path, PathBuf};
use std::process::Command;

use packing_pdf::PDFIUM_VERSION;

use serde::Serialize;
use tauri::State;

use crate::commands::journals::journal_dates;
use crate::settings::{self, DEFAULT_DATA_DIR, Theme};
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
    /// Its dates that still hold a journal: while there is one, no date opens until the owner
    /// answers.
    pub(crate) journal_dates: Vec<String>,
    /// The owner chose to look at the data folder without changing it.
    pub(crate) read_only: bool,

    /// Whether the PDFium worker started (its dll was found).
    pdfium_ready: bool,
    /// Today's date on the PC (`YYYY-MM-DD`); the Day screen opens there.
    today: String,
    version: String,
    theme: Theme,
}

/// Open the data folder `packing-app.toml` names, as at start: the lock taken, the rules of its
/// two files checked, the search index built. A folder with a date that still holds a journal is
/// not opened: the owner answers first.
pub(crate) fn start_information(state: &AppState) -> Result<StartInfo, String> {
    let program = state.program();
    let mut journals = Vec::new();
    if !state.has_data()
        && let Some(dir) = settings::data_dir(program)?
    {
        journals = journal_dates(&dir)?;
        if journals.is_empty() {
            open_data(state, dir)?;
        }
    }
    let data_folder = match state.with_data(|data| Ok(data.dir.clone())) {
        Ok(dir) => Some(dir),
        Err(_) => settings::data_dir(program)?,
    };
    Ok(StartInfo {
        exe_dir: program.display().to_string(),
        data_folder: data_folder.map(|dir| dir.display().to_string()),
        journal_dates: journals,
        read_only: state.with_data(|data| Ok(data.read_only)).unwrap_or(false),
        pdfium_ready: state.ensure_worker(),
        today: today().to_string(),
        version: version_text(),
        theme: settings::theme(program)?,
    })
}

/// Open `dir`; a folder that cannot be written stops here, and so does a file in it that does not
/// load (`parser.toml` and `config.toml` are written from the bundled copies when missing).
pub(crate) fn open_data(state: &AppState, dir: PathBuf) -> Result<(), String> {
    let data = Data::new(dir).map_err(|error| error.to_string())?;
    settings::ensure_files(state.program())?;
    settings::workflows(state.program())?;
    state.index().rebuild(data.dir.clone());
    state.set_data(data);
    Ok(())
}

/// The data folder chosen, and its dates that still hold a journal.
#[derive(Debug, Serialize)]
pub struct FolderChoice {
    pub(crate) data_folder: String,
    /// While there is one, the folder is not opened: the window asks first, as at start.
    pub(crate) journal_dates: Vec<String>,
    /// The folder in use was chosen again and stays read-only.
    pub(crate) read_only: bool,
}

/// Write `packing-app.toml` naming `dir` and open it, unless a date of it holds a journal. The
/// folder in use is kept as it is.
pub(crate) fn use_folder(state: &AppState, dir: &Path) -> Result<FolderChoice, String> {
    let dir = settings::set_data_dir(state.program(), dir)?;
    let in_use = state.with_data(|data| Ok(data.dir == dir)).unwrap_or(false);
    let mut journals = Vec::new();
    if !in_use {
        journals = journal_dates(&dir)?;
        match journals.is_empty() {
            true => open_data(state, dir.clone())?,
            false => state.clear_data(),
        }
    }
    Ok(FolderChoice {
        data_folder: dir.display().to_string(),
        journal_dates: journals,
        read_only: state.with_data(|data| Ok(data.read_only)).unwrap_or(false),
    })
}

#[tauri::command]
pub fn start_info(state: State<'_, AppState>) -> Result<StartInfo, String> {
    start_information(&state)
}

/// *Use this folder*: the `data` folder inside the program's folder.
#[tauri::command]
pub fn use_program_folder(state: State<'_, AppState>) -> Result<FolderChoice, String> {
    let dir = state.program().join(DEFAULT_DATA_DIR);
    use_folder(&state, &dir)
}

/// *Choose a folder* / Settings *Change*.
#[tauri::command]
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
    schema: String,
}

#[tauri::command]
pub fn about() -> About {
    About {
        version: version_text(),
        built: BUILT.to_string(),
        pdfium: PDFIUM_VERSION.to_string(),
        schema: packing_store::DAY_TOML_SCHEMA.to_string(),
    }
}

/// Settings › *Data*: the keys of the program's files this version does not know, kept and not used.
#[tauri::command]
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
/// A path that is not there is refused: Explorer would open its home page.
pub(crate) fn open_with_explorer(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return Err(format!("Cannot open {path}: it is not there any more."));
    }
    explorer_command(path)
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Cannot open {path}: {error}."))
}

#[tauri::command]
pub fn open_path(path: String) -> Result<(), String> {
    open_with_explorer(&path)
}

#[tauri::command]
pub fn show_in_folder(path: String) -> Result<(), String> {
    open_with_explorer(&path)
}

#[cfg(test)]
mod tests;
