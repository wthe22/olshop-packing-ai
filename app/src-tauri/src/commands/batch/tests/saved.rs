//! Orders saved before, read from the repeat fixture: an order a batch of the date saved, named
//! with its batch when it prints the same, waiting for the owner when its label changed; and
//! **Check**, which finds the batch's orders saved on the 7 dates before, and the Day screen's, which
//! finds the date's.

use jiff::ToSpan;
use jiff::civil::Date;
use serde_json::{Value, json};
use testkit::testdata;

use super::super::earlier::{checked, day_checked};
use super::super::picked;
use super::super::read::{Reading, read_into_draft};
use super::super::repeats::Pick;
use super::super::take_off::take_off;
use super::search::{ALL, find};
use super::{date, day, save, skipped, started};

fn read_files(state: &crate::AppState, names: &[&str], date: Date) -> Result<Value, String> {
    let reading = Reading {
        paths: names.iter().map(|name| testdata(name)).collect(),
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date,
    };
    let read = read_into_draft(state, reading, |_| {}, &|_| {}).map_err(|stop| stop.message)?;
    Ok(serde_json::to_value(read).unwrap())
}

/// A fixture as the window is told of an input PDF.
fn input(name: &str) -> Value {
    json!({ "path": testdata(name).display().to_string(), "name": name })
}

fn pick(order: &str, copy: Value) -> Pick {
    serde_json::from_value(json!({ "order_id": order, "copy": copy })).unwrap()
}

