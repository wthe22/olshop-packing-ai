//! The reminders of a batch's orders: on the Sort screen with their group, on the Day screen with
//! their page once saved, found on the Reminders page; a copy left out has none.

use packing_engine::record::Datetime;

use super::*;
use crate::commands::reminders::{add, delete, listed};

/// Reminders made on the batch's date.
fn made() -> Datetime {
    Datetime::parse(&format!("{DAY}T06:00:00+07:00")).unwrap()
}

/// Input `at` of the repeat fixture read as a batch of its own.
fn read_input(state: &AppState, at: usize) -> Value {
    let reading = Reading {
        paths: vec![inputs().remove(at)],
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let read = read_into_draft(state, reading, |_| {}, &|_| {}).map_err(|stop| stop.message);
    serde_json::to_value(read.unwrap()).unwrap()["plan"]["reminders"].clone()
}

/// The Order IDs of the open draft's copies.
fn orders(state: &AppState) -> Vec<String> {
    let ids = |open: &mut crate::OpenDraft| {
        let copies = open.draft.copies.iter();
        Ok(copies.map(|copy| copy.order_id.to_string()).collect())
    };
    state.with_draft(ids).unwrap()
}

#[test]
fn a_batchs_reminders_show_on_sort_then_on_the_day() {
    let Some((_program, state, _guard)) = started("app-reminders") else {
        return skipped();
    };
    assert_eq!(read_input(&state, 1), json!([]), "no reminder");
    let second = orders(&state);
    read_input(&state, 0);
    let first = orders(&state);
    let both = first.iter().find(|id| second.contains(id)).unwrap();
    add(&state, both, "Black, not pink.", made()).unwrap();
    add(&state, "580000000000000099", "Not in the batch.", made()).unwrap();
    let row = json!({ "order_id": both, "group": "1-Z", "notes": "Black, not pink." });
    assert_eq!(read_input(&state, 0), json!([row]));
    let earlier = Datetime::parse("2026-01-01T06:00:00+07:00").unwrap();
    delete(&state, &[both]).unwrap();
    add(&state, both, "Black, not pink.", earlier).unwrap();
    assert_eq!(read_input(&state, 0), json!([]), "its 7 days are over");
    delete(&state, &[both]).unwrap();
    add(&state, both, "Black, not pink.", made()).unwrap();
    read_input(&state, 0);

    assert!(save(&state).after_save.is_empty());
    let pdf = &day(&state)["batches"][0]["pdfs"][0];
    let shown = &pdf["reminders"][0];
    assert_eq!(shown["order_id"], *both);
    let list = serde_json::to_value(listed(&state).unwrap()).unwrap();
    let at = &list[1]["place"]["order"];
    assert_eq!(
        [&at["day"], &at["group"], &at["file"], &at["first_page"]],
        [
            &json!(DAY),
            &json!("1-Z"),
            &pdf["file"],
            &shown["first_page"]
        ]
    );
    assert_eq!(read_input(&state, 1), json!([]), "saved earlier: left out");
}
