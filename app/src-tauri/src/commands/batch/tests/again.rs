//! A batch read again: the files with problems are read first, and the read they make with the
//! earlier read's pages of the others is shown before the others are read; a value given for the
//! batch follows its file, whatever the list's order.

use std::cell::RefCell;
use std::path::PathBuf;

use serde_json::{Value, json};
use testkit::testdata;

use super::super::questions::give_tracking_id;
use super::super::read::{Reading, read_into_draft};
use super::super::views::ReadResult;
use super::{date, skipped, started};

fn read_files(
    state: &crate::AppState,
    paths: Vec<PathBuf>,
    first: Vec<PathBuf>,
) -> Vec<ReadResult> {
    let early = RefCell::new(Vec::new());
    let reading = Reading {
        paths,
        first,
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let read = read_into_draft(state, reading, |_| {}, &|result| {
        early.borrow_mut().push(result)
    })
    .expect("no page stops a read");
    let mut reads = early.into_inner();
    reads.push(read);
    reads
}

/// The orders still asked a tracking ID.
fn no_tracking_id(read: &ReadResult) -> Value {
    let questions = serde_json::to_value(&read.questions).unwrap();
    let ids = (questions["tracking_ids"].as_array().unwrap().iter())
        .map(|question| question["order_id"].clone())
        .collect();
    Value::Array(ids)
}

#[test]
fn a_read_again_reads_the_files_with_problems_first_and_keeps_what_was_given() {
    let Some((_program, state, _guard)) = started("app-again") else {
        return skipped();
    };
    let plain = testdata("labels-plain.pdf");
    let problems = testdata("labels-problems.pdf");
    let first = read_files(&state, vec![plain.clone(), problems.clone()], Vec::new());
    assert_eq!(first.len(), 1, "a first read has nothing to show early");
    assert_eq!(
        no_tracking_id(&first[0]),
        json!(["580000000000000803", "580000000000000804"])
    );

    give_tracking_id(&state, "580000000000000804", "ZZ0000000804").unwrap();
    let again = read_files(
        &state,
        vec![plain.clone(), problems.clone()],
        vec![problems.clone()],
    );
    assert_eq!(again.len(), 2, "the early read, then the whole");
    for read in &again {
        assert_eq!(read.inputs.len(), 2, "the early read holds every file");
        assert_eq!(
            no_tracking_id(read),
            json!(["580000000000000803"]),
            "the value typed is kept"
        );
    }
    assert_eq!(again[0].orders, again[1].orders);

    let swapped = read_files(&state, vec![problems.clone(), plain.clone()], Vec::new());
    assert_eq!(
        no_tracking_id(&swapped[0]),
        json!(["580000000000000803"]),
        "the value follows its file"
    );
    read_files(&state, vec![plain.clone()], Vec::new());
    let back = read_files(&state, vec![plain, problems], Vec::new());
    assert_eq!(
        no_tracking_id(&back[0]),
        json!(["580000000000000803", "580000000000000804"]),
        "a file taken off took its values"
    );
}
