use std::cell::RefCell;
use std::fs;

use jiff::civil::date;
use packing_engine::workflows::{
    APP_TOML, BUNDLED_CONFIG, CONFIG_FILE, PARSER_FILE, load_workflows,
};
use packing_store::{DateFolder, LABEL_PAGES_CSV, ORDERS_CSV};
use testkit::TempDir;

use super::*;
use crate::commands::archive::days;
use crate::commands::read_only::open_read_only;
use crate::commands::start::{start_information, use_folder};
use crate::settings;

/// A data folder with one batch saved on 2026-10-07 by 3.2, its input not there.
fn old_folder(tag: &str) -> (TempDir, AppState, DateFolder) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    let folder = DateFolder::new(&dir, date(2026, 10, 7));
    testkit::written_by_3_2(folder.dir());
    let state = AppState::new(program.path().to_path_buf());
    (program, state, folder)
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
            to: "4.1".into(),
            parser: None,
            config: None,
            files: vec![MigrationFile {
                date: "2026-10-07".into(),
                schema: "3.2".into(),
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
    assert!(text.starts_with("schema = \"4.1\"\n"), "{text}");
    assert!(!folder.dir().join(ORDERS_CSV).exists());
    let pages = fs::read_to_string(folder.dir().join(LABEL_PAGES_CSV)).unwrap();
    assert!(pages.contains("Toko Alfa"), "{pages}");
    assert_eq!(pending(&state).unwrap(), None);
}

#[test]
fn a_date_that_cannot_be_migrated_stays_and_says_why_while_the_others_go_on() {
    let (_program, state, folder) = old_folder("app-migrate-left");
    let other = DateFolder::new(folder.dir().parent().unwrap(), date(2026, 10, 8));
    fs::create_dir_all(other.dir()).unwrap();
    fs::write(
        other.dir().join("day.toml"),
        "schema = \"3.2\"\nnot toml [\n",
    )
    .unwrap();
    start_information(&state).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!(left.files.len(), 1);
    assert_eq!(left.files[0].date, "2026-10-08");
    assert!(left.files[0].reason.is_some());
    assert!(day_toml(&folder).starts_with("schema = \"4.1\"\n"));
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
    assert!(day_toml(&folder).starts_with("schema = \"4.1\"\n"));
    let pages = fs::read_to_string(folder.dir().join(LABEL_PAGES_CSV)).unwrap();
    assert!(pages.contains("Toko Beta") && !pages.contains("Toko Alfa"));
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
const PARSER_1_0: &str =
    include_str!("../../../../../crates/engine/tests/engine/parser_1_0/alpha15.toml");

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

fn parser_migration(backup: &str) -> RulesMigration {
    RulesMigration {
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
            to: "4.1".into(),
            parser: Some(parser_migration("parser 1.0.toml")),
            config: None,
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
    assert!(!dir.join("parser.toml.tmp").exists());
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
    assert!(parser.reason.unwrap().contains("is not a valid regex"));
    assert_eq!(left.files, []);
    assert_eq!(fs::read_to_string(dir.join(PARSER_FILE)).unwrap(), bad);
    assert!(!dir.join("parser 1.0.toml").exists());
    assert!(day_toml(&folder).starts_with("schema = \"4.1\"\n"));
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

/// The last 1.0 `config.toml`: an account, a rule with its label order and one without.
const CONFIG_1_0: &str = "schema = \"1.0\"\n\n[[accounts]]\nname = \"Toko Alfa\"\nshops = [\"Toko Alfa\"]\n\n\
    # Sepatu first.\n[[label_sort_rules]]\nname = \"harian\"\nlabel_order = [\"name asc\"]\n\n\
    [[label_sort_rules.label_groups]]\ncode = \"A\"\nname = \"Sepatu\"\nfilter = 'name contains \"sepatu\"'\n\n\
    [[label_sort_rules.label_groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n\n\
    [[label_sort_rules]]\nname = \"lama\"\n\n\
    [[label_sort_rules.label_groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n";

#[test]
fn a_config_of_format_1_0_is_read_in_memory_named_at_start_and_migrated_beside_its_backup() {
    let (program, state, folder) = old_folder("app-migrate-config");
    let dir = folder.dir().parent().unwrap().to_path_buf();
    fs::write(dir.join(CONFIG_FILE), CONFIG_1_0).unwrap();
    let info = start_information(&state).unwrap();
    assert_eq!(
        info.migration.unwrap().config,
        Some(RulesMigration {
            schema: "1.0".into(),
            to: "3.0".into(),
            backup: "config 1.0.toml".into(),
            reason: None,
        })
    );
    let (_, rules) = settings::workflows(program.path()).unwrap();
    let names: Vec<&str> = rules
        .sort_rules
        .iter()
        .map(|rule| rule.name.as_str())
        .collect();
    assert_eq!(names, ["harian", "lama"], "read in memory");
    assert!(settings::rules_fault(program.path()).is_none());
    let edit = settings::change_accounts(program.path(), |_| Ok(()));
    assert!(edit.unwrap_err().contains("config.toml is of format 1.0"));

    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!((left.config, left.files), (None, vec![]));
    assert_eq!(
        fs::read_to_string(dir.join("config 1.0.toml")).unwrap(),
        CONFIG_1_0
    );
    let now = fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
    assert!(
        now.starts_with("schema = \"3.0\"\nsort_rule_syntax = 2\n"),
        "{now}"
    );
    assert!(now.contains("# Sepatu first.\n[[sort_rules]]"), "{now}");
    assert!(!now.contains("label_"), "{now}");
    let (_, after) = settings::workflows(program.path()).unwrap();
    let orders = |rules: &packing_engine::workflows::Workflows| -> Vec<Vec<String>> {
        (rules.sort_rules.iter())
            .map(|rule| rule.label_order.texts())
            .collect()
    };
    assert_eq!(
        orders(&after),
        orders(&rules),
        "the same orders, the legacy one written in"
    );
    assert_eq!(pending(&state).unwrap(), None);
}

/// A 2.0 `config.toml` and a date of 4.0, as v0.12 left them: the orders of a filter and the label order
/// stay, in the words of today.
#[test]
fn a_config_of_2_0_and_a_date_of_4_0_are_migrated_with_their_rules() {
    let (program, state, folder) = old_folder("app-migrate-words");
    let dir = folder.dir().parent().unwrap().to_path_buf();
    start_information(&state).unwrap();
    migrate(&state, &|_, _| ()).unwrap();
    let now = day_toml(&folder);
    let rule = "filter = 'items.any(name.contains(\"sepatu\"))'";
    assert!(now.contains(rule), "{now}");
    let older = now
        .replace(
            "schema = \"4.1\"\nsort_rule_syntax = 2\n",
            "schema = \"4.0\"\n",
        )
        .replace(rule, "filter = 'name contains \"sepatu\"'");
    fs::write(folder.dir().join("day.toml"), older).unwrap();
    fs::rename(
        folder.dir().join(LABEL_PAGES_CSV),
        folder.dir().join("pages.csv"),
    )
    .unwrap();
    let config = "schema = \"2.0\"\n\n[[sort_rules]]\nname = \"harian\"\norder_by = [\"variation asc\"]\n\n\
        [[sort_rules.groups]]\ncode = \"A\"\nname = \"Sepatu\"\nfilter = 'not variation is_empty and courier is_empty'\n\n\
        [[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n";
    fs::write(dir.join(CONFIG_FILE), config).unwrap();

    let asked = pending(&state).unwrap().unwrap();
    assert_eq!(asked.files[0].schema, "4.0");
    let rules = asked.config.unwrap();
    assert_eq!(
        (
            rules.schema.as_str(),
            rules.to.as_str(),
            rules.backup.as_str()
        ),
        ("2.0", "3.0", "config 2.0.toml")
    );
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!((left.config, left.files), (None, vec![]));
    assert!(day_toml(&folder).contains(rule));
    assert!(!folder.dir().join("pages.csv").exists());
    let kept = fs::read_to_string(dir.join("config 2.0.toml")).unwrap();
    assert_eq!(kept, config);
    let (_, workflows) = settings::workflows(program.path()).unwrap();
    let harian = workflows.sort_rule("harian").unwrap();
    assert_eq!(harian.label_order.texts(), ["variant asc"]);
    let text = fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
    assert!(
        text.contains("filter = 'not items.any(variant == \"\") and courier == \"\"'"),
        "{text}"
    );
}

/// `CONFIG_1_0` with *Delete output PDFs* on, in a data folder started.
fn deleting_folder(tag: &str) -> (TempDir, AppState, PathBuf) {
    let (program, state, folder) = old_folder(tag);
    let dir = folder.dir().parent().unwrap().to_path_buf();
    let on = CONFIG_1_0.replace(
        "schema = \"1.0\"\n",
        "schema = \"1.0\"\ndelete_output_pdfs_after_days = 31\n",
    );
    fs::write(dir.join(CONFIG_FILE), on).unwrap();
    start_information(&state).unwrap();
    (program, state, dir)
}

#[test]
fn the_number_of_days_moves_from_a_1_0_config_into_app_toml() {
    let (_program, state, dir) = deleting_folder("app-migrate-days");
    assert_eq!(days(&state).unwrap(), Some(31), "read in memory");
    // A number the file got from a migration that stopped before config.toml was written.
    fs::write(
        dir.join(APP_TOML),
        "schema = \"1.0\"\ndelete_output_pdfs_after_days = 31\n\n[[reminders]]\norder_id = \"580000000000000001\"\nnotes = \"\"\n",
    )
    .unwrap();
    let before = fs::read_to_string(dir.join(APP_TOML)).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert_eq!(left.config, None);
    let config = fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
    assert!(!config.contains("delete_output_pdfs"), "{config}");
    assert_eq!(fs::read_to_string(dir.join(APP_TOML)).unwrap(), before);
    assert_eq!(days(&state).unwrap(), Some(31));
}

#[test]
fn a_config_whose_number_cannot_be_kept_first_is_not_migrated() {
    let (_program, state, dir) = deleting_folder("app-migrate-days-newer");
    let newer = "schema = \"2.0\"\n";
    fs::write(dir.join(APP_TOML), newer).unwrap();
    let left = migrate(&state, &|_, _| ()).unwrap();
    let reason = left.config.unwrap().reason.unwrap();
    assert!(
        reason.contains("app.toml was saved by a newer version"),
        "{reason}"
    );
    let config = fs::read_to_string(dir.join(CONFIG_FILE)).unwrap();
    assert!(config.starts_with("schema = \"1.0\""), "{config}");
    assert!(!dir.join("config 1.0.toml").exists());
    assert_eq!(fs::read_to_string(dir.join(APP_TOML)).unwrap(), newer);
}

#[test]
fn a_config_without_the_number_writes_no_app_toml() {
    let (_program, state, folder) = old_folder("app-migrate-days-off");
    let dir = folder.dir().parent().unwrap().to_path_buf();
    fs::write(dir.join(CONFIG_FILE), CONFIG_1_0).unwrap();
    start_information(&state).unwrap();
    assert_eq!(migrate(&state, &|_, _| ()).unwrap().config, None);
    assert!(!dir.join(APP_TOML).exists());
    assert_eq!(days(&state).unwrap(), None);
}

#[test]
fn a_config_that_cannot_be_converted_is_left_as_it_is_with_why() {
    let (program, state, folder) = old_folder("app-migrate-config-bad");
    let dir = folder.dir().parent().unwrap().to_path_buf();
    start_information(&state).unwrap();
    let bad = CONFIG_1_0.replace(
        "name contains",
        "courier equals \"nobody\" and name contains",
    );
    fs::write(dir.join(CONFIG_FILE), &bad).unwrap();
    let fault = settings::rules_fault(program.path()).unwrap();
    assert_eq!(fault.file, CONFIG_FILE);
    assert!(
        (fault.reason).starts_with("config.toml 1.0 could not be migrated: "),
        "{}",
        fault.reason
    );
    let left = migrate(&state, &|_, _| ()).unwrap();
    assert!(left.config.unwrap().reason.unwrap().contains("nobody"));
    assert_eq!(fs::read_to_string(dir.join(CONFIG_FILE)).unwrap(), bad);
    assert!(!dir.join("config 1.0.toml").exists());
    assert!(
        day_toml(&folder).starts_with("schema = \"4.1\"\n"),
        "the dates go on"
    );
}
