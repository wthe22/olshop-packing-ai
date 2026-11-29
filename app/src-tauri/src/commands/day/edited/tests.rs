use std::fs;

use jiff::civil::date;
use packing_engine::ids::BatchId;
use packing_engine::record::OutputFile;
use packing_store::{DateFolder, ORDER_CONTENTS_TOML, ORDERS_CSV};
use serde_json::{Value, json};
use testkit::TempDir;

use super::*;
use crate::commands::day::{Mark, mark, overview};
use crate::commands::start::use_folder;
use crate::{DATE_READ_ONLY, settings, testing};

const DAY: &str = "2026-10-07";

/// A data folder with one batch saved on `DAY`.
fn saved_folder(tag: &str) -> (TempDir, AppState, DateFolder) {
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
    let state = AppState::new(program.path().to_path_buf());
    use_folder(&state, &dir).unwrap();
    (program, state, folder)
}

fn shown(state: &AppState) -> Value {
    serde_json::to_value(overview(state, DAY).unwrap()).unwrap()["files"].clone()
}

fn printed(state: &AppState) -> Result<(), String> {
    mark(state, DAY, (BatchId::new(1), "A"), Mark::Printed, true)
}

/// `orders.csv` with Toko Alfa renamed in every cell, as a spreadsheet would save it.
fn rename_shop(folder: &DateFolder) {
    let csv = folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    assert!(text.contains("Toko Alfa"));
    fs::write(
        &csv,
        text.replace("Toko Alfa", "Toko Beta").replace('\n', "\r\n"),
    )
    .unwrap();
}

#[test]
fn a_changed_file_is_named_and_accept_takes_it_until_the_next_write() {
    let (_program, state, folder) = saved_folder("app-files-accept");
    assert_eq!(shown(&state), json!({ "files": [], "read_only": false }));
    rename_shop(&folder);
    assert_eq!(
        shown(&state),
        json!({ "files": [{ "file": ORDERS_CSV, "missing": false }], "read_only": false })
    );
    assert!(
        printed(&state).is_err(),
        "a changed file is not written over"
    );
    accept(&state, DAY).unwrap();
    assert_eq!(shown(&state)["files"], json!([]));
    printed(&state).unwrap();
    let text = fs::read_to_string(folder.dir().join(ORDERS_CSV)).unwrap();
    assert!(text.contains("Toko Beta") && !text.contains('\r'), "{text}");
}

#[test]
fn a_missing_file_cannot_be_accepted_and_read_only_refuses_every_write() {
    let (_program, state, folder) = saved_folder("app-files-read-only");
    fs::remove_file(folder.dir().join(ORDER_CONTENTS_TOML)).unwrap();
    assert_eq!(
        shown(&state)["files"],
        json!([{ "file": ORDER_CONTENTS_TOML, "missing": true }])
    );
    let refused = accept(&state, DAY).unwrap_err();
    assert!(refused.contains("is missing"), "{refused}");
    read_only(&state, DAY).unwrap();
    assert_eq!(shown(&state)["read_only"], true);
    assert_eq!(printed(&state), Err(DATE_READ_ONLY.to_string()));
    assert!(!folder.dir().join(ORDER_CONTENTS_TOML).exists());
}

#[test]
fn a_change_that_disagrees_with_day_toml_is_not_accepted() {
    let (_program, state, folder) = saved_folder("app-files-disagree");
    let csv = folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    let last = text.lines().last().unwrap().to_string();
    fs::write(&csv, format!("{text}{}\n", last.replacen("1,", "9,", 1))).unwrap();
    let refused = accept(&state, DAY).unwrap_err();
    assert!(
        refused.contains("does not agree with day.toml"),
        "{refused}"
    );
    assert!(
        !state
            .with_data(|data| Ok(data.is_accepted(date(2026, 10, 7))))
            .unwrap()
    );
}

#[test]
fn a_file_changed_again_after_accept_is_asked_about_again() {
    let (_program, state, folder) = saved_folder("app-files-again");
    rename_shop(&folder);
    accept(&state, DAY).unwrap();
    assert_eq!(shown(&state)["files"], json!([]));
    let csv = folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    fs::write(&csv, text.replace("Toko Beta", "Toko Gamma")).unwrap();
    assert_eq!(
        shown(&state)["files"],
        json!([{ "file": ORDERS_CSV, "missing": false }])
    );
    assert!(printed(&state).is_err(), "the new change was not accepted");
}
