//! Two copies of the app on one data folder: what one writes, the other's look finds and reads
//! again; a write waits for the other copy's and decides on the date's files as they are on disk; a date
//! viewed while the other copy writes is opened again after; a date the other copy made is listed.

use std::thread;
use std::time::Duration;

use jiff::civil::Date;
use packing_engine::ids::BatchId;
use packing_engine::record::OutputFile;
use packing_store::DataLock;
use testkit::{TempDir, batch};

use super::*;
use crate::commands::day::{GroupMark, Mark, mark, overview};
use crate::commands::panel::panel;
use crate::commands::start::{start_information, use_folder};
use crate::testing;

const DAY: &str = "2026-10-07";

/// Two copies of one program folder, the second started while the first runs, each showing
/// `DAY` and having looked once.
fn two_copies(tag: &str) -> (TempDir, AppState, AppState) {
    let program = TempDir::new(tag);
    let first = AppState::new(program.path().to_path_buf());
    start_information(&first).unwrap();
    use_folder(&first, &program.path().join("data")).unwrap();
    let second = AppState::new(program.path().to_path_buf());
    start_information(&second).expect("the second copy opens the folder the first uses");
    for state in [&first, &second] {
        panel(state, &[DAY[..7].to_string()]).unwrap();
        overview(state, DAY).unwrap();
        look(state).unwrap();
    }
    (program, first, second)
}

fn look(state: &AppState) -> Result<DataChanges, String> {
    changes(state, DAY.parse().unwrap())
}

fn save_batch(state: &AppState) {
    let date: Date = DAY.parse().unwrap();
    state
        .write_day(date, |open| {
            let pdf = |file: &str, group: &str| OutputFile {
                file: file.into(),
                group: Some(group.into()),
            };
            let outputs = vec![
                pdf("1-A Sepatu x2.pdf", "A"),
                pdf("1-Z Lainnya x1.pdf", "Z"),
            ];
            testing::commit(&mut open.files, batch(1, outputs)).map_err(|error| error.to_string())
        })
        .unwrap();
}

fn printed(state: &AppState) -> Result<(), String> {
    mark(
        state,
        DAY,
        GroupMark {
            batch: BatchId::new(1),
            group: "A",
            mark: Mark::Printed,
        },
        true,
    )
    .map(drop)
}

fn batches(state: &AppState) -> usize {
    let shown = serde_json::to_value(overview(state, DAY).unwrap()).unwrap();
    shown["batches"].as_array().unwrap().len()
}

#[test]
fn what_one_copy_writes_the_other_finds_and_writes_after() {
    let (_program, first, second) = two_copies("app-changes-batch");
    assert_eq!(look(&second).unwrap(), DataChanges::default());

    save_batch(&first);
    let found = DataChanges {
        day: true,
        panel: true,
    };
    assert_eq!(look(&second).unwrap(), found);
    assert_eq!(batches(&second), 1);
    assert_eq!(
        look(&second).unwrap(),
        DataChanges::default(),
        "read again, the date is current"
    );

    printed(&second).expect("the second copy's write follows the first's batch");
    assert!(look(&first).unwrap().day, "and the first finds it");
}

#[test]
fn a_write_waits_for_the_other_copy_and_a_date_viewed_meanwhile_opens_again() {
    let (program, first, second) = two_copies("app-changes-held");
    save_batch(&first);
    let held = DataLock::acquire(&program.path().join("data")).unwrap();
    assert_eq!(batches(&second), 1, "viewed while the other copy writes");
    assert!(look(&second).unwrap().day, "viewed only, so read again");

    let release = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        drop(held);
    });
    printed(&second).expect("the write waits for the lock");
    release.join().unwrap();
    batches(&second);
    assert!(
        !look(&second).unwrap().day,
        "opened again once the write ended"
    );
}

#[test]
fn a_date_another_copy_made_is_listed() {
    let (program, _first, second) = two_copies("app-changes-dates");
    std::fs::create_dir_all(program.path().join("data").join("2026-10-06")).unwrap();
    assert_eq!(
        look(&second).unwrap(),
        DataChanges {
            day: false,
            panel: true,
        }
    );
    assert_eq!(look(&second).unwrap(), DataChanges::default());
}

#[test]
fn a_date_shown_while_an_output_of_another_was_opened_is_read_again_once() {
    let (_program, first, second) = two_copies("app-changes-other-date");
    overview(&second, "2026-10-06").unwrap();
    save_batch(&first);
    assert!(
        look(&second).unwrap().day,
        "the date shown may have changed"
    );
    assert_eq!(batches(&second), 1);
    assert!(!look(&second).unwrap().day, "and is followed again");
}