#[test]
fn an_order_saved_today_is_named_when_it_prints_the_same_and_waits_when_its_label_changed() {
    let Some((program, state, _guard)) = started("app-saved-today") else {
        return skipped();
    };
    read_files(&state, &["labels-repeat-1.pdf"], date()).unwrap();
    save(&state);

    let again = read_files(&state, &["labels-repeat-2.pdf"], date()).unwrap();
    assert_eq!(
        again["saved_today"],
        json!([{ "order_id": "580000000000000103", "batch": 1 }]),
        "the same label: left out, named with its batch"
    );
    assert_eq!(again["repeats"], json!([]));

    let changed = read_files(&state, &["labels-changed.pdf"], date()).unwrap();
    assert_eq!(changed["orders"], 0, "nothing kept until the owner picks");
    assert_eq!(changed["saved_today"], json!([]));
    let order = &changed["repeats"][0];
    assert_eq!(
        (
            &order["order_id"],
            &order["difference"],
            &order["kept"],
            &order["picked"]
        ),
        (
            &json!("580000000000000103"),
            &json!("tracking_id"),
            &Value::Null,
            &json!(false)
        )
    );
    assert_eq!(
        order["saved"],
        json!({ "batch": 1, "courier": null, "tracking_id": "000000000203" })
    );
    assert!(
        picked(&state, &pick("580000000000000103", Value::Null)).is_err(),
        "keeping batch 1's leaves the batch empty"
    );
    let chosen = picked(&state, &pick("580000000000000103", json!(0))).unwrap();
    assert_eq!(serde_json::to_value(chosen).unwrap()["orders"], 1);
    save(&state);
    let shown = day(&state);
    let orders: Vec<&Value> = shown["batches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|batch| &batch["orders"])
        .collect();
    assert_eq!(
        orders,
        [&json!(1), &json!(3)],
        "saved again in batch 2, shown first"
    );

    state.summaries().reset(program.path().join("data"));
    let found = find(&state, ALL, None).unwrap();
    let jok: Vec<(&Value, &Value)> = found["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["order_id"] == "580000000000000103")
        .map(|row| (&row["batch"], &row["saved_again"]))
        .collect();
    assert_eq!(
        jok,
        [(&json!(1), &json!(2)), (&json!(2), &Value::Null)],
        "both copies shown, batch 1's marked"
    );
    assert_eq!(found["orders"], 4);
}

#[test]
fn check_finds_the_orders_saved_on_the_seven_dates_before_with_whether_the_label_is_the_same() {
    let Some((_program, state, _guard)) = started("app-earlier") else {
        return skipped();
    };
    let three_before = date().saturating_sub(3.days());
    let nine_before = date().saturating_sub(9.days());
    for at in [nine_before, three_before] {
        read_files(&state, &["labels-repeat-1.pdf"], at).unwrap();
        save(&state);
    }
    let now = read_files(
        &state,
        &["labels-changed.pdf", "labels-repeat-2.pdf"],
        date(),
    )
    .unwrap();
    assert_eq!(now["earlier"], Value::Null, "not checked yet");

    let found = serde_json::to_value(checked(&state).unwrap()).unwrap();
    assert_eq!(
        found["earlier"],
        json!([{
            "order_id": "580000000000000103",
            "day": three_before.to_string(),
            "batch": 1,
            "difference": "tracking_id",
            "file": input("labels-changed.pdf"),
            "page_start": 1,
            "page_end": 1,
        }]),
        "the copy kept, file 1's, differs; nine days before is not read; 104 was never saved"
    );
    let again = picked(&state, &pick("580000000000000103", json!(1))).unwrap();
    let again = &serde_json::to_value(again).unwrap()["earlier"][0];
    assert_eq!(
        (&again["file"], &again["difference"]),
        (&input("labels-repeat-2.pdf"), &Value::Null),
        "the result stays with the open batch and names the copy picked, which prints the same"
    );

    save(&state);
    let saved = serde_json::to_value(day_checked(&state, &date().to_string()).unwrap()).unwrap();
    assert_eq!(
        saved,
        json!([{
            "order_id": "580000000000000103",
            "day": three_before.to_string(),
            "batch": 1,
            "difference": null,
            "file": { "path": saved[0]["file"]["path"], "name": "labels-repeat-2.pdf" },
            "page_start": 1,
            "page_end": 1,
        }]),
        "once saved, the Day screen's Check finds it too; the copy picked, file 2's, prints the same"
    );
    let stored = saved[0]["file"]["path"].as_str().unwrap();
    assert!(std::path::Path::new(stored).is_file(), "{stored}");
    let between = serde_json::to_value(day_checked(&state, &three_before.to_string()).unwrap());
    let between = between.unwrap();
    assert_eq!(
        between.as_array().unwrap().len(),
        3,
        "the same file, 6 dates before"
    );
    assert!(
        between
            .as_array()
            .unwrap()
            .iter()
            .all(|found| found["day"] == nine_before.to_string() && found["difference"].is_null())
    );
    let first = day_checked(&state, &nine_before.to_string()).unwrap();
    assert!(first.is_empty(), "nothing saved before it");
    assert!(day_checked(&state, "2026-13-40").is_err());
}

#[test]
fn what_check_found_names_the_file_that_holds_the_order_now() {
    let Some((_program, state, _guard)) = started("app-earlier-file") else {
        return skipped();
    };
    read_files(
        &state,
        &["labels-repeat-1.pdf"],
        date().saturating_sub(1.days()),
    )
    .unwrap();
    save(&state);
    let files = [
        "labels-plain.pdf",
        "labels-changed.pdf",
        "labels-repeat-2.pdf",
    ];
    read_files(&state, &files, date()).unwrap();
    let found = |read| {
        let read: Value = serde_json::to_value::<super::super::ReadResult>(read).unwrap();
        let found = read["earlier"].as_array().unwrap().iter();
        found
            .map(|order| {
                let (file, page) = (order["file"].clone(), order["page_start"].clone());
                assert_eq!(order["order_id"], "580000000000000103");
                (file, page, order["difference"].clone())
            })
            .collect::<Vec<_>>()
    };
    let changed = [(input("labels-changed.pdf"), json!(1), json!("tracking_id"))];
    let same = [(input("labels-repeat-2.pdf"), json!(1), Value::Null)];
    assert_eq!(found(checked(&state).unwrap()), changed);

    let left = take_off(&state, &testdata("labels-plain.pdf")).unwrap();
    assert_eq!(
        found(left),
        changed,
        "the files after it are numbered again"
    );
    let read = picked(&state, &pick("580000000000000103", json!(1))).unwrap();
    assert_eq!(found(read), same, "the other copy picked");
    let read = picked(&state, &pick("580000000000000103", Value::Null)).unwrap();
    assert_eq!(
        found(read),
        [],
        "left out by the owner: in the batch no more"
    );
    picked(&state, &pick("580000000000000103", json!(0))).unwrap();
    let left = take_off(&state, &testdata("labels-changed.pdf")).unwrap();
    assert_eq!(found(left), same, "the copy left is the next file's");
}
