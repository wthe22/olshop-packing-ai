//! A read that cannot place every page or read every value: it goes through, the pages left out
//! and the orders' problems reported per file; each question is asked, and an answer given for the
//! batch fills only what the label does not print.

use std::fs;

use packing_engine::workflows::PARSER_FILE;
use serde_json::{Value, json};
use testkit::testdata;

use crate::commands::couriers::set_form;

use packing_engine::ids::CourierCode;

use super::super::questions::{
    PageView, add_order_form, give_courier, give_order_id, give_tracking_id,
};
use super::super::read::{Reading, read_into_draft};
use super::super::views::ReadResult;
use super::{date, skipped, started};

fn problems(state: &crate::AppState) -> ReadResult {
    let reading = Reading {
        paths: vec![testdata("labels-problems.pdf")],
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    read_into_draft(state, reading, |_| {}, &|_| {}).expect("no page stops a read")
}

fn json_of<T: serde::Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap()
}

/// The kinds of the summary, with their counts.
fn summary(read: &ReadResult) -> Vec<(String, u64)> {
    let report = json_of(&read.report);
    (report["summary"].as_array().unwrap().iter())
        .map(|line| {
            (
                line["kind"].as_str().unwrap().to_string(),
                line["count"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn every_page_the_reader_cannot_place_is_reported_and_asked_about() {
    let Some((_program, state, _guard)) = started("app-questions") else {
        return skipped();
    };
    let read = problems(&state);
    assert_eq!(read.orders, 6, "the labels it can place are read");
    let kinds = |pairs: &[(&str, u64)]| -> Vec<(String, u64)> {
        pairs
            .iter()
            .map(|(kind, n)| (kind.to_string(), *n))
            .collect()
    };
    assert_eq!(
        summary(&read),
        kinds(&[
            ("no_order_id", 1),
            ("courier_unknown", 3),
            ("no_tracking_id", 2),
            ("not_read", 1),
            ("packing_list", 1),
            ("no_slip", 1),
            ("split", 1),
        ]),
        "the problems first, then the warnings"
    );
    let rows = &json_of(&read.report)["files"][0]["rows"];
    assert_eq!(
        rows[0],
        json!({ "pages": [1, 1], "order_id": null, "what": [{ "kind": "not_read", "reason": "not_a_label" }] })
    );

    let asked = json_of(&read.questions);
    assert_eq!(
        asked["order_ids"][0]["at"],
        json!({ "input": 0, "page": 3 })
    );
    let tracking: Vec<&Value> = (asked["tracking_ids"].as_array().unwrap().iter())
        .map(|question| &question["order_id"])
        .collect();
    assert_eq!(
        tracking,
        [&json!("580000000000000803"), &json!("580000000000000804")]
    );
    assert_eq!(
        asked["tracking_ids"][1]["guess"], "ZZ0000000804",
        "drafted from the label"
    );
    let couriers = asked["couriers"].as_array().unwrap();
    assert_eq!(couriers.len(), 2, "grouped by what the clues say: {asked}");

    let at = serde_json::from_value(asked["order_ids"][0]["at"].clone()).unwrap();
    let read = give_order_id(&state, at, " 580000000000000802 ").unwrap();
    assert_eq!(read.orders, 7, "the page is read with the ID typed");
    assert!(
        json_of(&read.questions)["order_ids"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let read = give_tracking_id(&state, "580000000000000804", "ZZ0000000804").unwrap();
    let asked = json_of(&read.questions);
    assert_eq!(asked["tracking_ids"].as_array().unwrap().len(), 1);

    let read = give_courier(&state, &["580000000000000805".to_string()], "SiCepat").unwrap();
    let typed = summary(&read)
        .into_iter()
        .find(|(kind, _)| kind == "typed")
        .map(|(_, count)| count);
    assert_eq!(typed, Some(3), "each order given a value is counted once");
    assert!(
        give_order_id(&state, at, "58 00").is_err(),
        "an ID with a space is refused"
    );
}

#[test]
fn a_tracking_id_question_names_the_courier_its_logo_says_when_the_id_fits_none() {
    let Some((program, state, _guard)) = started("app-questions-logo") else {
        return skipped();
    };
    // J&T's labels still print its mark, but their IDs no longer fit its form.
    let file = program.path().join("data").join(PARSER_FILE);
    let rules = fs::read_to_string(&file).unwrap();
    let narrowed = rules.replacen(r"J[XY]\d{10}", r"JX\d{10}", 1);
    assert_ne!(narrowed, rules);
    fs::write(&file, narrowed).unwrap();

    let read = problems(&state);
    let asked = json_of(&read.questions);
    let question = (asked["tracking_ids"].as_array().unwrap().iter())
        .find(|question| question["order_id"] == "580000000000000801")
        .unwrap_or_else(|| panic!("801's ID fits no form: {asked}"));
    assert_eq!(
        question["courier"],
        json!({
            "code": "jnt-express",
            "name": "J&T Express",
            "form": r"JX\d{10}",
            "profile": "Default",
            "new_profile": false,
        }),
        "the logo's courier and the profile Change form changes, so its form can be put right"
    );
    assert_eq!(question["guess"], "JY0000000801");
    let unnamed = (asked["tracking_ids"].as_array().unwrap().iter())
        .find(|question| question["order_id"] == "580000000000000804")
        .unwrap();
    assert_eq!(unnamed["courier"], Value::Null, "no logo, no courier");

    // The problems table says what the courier question says: the logo's courier, no form fitted.
    let report = json_of(&read.report);
    let mut rows = (report["files"].as_array().unwrap().iter())
        .flat_map(|file| file["rows"].as_array().unwrap().iter());
    let row = (rows.find(|row| row["order_id"] == "580000000000000801")).unwrap();
    assert!(
        (row["what"].as_array().unwrap().iter()).any(|what| *what
            == json!({ "kind": "courier_doubt", "logos": ["J&T Express"], "forms": [] })),
        "{row}"
    );
}

#[test]
fn a_form_read_after_words_is_saved_only_when_it_reads_the_label_it_was_made_on() {
    let Some((program, state, _guard)) = started("app-questions-after") else {
        return skipped();
    };
    let read = problems(&state);
    let asked = json_of(&read.questions);
    let at: PageView = serde_json::from_value(asked["order_ids"][0]["at"].clone()).unwrap();
    let file = program.path().join("data").join(PARSER_FILE);
    let before = fs::read_to_string(&file).unwrap();

    let refused = add_order_form(&state, at, " No. Pesanan ", r"\d{18}");
    let not_on = r#""No. Pesanan" is not printed on this label."#;
    assert_eq!(refused.err().as_deref(), Some(not_on), "not on it");
    let refused = add_order_form(&state, at, "Pengirim :", r"\d{18}");
    let no_id = r#"No ID of this form comes right after "Pengirim :" on this label."#;
    assert_eq!(refused.err().as_deref(), Some(no_id), "on it, no ID after");
    let jnt = CourierCode::new("jnt-express");
    let refused = set_form(&state, &jnt, "No. Resi", r"ZZ\d{10}", "580000000000000804");
    let not_on = r#""No. Resi" is not printed on this label."#;
    assert_eq!(refused.err().as_deref(), Some(not_on));
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        before,
        "nothing written"
    );

    // Words the page prints, with a token of the form right after them.
    let read = add_order_form(&state, at, "Pengirim :", "Toko").unwrap();
    let asked = json_of(&read.questions);
    assert!(
        asked["order_ids"].as_array().unwrap().is_empty(),
        "the page reads its Order ID now: {asked}"
    );
    assert!(fs::read_to_string(&file).unwrap().contains("Pengirim"));
}
