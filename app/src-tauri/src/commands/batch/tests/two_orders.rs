//! One label for two orders, read, saved and found again: by either Order ID in Search, Reprint and
//! the reminders, both in the export, and nothing for Check data to put right.

use std::fs;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;

use packing_engine::record::Datetime;
use serde_json::json;
use testkit::testdata;

use super::search::find;
use super::{DAY, Reading, date, day, read_into_draft, save, started};
use crate::commands::day::check::{check_with_labels, fix};
use crate::commands::day::reprint::orders_in;
use crate::commands::reminders::add;
use crate::commands::search::{export_csv, shown_query};

const MAIN: &str = "580000000000000601";
const OTHER: &str = "580000000000000602";

#[test]
fn a_label_for_two_orders_is_one_label_found_by_either_id() {
    let (program, state, _guard) = started("app-two-orders");
    let reading = Reading {
        paths: vec![testdata("labels-two-orders.pdf")],
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: date(),
        left: None,
    };
    let read = read_into_draft(&state, reading, |_| {}, &|_| {})
        .map_err(|stop| stop.message)
        .unwrap();
    assert_eq!(read.orders, 1);
    save(&state);

    let csv_of_date = program.path().join("data").join(DAY).join("pages.csv");
    let pages = fs::read_to_string(&csv_of_date).unwrap();
    let rows: Vec<&str> = pages.lines().skip(1).collect();
    assert!(rows[0].contains(&format!(",{MAIN},1,")) && rows[0].ends_with(&format!(",{OTHER},")));
    assert!(rows[1].contains(&format!(",{OTHER},2,")), "{}", rows[1]);

    for id in [MAIN, OTHER] {
        let found = find(&state, &format!("order_id equals \"{id}\""), None).unwrap();
        assert_eq!(found["orders"], 1, "{id}");
        let row = &found["rows"][0];
        assert_eq!(
            (&row["order_id"], &row["other_order_ids"]),
            (&json!(MAIN), &json!([OTHER]))
        );
        assert_eq!(row["items"].as_array().unwrap().len(), 2);
    }
    let csv = program.path().join("Search.csv");
    let query = shown_query(&state).unwrap();
    export_csv(&query, &csv, &AtomicBool::new(false), |_| {}).unwrap();
    let exported = fs::read_to_string(&csv).unwrap();
    assert!(
        exported.contains(&format!(",{MAIN},{OTHER},")),
        "{exported}"
    );

    let made = Datetime::parse("2026-10-07T08:00:00+07:00").unwrap();
    add(&state, OTHER, "Black.", made).unwrap();
    let pdf = day(&state)["batches"][0]["pdfs"][0].clone();
    assert_eq!(
        pdf["reminders"],
        json!([{ "order_id": OTHER, "first_page": 1, "last_page": 2, "notes": "Black." }])
    );
    let file = pdf["file"].as_str().unwrap();
    let orders = orders_in(&state, DAY, file).unwrap();
    assert_eq!(
        (&*orders[0].order_id, &orders[0].other_order_ids),
        (MAIN, &vec![OTHER.to_string()])
    );

    let (steps, _) = channel();
    let checked = || {
        serde_json::to_value(check_with_labels(&state, DAY, steps.clone()).unwrap()).unwrap()
            ["differences"]
            .clone()
    };
    assert_eq!(checked(), json!([]));

    // The same date as saved before the column: named, and the Fix adds the ID.
    let before = (pages.replace(",other_order_ids,schema:1.1", ",schema:1.0"))
        .replace(&format!(",{OTHER},\n"), ",\n")
        .replace(&format!(",{OTHER},2,"), &format!(",{MAIN},2,"));
    fs::write(&csv_of_date, before).unwrap();
    assert!(find(&state, &format!("order_id equals \"{OTHER}\""), None).unwrap()["orders"] == 0);
    let found = checked();
    assert_eq!(
        (&found[0]["field"], &found[0]["saved"], &found[0]["label"]),
        (&json!("other_order_ids"), &json!(null), &json!(OTHER))
    );
    fix(&state, DAY, steps.clone()).unwrap();
    assert_eq!(fs::read_to_string(&csv_of_date).unwrap(), pages);
}
