use std::cell::RefCell;
use std::fs;

use jiff::civil::date;
use packing_engine::record::OutputFile;
use packing_engine::workflows::{BUNDLED_CONFIG, PARSER_FILE, load_workflows};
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
        .replace("schema = \"3.2\"", "schema = \"3.0\"")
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
            to: "3.2".into(),
            parser: None,
            files: vec![MigrationFile {
                date: "2026-10-07".into(),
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
    assert!(text.starts_with("schema = \"3.2\"\n"), "{text}");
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
    assert_eq!(left.files[0].date, "2026-10-08");
    assert!(left.files[0].reason.is_some());
    assert!(day_toml(&folder).starts_with("schema = \"3.2\"\n"));
    assert!(
        fs::read_to_string(other.dir().join("day.toml"))
            .unwrap()
            .contains("not toml")
    );
}

#[test]
fn a_date_whose_orders_were_changed_outside_the_program_is_migrated_as_it_is() {
    let (_program, state, folder) = old_folder("app-migrate-edited");
    let csv = folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    fs::write(&csv, text.replace("Toko Alfa", "Toko Beta")).unwrap();
    start_information(&state).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert!(left.files.is_empty());
    assert!(day_toml(&folder).starts_with("schema = \"3.2\"\n"));
    assert!(fs::read_to_string(&csv).unwrap().contains("Toko Beta"));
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

/// The last 1.0 file the program bundled.
const PARSER_1_0: &str = include_str!("../../../../../crates/engine/tests/parser_1_0/alpha15.toml");

/// A data folder with no date and a `parser.toml` of format 1.0, started.
fn old_parser_folder(tag: &str, text: &str) -> (TempDir, AppState, PathBuf) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(PARSER_FILE), text).unwrap();
    let state = AppState::new(program.path().to_path_buf());
    let info = start_information(&state).unwrap();
    assert!(info.problem.is_none(), "{:?}", info.problem);
    (program, state, dir)
}

fn parser_migration(backup: &str) -> ParserMigration {
    ParserMigration {
        schema: "1.0".into(),
        to: "2.0".into(),
        backup: backup.into(),
        reason: None,
    }
}

#[test]
fn a_parser_of_format_1_0_is_named_at_start_and_read_in_memory() {
    let (program, state, dir) = old_parser_folder("app-migrate-parser-ask", PARSER_1_0);
    let info = start_information(&state).unwrap();
    assert_eq!(
        info.migration,
        Some(Migration {
            to: "3.2".into(),
            parser: Some(parser_migration("parser 1.0.toml")),
            files: vec![],
        })
    );
    assert_eq!(
        fs::read_to_string(dir.join(PARSER_FILE)).unwrap(),
        PARSER_1_0
    );
    assert!(!dir.join("parser 1.0.toml").exists());
    let (_, rules) = settings::workflows(program.path()).unwrap();
    assert_eq!(rules.couriers.len(), 10);
    assert!(settings::rules_fault(program.path()).is_none());
    let edit = settings::change_parser(program.path(), |_, _| Err("edited".into()));
    assert!(edit.unwrap_err().contains("is of format 1.0"));
}

#[test]
fn a_parser_of_the_current_format_is_not_named() {
    let (_program, state, folder) = old_folder("app-migrate-parser-new");
    let info = start_information(&state).unwrap();
    assert_eq!(info.migration.unwrap().parser, None);
    fs::remove_dir_all(folder.dir()).unwrap();
    assert_eq!(pending(&state).unwrap(), None);
}

#[test]
fn read_only_names_no_parser_and_migrates_none() {
    let (_program, state, dir) = old_parser_folder("app-migrate-parser-ro", PARSER_1_0);
    open_read_only(&state).unwrap();
    assert_eq!(pending(&state).unwrap(), None);
    assert!(migrate(&state, &|_, _| ()).is_err());
    assert_eq!(
        fs::read_to_string(dir.join(PARSER_FILE)).unwrap(),
        PARSER_1_0
    );
}

#[test]
fn migrate_keeps_the_old_parser_beside_the_new_one() {
    let (_program, state, dir) = old_parser_folder("app-migrate-parser-run", PARSER_1_0);
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!((left.parser, left.files), (None, vec![]));
    assert_eq!(
        fs::read_to_string(dir.join("parser 1.0.toml")).unwrap(),
        PARSER_1_0
    );
    let now = fs::read_to_string(dir.join(PARSER_FILE)).unwrap();
    assert!(now.contains("schema = \"2.0\""));
    assert!(load_workflows(&now, BUNDLED_CONFIG).is_ok());
    assert!(!dir.join("parser.toml.partial").exists());
    assert_eq!(pending(&state).unwrap(), None);
}

#[test]
fn a_backup_never_replaces_a_file_that_is_there() {
    let (_program, state, dir) = old_parser_folder("app-migrate-parser-twice", PARSER_1_0);
    fs::write(dir.join("parser 1.0.toml"), "the owner's own").unwrap();
    let ask = pending(&state).unwrap().unwrap();
    assert_eq!(ask.parser, Some(parser_migration("parser 1.0 (2).toml")));
    migrate(&state, &|_, _| ()).unwrap();
    assert_eq!(
        fs::read_to_string(dir.join("parser 1.0.toml")).unwrap(),
        "the owner's own"
    );
    assert_eq!(
        fs::read_to_string(dir.join("parser 1.0 (2).toml")).unwrap(),
        PARSER_1_0
    );
}

#[test]
fn a_parser_that_cannot_be_converted_is_left_as_it_is_and_the_dates_go_on() {
    let (_program, state, folder) = old_folder("app-migrate-parser-bad");
    let dir = folder.dir().parent().unwrap().to_path_buf();
    start_information(&state).unwrap();
    let bad = "schema = \"1.0\"\n[[couriers]]\ncode = \"kurir\"\nname = \"Kurir\"\n\
        [[courier_classifier]]\ncourier_code = \"kurir\"\ntracking_id = '(open'\n";
    fs::write(dir.join(PARSER_FILE), bad).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    let parser = left.parser.unwrap();
    assert!(parser.reason.unwrap().contains("is not a regex"));
    assert_eq!(left.files, []);
    assert_eq!(fs::read_to_string(dir.join(PARSER_FILE)).unwrap(), bad);
    assert!(!dir.join("parser 1.0.toml").exists());
    assert!(day_toml(&folder).starts_with("schema = \"3.2\"\n"));
}

#[test]
fn a_parser_that_cannot_be_converted_is_shown_as_a_rules_fault() {
    let (program, state, dir) = old_parser_folder("app-migrate-parser-fault", PARSER_1_0);
    let bad = PARSER_1_0.replace(r"'TG\d{10}'", "'(open'");
    fs::write(dir.join(PARSER_FILE), &bad).unwrap();
    drop(state);
    let fault = settings::rules_fault(program.path()).unwrap();
    assert_eq!(fault.file, PARSER_FILE);
    assert!(
        fault
            .reason
            .starts_with("parser.toml 1.0 could not be migrated: "),
        "{}",
        fault.reason
    );
    assert!(fault.text.contains("(open"), "{}", fault.text);
    assert!(fault.line > 0);
}
