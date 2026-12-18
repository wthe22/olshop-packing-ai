//! Repeated orders read from the repeat fixture: the first copy kept until another is picked, an
//! order printed again with another courier named with each copy's, and an order left out whole.

use serde_json::{Value, json};
use testkit::testdata;

use super::super::picked;
use super::super::read::{Reading, read_into_draft};
use super::super::repeats::Pick;
use super::{date, day, inputs, read, save, skipped, started};

fn pick(order: &str, copy: Value) -> Pick {
    serde_json::from_value(json!({ "order_id": order, "copy": copy })).unwrap()
}

#[test]
fn a_repeat_keeps_its_first_copy_until_another_is_picked_and_the_batch_saves() {
    let Some((_program, state, _guard)) = started("app-repeats") else {
        return skipped();
    };
    let first = serde_json::to_value(read(&state)).unwrap();
    let repeats: Vec<(&Value, &Value, &Value, &Value)> = first["repeats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|order| {
            let at = |field: &str| &order[field];
            (at("order_id"), at("difference"), at("kept"), at("picked"))
        })
        .collect();
    assert_eq!(
        repeats,
        [
            (
                &json!("580000000000000102"),
                &Value::Null,
                &json!(1),
                &json!(false)
            ),
            (
                &json!("580000000000000103"),
                &Value::Null,
                &json!(3),
                &json!(false)
            ),
        ],
        "copies that print the same: the first of each kept, nothing picked"
    );
    let copy = &first["repeats"][1]["copies"][1];
    assert_eq!(
        (
            &copy["copy"],
            &copy["file"],
            &copy["page_start"],
            &copy["page_end"]
        ),
        (&json!(4), &json!(2), &json!(1), &json!(1))
    );

    assert!(
        picked(&state, &pick("580000000000000103", json!(0))).is_err(),
        "a copy of another order is refused"
    );
    let chosen = picked(&state, &pick("580000000000000102", json!(2))).unwrap();
    let chosen = serde_json::to_value(chosen).unwrap();
    assert_eq!(
        (
            &chosen["repeats"][0]["kept"],
            &chosen["repeats"][0]["picked"]
        ),
        (&json!(2), &json!(true))
    );
    assert_eq!(
        chosen["repeats"][1]["picked"], false,
        "each order's pick is its own"
    );
    save(&state);
    let shown = day(&state);
    let left_out = shown["batches"][0]["left_out"].as_array().unwrap();
    let spion = left_out
        .iter()
        .find(|copy| copy["order_id"] == "580000000000000102")
        .unwrap();
    assert_eq!(
        (spion["page_start"].clone(), spion["kept_page"].clone()),
        (2.into(), 4.into()),
        "the first copy left out, the one picked kept"
    );
}

#[test]
fn an_order_printed_again_otherwise_is_named_with_each_copys_courier() {
    let Some((_program, state, _guard)) = started("app-changed") else {
        return skipped();
    };
    let mut paths = inputs();
    paths.push(testdata("labels-changed.pdf"));
    let reading = Reading {
        paths,
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let read = read_into_draft(&state, reading, |_| {}, &|_| {}).map_err(|stop| stop.message);
    let shown = serde_json::to_value(read.unwrap()).unwrap();
    let changed = &shown["repeats"][1];
    assert_eq!(changed["order_id"], "580000000000000103");
    assert_eq!(changed["difference"], "tracking_id");
    let copies: Vec<(&Value, &Value)> = changed["copies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|copy| (&copy["file"], &copy["tracking_id"]))
        .collect();
    assert_eq!(
        copies,
        [
            (&json!(1), &json!("000000000203")),
            (&json!(2), &json!("000000000203")),
            (&json!(3), &json!("TKP0000000303")),
        ]
    );
    assert_eq!(changed["copies"][2]["courier"], "IDX");
}

#[test]
fn a_repeat_left_out_saves_with_none_of_its_copies() {
    let Some((_program, state, _guard)) = started("app-repeats-none") else {
        return skipped();
    };
    read(&state);
    let resolved = picked(&state, &pick("580000000000000102", Value::Null)).unwrap();
    let resolved = serde_json::to_value(resolved).unwrap();
    let left = resolved["repeats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|order| order["order_id"] == "580000000000000102")
        .unwrap();
    assert_eq!(
        (&left["kept"], &left["picked"]),
        (&Value::Null, &json!(true))
    );
    save(&state);
    let shown = day(&state);
    let left_out = shown["batches"][0]["left_out"].as_array().unwrap();
    let copies: Vec<&Value> = left_out
        .iter()
        .filter(|copy| copy["order_id"] == "580000000000000102")
        .collect();
    assert_eq!(copies.len(), 2, "both copies left out");
    assert!(
        copies
            .iter()
            .all(|copy| copy["reason"] == "repeat_none_kept")
    );
}
