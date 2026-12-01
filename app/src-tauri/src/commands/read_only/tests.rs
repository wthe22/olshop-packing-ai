use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

use testkit::TempDir;

use super::*;
use crate::commands::day::overview;
use crate::commands::start::{open_data, start_information, use_folder};
use crate::{READ_ONLY, settings};

const DAY: &str = "2026-10-07";

/// A program folder naming a data folder whose `config.toml` does not parse.
fn broken_folder(tag: &str) -> (TempDir, AppState, PathBuf) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    fs::create_dir_all(dir.join(DAY)).unwrap();
    fs::write(dir.join("config.toml"), b"schema = \"1.0\"\n[accounts\n").unwrap();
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
fn a_folder_that_does_not_open_names_why_and_read_only_writes_nothing() {
    let (_program, state, dir) = broken_folder("app-read-only");
    let info = start_information(&state).unwrap();
    let problem = info.problem.expect("the start names the problem");
    assert!(problem.contains("config.toml"), "{problem}");
    assert!(!state.has_data(), "the folder is not opened");
    let chosen = use_folder(&state, &dir).unwrap();
    assert!(chosen.problem.is_some(), "choosing the folder names it too");
    assert!(!state.has_data());

    let before = files(&dir);
    open_read_only(&state).unwrap();
    let info = start_information(&state).unwrap();
    assert!(info.read_only && info.problem.is_none());
    let Err(day) = overview(&state, DAY) else {
        panic!("the Day screen needs the rules")
    };
    assert!(
        day.contains("config.toml"),
        "the Day screen names the file: {day}"
    );
    assert_eq!(state.write_data(|_, _| Ok(())), Err(READ_ONLY.to_string()));
    assert_eq!(files(&dir), before, "no lock, no day.toml, no rules file");
}

#[test]
fn a_sound_folder_opens_with_no_problem() {
    let (_program, state, dir) = broken_folder("app-sound");
    fs::remove_file(dir.join("config.toml")).unwrap();
    let info = start_information(&state).unwrap();
    assert_eq!(info.problem, None);
    assert!(state.has_data() && !info.read_only);
    open_data(&state, dir).unwrap();
}
