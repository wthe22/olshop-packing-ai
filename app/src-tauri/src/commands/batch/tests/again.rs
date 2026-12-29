//! A batch read again: the files with problems are read first, and the read they make with the
//! earlier read's pages of the others is shown before the others are read; a value given for the
//! batch follows its file, whatever the list's order. × on a file of the read takes it out of the
//! batch with what was given on its pages and the copies picked in it, reading nothing again.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use serde_json::{Value, json};
use testkit::testdata;

use super::super::picked;
use super::super::questions::give_tracking_id;
use super::super::read::{Reading, read_into_draft};
use super::super::repeats::Pick;
use super::super::take_off::take_off;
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

#[test]
fn a_file_taken_off_takes_its_pages_and_the_values_given_on_them_out_of_the_batch() {
    let Some((_program, state, _guard)) = started("app-take-off") else {
        return skipped();
    };
    let plain = testdata("labels-plain.pdf");
    let problems = testdata("labels-problems.pdf");
    read_files(&state, vec![plain.clone(), problems.clone()], Vec::new());
    give_tracking_id(&state, "580000000000000804", "ZZ0000000804").unwrap();
    let left = take_off(&state, &plain).unwrap();
    assert_eq!(left.inputs.len(), 1);
    assert_eq!(
        no_tracking_id(&left),
        json!(["580000000000000803"]),
        "the value given in the file left moves with it"
    );
    let inputs = |open: &mut crate::OpenDraft| {
        let given = open.draft.given.tracking_ids.keys().map(|at| at.input);
        let pages = open.draft.pages.iter().map(|(input, _, _)| *input);
        Ok((given.collect::<Vec<_>>(), pages.max()))
    };
    assert_eq!(state.with_draft(inputs).unwrap(), (vec![0], Some(0)));

    read_files(&state, vec![problems.clone(), plain.clone()], Vec::new());
    let left = take_off(&state, &problems).unwrap();
    assert_eq!(no_tracking_id(&left), json!([]));
    assert_eq!(
        state.with_draft(inputs).unwrap(),
        (Vec::new(), Some(0)),
        "the file's value went with it"
    );
}

/// The repeated orders, each with the file of each copy and of the copy kept, and whether it was
/// picked.
fn repeats(read: &ReadResult) -> Vec<(String, Vec<Value>, Value, Value)> {
    let read = serde_json::to_value(read).unwrap();
    let orders = read["repeats"].as_array().unwrap().iter();
    orders
        .map(|order| {
            let copies = order["copies"].as_array().unwrap();
            let kept = (copies.iter())
                .find(|copy| copy["copy"] == order["kept"])
                .map_or(Value::Null, |copy| copy["file"].clone());
            let files = copies.iter().map(|copy| copy["file"].clone()).collect();
            let id = order["order_id"].as_str().unwrap().to_string();
            (id, files, kept, order["picked"].clone())
        })
        .collect()
}

#[test]
fn a_copy_picked_stays_until_its_file_is_taken_off_and_the_copy_kept_moves_on() {
    let Some((_program, state, _guard)) = started("app-take-off-copies") else {
        return skipped();
    };
    let one = testdata("labels-repeat-1.pdf");
    let two = testdata("labels-repeat-2.pdf");
    let changed = testdata("labels-changed.pdf");
    let paths = vec![one.clone(), two.clone(), changed.clone()];
    read_files(&state, paths.clone(), Vec::new());
    let left = take_off(&state, &one).unwrap();
    assert_eq!(
        repeats(&left),
        [(
            "580000000000000103".to_string(),
            vec![json!(1), json!(2)],
            json!(1),
            json!(false)
        )],
        "the copy kept moves to the next file; an order only in the file goes with it"
    );

    let copy = |read: &ReadResult| {
        let read = serde_json::to_value(read).unwrap();
        let order = (read["repeats"].as_array().unwrap().iter())
            .find(|order| order["order_id"] == "580000000000000103")
            .unwrap()
            .clone();
        order["copies"][2]["copy"].clone()
    };
    let read = read_files(&state, paths, Vec::new());
    let pick: Pick = serde_json::from_value(
        json!({ "order_id": "580000000000000103", "copy": copy(read.last().unwrap()) }),
    )
    .unwrap();
    picked(&state, &pick).unwrap();
    let left = take_off(&state, &two).unwrap();
    let order = |read: &ReadResult| {
        repeats(read)
            .into_iter()
            .find(|(id, _, _, _)| id == "580000000000000103")
    };
    assert_eq!(
        order(&left),
        Some((
            "580000000000000103".to_string(),
            vec![json!(1), json!(2)],
            json!(2),
            json!(true)
        )),
        "the copy picked stays picked, its file now the second"
    );
    let left = take_off(&state, &changed).unwrap();
    assert_eq!(order(&left), None, "one copy left: no more a repeat");
    let picks = |open: &mut crate::OpenDraft| Ok(open.draft.choices.by_hand.len());
    assert_eq!(
        state.with_draft(picks).unwrap(),
        0,
        "the pick went with its file"
    );
}

#[test]
fn another_date_opens_while_a_read_runs_and_a_batch_let_go_meanwhile_stays_gone() {
    let Some((_program, state, _guard)) = started("app-read-let-go") else {
        return skipped();
    };
    let paths = ["labels-plain.pdf", "labels-problems.pdf"]
        .map(testdata)
        .to_vec();
    read_files(&state, paths.clone(), Vec::new());
    let reading = Reading {
        first: vec![paths[1].clone()],
        paths,
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let opened = Cell::new(false);
    let read = read_into_draft(&state, reading, |_| {}, &|_| {
        let other = date().tomorrow().unwrap();
        let day = state.try_with_data(|data| data.open_day(other).map(|_| ()));
        opened.set(day.unwrap().is_some());
        state.clear_draft();
    });
    assert!(opened.get(), "the read holds the data folder");
    assert!(read.is_err());
    assert!(
        state.with_draft(|_| Ok(())).is_err(),
        "the discarded batch came back"
    );
}
