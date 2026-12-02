use std::cell::RefCell;
use std::fs;

use jiff::civil::date;
use packing_engine::record::OutputFile;
use packing_store::{DateFolder, ORDERS_CSV, sha256_of, unseal};
use testkit::TempDir;

use super::*;
use crate::commands::read_only::open_read_only;
use crate::commands::start::{start_information, use_folder};
use crate::{settings, testing};

/// A data folder with one batch saved on 2026-10-07, its `day.toml` as schema 3.0 wrote it.
fn old_folder(tag: &str) -> (TempDir, AppState, DateFolder) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    let folder = DateFolder::new(&dir, date(2026, 10, 7));
    let output = |file: &str, group: &str| OutputFile {
        file: file.into(),
        group: Some(group.into()),
    };
    let outputs = vec![
        output("1-A Sepatu x2.pdf", "A"),
        output("1-Z Lainnya x1.pdf", "Z"),
    ];
    testing::save(&folder, testkit::batch(1, outputs));
    as_schema_3_0(&folder);
    let state = AppState::new(program.path().to_path_buf());
    (program, state, folder)
}

/// `folder`'s `day.toml` as schema 3.0 wrote it: no `shops`, sealed again.
fn as_schema_3_0(folder: &DateFolder) {
    let path = folder.dir().join("day.toml");
    let text = fs::read_to_string(&path).unwrap();
    let (body, _) = unseal(&text).unwrap();
    let old: String = body
        .replace("schema = \"3.1\"", "schema = \"3.0\"")
        .lines()
        .filter(|line| !line.starts_with("shops = "))
        .map(|line| format!("{line}\n"))
        .collect();
    let scratch = folder.dir().join("scratch.txt");
    fs::write(&scratch, &old).unwrap();
    let seal = sha256_of(&scratch).unwrap();
    fs::remove_file(&scratch).unwrap();
    fs::write(&path, format!("{old}# sha256: {seal}\n")).unwrap();
}

fn day_toml(folder: &DateFolder) -> String {
    fs::read_to_string(folder.dir().join("day.toml")).unwrap()
}

#[test]
fn start_names_the_files_and_writes_nothing_before_the_answer() {
    let (program, state, folder) = old_folder("app-migrate-ask");
    let before = day_toml(&folder);
    let info = start_information(&state).unwrap();
    assert_eq!(
        info.migration,
        Some(Migration {
            to: "3.1".into(),
            files: vec![MigrationFile {
                file: r"2026-10-07\day.toml".into(),
                schema: "3.0".into(),
                reason: None,
            }],
        })
    );
    assert!(info.problem.is_none());
    assert_eq!(day_toml(&folder), before, "nothing is written at start");
    let again = AppState::new(program.path().to_path_buf());
    assert!(
        start_information(&again).unwrap().migration.is_some(),
        "the question is asked at every start until it is answered"
    );
}

#[test]
fn a_chosen_data_folder_asks_too() {
    let (program, state, folder) = old_folder("app-migrate-choose");
    let choice = use_folder(&state, folder.dir().parent().unwrap()).unwrap();
    assert!(choice.problem.is_none());
    assert_eq!(choice.migration.map(|m| m.files.len()), Some(1));
    drop(program);
}

#[test]
fn migrate_writes_each_date_again_and_tells_its_progress() {
    let (_program, state, folder) = old_folder("app-migrate-run");
    start_information(&state).unwrap();
    let told = RefCell::new(Vec::new());
    let left = migrate(&state, &|done, all| told.borrow_mut().push((done, all))).unwrap();
    assert_eq!(left.files, []);
    assert_eq!(*told.borrow(), [(0, 1)]);
    let text = day_toml(&folder);
    assert!(text.starts_with("schema = \"3.1\"\n"), "{text}");
    assert!(text.contains("shops = [\"Toko Alfa\"]"), "{text}");
    assert_eq!(pending(&state).unwrap(), None);
}

#[test]
fn a_date_that_cannot_be_migrated_stays_and_says_why_while_the_others_go_on() {
    let (_program, state, folder) = old_folder("app-migrate-left");
    let other = DateFolder::new(folder.dir().parent().unwrap(), date(2026, 10, 8));
    fs::create_dir_all(other.dir()).unwrap();
    fs::write(
        other.dir().join("day.toml"),
        "schema = \"3.0\"\nnot toml [\n",
    )
    .unwrap();
    start_information(&state).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!(left.files.len(), 1);
    assert_eq!(left.files[0].file, r"2026-10-08\day.toml");
    assert!(left.files[0].reason.is_some());
    assert!(day_toml(&folder).starts_with("schema = \"3.1\"\n"));
    assert!(
        fs::read_to_string(other.dir().join("day.toml"))
            .unwrap()
            .contains("not toml")
    );
}

#[test]
fn a_date_whose_orders_were_changed_outside_the_program_is_left() {
    let (_program, state, folder) = old_folder("app-migrate-edited");
    let csv = folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    fs::write(&csv, text.replace("Toko Alfa", "Toko Beta")).unwrap();
    start_information(&state).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!(left.files.len(), 1);
    assert!(day_toml(&folder).starts_with("schema = \"3.0\"\n"));
}

#[test]
fn read_only_asks_nothing_and_migrates_nothing() {
    let (_program, state, folder) = old_folder("app-migrate-read-only");
    let before = day_toml(&folder);
    open_read_only(&state).unwrap();
    assert_eq!(pending(&state).unwrap(), None);
    assert!(migrate(&state, &|_, _| ()).is_err());
    assert_eq!(day_toml(&folder), before);
}

#[test]
fn a_data_folder_that_cannot_be_listed_is_told() {
    let (_program, state, folder) = old_folder("app-migrate-gone");
    fs::remove_dir_all(folder.dir().parent().unwrap()).unwrap();
    assert!(pending(&state).is_err());
    assert!(migrate(&state, &|_, _| ()).is_err());
}
