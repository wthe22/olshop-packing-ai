//! One label for two orders, read, saved and found again: by either Order ID in Search, Reprint and
//! the reminders, both in the export, and nothing for Check data to put right. Its summaries count two
//! orders, one of them combined, on one label, and its units once.

use std::fs;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::channel;

use packing_engine::ids::BatchId;
use packing_engine::record::Datetime;
use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::summary_view::Part;
use serde_json::json;
use testkit::{PdfiumGuard, TempDir, testdata};

use super::search::find;
use super::{DAY, Reading, date, day, read_into_draft, save, started};
use crate::AppState;
use crate::commands::day::check::{check_with_labels, fix};
use crate::commands::day::reprint::orders_in;
use crate::commands::day::summary::{SummaryChoice, save_pdf, summary_of};
use crate::commands::range::{self, RangeChoice};
use crate::commands::reminders::add;
use crate::commands::search::{export_csv, shown_query};

/// The label of `labels-two-orders.pdf` saved as batch 1.
fn saved(tag: &str) -> (TempDir, AppState, PdfiumGuard) {
    let (program, state, guard) = started(tag);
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
    (program, state, guard)
}

const MAIN: &str = "580000000000000601";
const OTHER: &str = "580000000000000602";

#[test]
fn a_label_for_two_orders_is_one_label_found_by_either_id() {
    let (program, state, _guard) = saved("app-two-orders");
    let csv_of_date = program
        .path()
        .join("data")
        .join(DAY)
        .join("label-pages.csv");
    let pages = fs::read_to_string(&csv_of_date).unwrap();
    let rows: Vec<&str> = pages.lines().skip(1).collect();
    assert!(rows[0].contains(&format!(",{MAIN},1,")) && rows[0].ends_with(&format!(",{OTHER},")));
    assert!(rows[1].contains(&format!(",{OTHER},2,")), "{}", rows[1]);

    for id in [MAIN, OTHER] {
        let found = find(&state, &format!("order_id == \"{id}\""), None).unwrap();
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
    assert!(find(&state, &format!("order_id == \"{OTHER}\""), None).unwrap()["orders"] == 0);
    let found = checked();
    assert_eq!(
        (&found[0]["field"], &found[0]["saved"], &found[0]["label"]),
        (&json!("other_order_ids"), &json!(null), &json!(OTHER))
    );
    fix(&state, DAY, steps.clone()).unwrap();
    assert_eq!(fs::read_to_string(&csv_of_date).unwrap(), pages);
}

#[test]
fn its_summaries_count_two_orders_one_combined_on_one_label() {
    let (program, state, _guard) = saved("app-two-orders-summary");
    let of_batch = |batch| SummaryChoice {
        batch,
        account: None,
        order: SummaryOrder::default(),
    };
    let one = Some(BatchId::new(1));
    let batch = summary_of(&state, DAY, &of_batch(one)).unwrap();
    assert_eq!(batch.counts, "2 orders · 3 units · 1 group");
    let inputs = (batch.parts.iter()).find_map(|part| match part {
        Part::Inputs { batches, .. } => Some(&batches[0].files[0]),
        _ => None,
    });
    assert_eq!(inputs.map(|file| (file.orders, file.labels)), Some((2, 1)));
    let day_of = summary_of(&state, DAY, &of_batch(None)).unwrap();
    let Part::Facts(head) = &day_of.parts[0] else {
        panic!("the batch's head first");
    };
    assert_eq!(
        head.right.as_deref(),
        Some("2 orders · 1 combined · 3 units")
    );

    let chosen = TempDir::new("app-two-orders-chosen");
    let target = chosen.path().join("batch.pdf");
    let found = save_pdf(&state, DAY, &of_batch(one), &target).unwrap();
    assert!(found.is_empty() && target.is_file(), "{found:?}");

    let every = RangeChoice {
        range: None,
        account: None,
    };
    let stats = range::summary_of(&state, &every, &AtomicBool::new(false), &mut |_, _| {})
        .unwrap()
        .expect("not stopped");
    assert_eq!(stats.view.counts, "2 orders · 3 units · 1 batch");
    let file = program.path().join("data").join(DAY).join("summary.toml");
    let text = fs::read_to_string(&file).unwrap();
    assert!(
        text.contains("[batches.1.inputs.1]\norder_count = 2\nlabel_count = 1\n"),
        "{text}"
    );
}
