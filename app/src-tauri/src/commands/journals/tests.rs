use std::collections::BTreeMap;
use std::fs;
use std::time::SystemTime;

use testkit::TempDir;

use super::*;
use crate::commands::day::overview;
use crate::commands::start::{start_information, use_folder};
use crate::{READ_ONLY, settings};

const DAY: &str = "2026-10-07";

/// A program folder naming a data folder whose one date still holds a journal.
fn journal_folder(tag: &str) -> (TempDir, AppState, PathBuf) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    fs::create_dir_all(dir.join(DAY)).unwrap();
    fs::write(dir.join(DAY).join(JOURNAL), b"{\"seq\":1}\n").unwrap();
    let state = AppState::new(program.path().to_path_buf());
    (program, state, dir)
}

/// Every file under `dir` with its bytes and modify time.
fn files(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let modified = fs::metadata(&path).unwrap().modified().unwrap();
            found.insert(path.clone(), (fs::read(&path).unwrap(), modified));
        }
    }
    found
}

#[test]
fn the_start_asks_first_and_read_only_writes_nothing() {
    let (_program, state, dir) = journal_folder("app-read-only");
    let before = files(&dir);
    let info = start_information(&state).unwrap();
    assert_eq!(info.journal_dates, [DAY]);
    assert!(!state.has_data(), "no date opens before the owner answers");
    let chosen = use_folder(&state, &dir).unwrap();
    assert_eq!(chosen.journal_dates, [DAY], "choosing the folder asks too");
    assert!(!state.has_data());

    open_read_only(&state).unwrap();
    assert!(start_information(&state).unwrap().read_only);
    let day = serde_json::to_value(overview(&state, DAY).unwrap()).unwrap();
    assert_eq!(day["journal"], true);
    assert_eq!(state.write_data(|_, _| Ok(())), Err(READ_ONLY.to_string()));
    assert_eq!(
        files(&dir),
        before,
        "no lock, no day.toml, no parser.toml or config.toml"
    );
}

#[test]
fn open_leaves_a_date_with_a_journal_read_only() {
    let (_program, state, dir) = journal_folder("app-journal-open");
    open_data(&state, dir.clone()).unwrap();
    let day = serde_json::to_value(overview(&state, DAY).unwrap()).unwrap();
    assert_eq!(day["journal"], true);
    assert_eq!(day["totals"]["batches"], 0);
    assert!(!dir.join(DAY).join("day.toml").exists());
    assert!(!dir.join(DAY).join(".partial").exists());
}
