//! The Reminders page's commands on dates saved through the store: where each order is and what its
//! page opens, an order looked for, a revert, what is refused, the Day screen's rows, a file that
//! does not read, and read-only.

use std::fs;

use jiff::civil::{Date, date};
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{Datetime, OutputFile};
use packing_engine::workflows::APP_TOML;
use packing_store::input_path;
use serde_json::{Value, json};
use testkit::{TempDir, input_sha};

use super::*;
use crate::commands::day::{GroupMark, Mark, mark, overview, revert};
use crate::commands::start::{start_information, use_folder};
use crate::{READ_ONLY, settings, testing};

const ONE: &str = "580000000000000001";
const NONE: &str = "580000000000000099";
const SIXTH: Date = date(2026, 10, 6);
const SEVENTH: Date = date(2026, 10, 7);

/// Reminders made on the sixth, before the first save.
fn made() -> Datetime {
    Datetime::parse("2026-10-06T06:00:00+07:00").unwrap()
}

/// A data folder in use, order 1 printed on each of `dates`.
fn saved_on(tag: &str, dates: &[Date]) -> (TempDir, AppState) {
    let program = TempDir::new(tag);
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join("data")).unwrap();
    for on in dates {
        let folder = folder(&program, *on);
        fs::create_dir_all(folder.dir()).unwrap();
        let input = input_path(&folder, BatchId::FIRST, PdfId::new(1), &input_sha(1));
        fs::write(input, b"%PDF made up").unwrap();
        let output = |file: &str, group: &str| OutputFile {
            file: file.into(),
            group: Some(group.into()),
        };
        let outputs = vec![
            output("1-A Sepatu x2.pdf", "A"),
            output("1-Z Lainnya x1.pdf", "Z"),
        ];
        testing::save(&folder, testkit::batch(1, outputs));
    }
    (program, state)
}

fn folder(program: &TempDir, on: Date) -> DateFolder {
    DateFolder::new(&program.path().join("data"), on)
}

/// The lines as the window gets them.
fn lines(rows: Result<Vec<ReminderView>, String>) -> Vec<Value> {
    let rows = serde_json::to_value(rows.unwrap()).unwrap();
    rows.as_array().unwrap().clone()
}

fn found_on(line: &Value) -> &Value {
    assert_eq!(line["place"]["kind"], "found", "{line}");
    &line["place"]["day"]
}

#[test]
fn an_order_added_is_looked_for_and_named_with_its_group_and_page() {
    let (program, state) = saved_on("reminders-add", &[SIXTH, SEVENTH]);
    let not_found = json!({ "kind": "not_found" });
    let added = lines(add(&state, ONE, "Black,\nnot pink.", made()));
    assert_eq!(
        added[0],
        json!({
            "order_id": ONE, "create_time": "2026-10-06T06:00:00+07:00",
            "until": "2026-10-13", "notes": "Black, not pink.", "place": not_found,
        }),
        "written before it is looked for"
    );
    add(&state, NONE, "", made()).unwrap();
    let shown = lines(look(&state, &[ONE.into(), NONE.into()]));
    assert_eq!(shown[1]["order_id"], NONE, "in the order they were added");
    assert_eq!(shown[1]["place"], not_found);
    assert_eq!(shown[0]["until"], "2026-10-13", "7 days after it was made");
    let place = &shown[0]["place"];
    assert_eq!(found_on(&shown[0]), "2026-10-07", "the newest date");
    let order = &place["order"];
    let kept = [
        ("group", json!("1-A")),
        ("group_name", json!("Sepatu")),
        ("file", json!("1-A Sepatu x2.pdf")),
        ("first_page", json!(1)),
        ("last_page", json!(1)),
        ("archived", json!(false)),
        ("opens_input", json!(false)),
        ("input_first_page", json!(1)),
        ("order_id", json!(ONE)),
        ("printed", json!(false)),
    ];
    for (key, value) in kept {
        assert_eq!(order[key], value, "{key}");
    }
    assert!(
        !order["items"].as_array().unwrap().is_empty(),
        "what is in it"
    );
    let time = order["batch_time"].as_str().unwrap();
    assert!(time.len() == 5 && time.contains(':'), "its save: {time}");
    assert_eq!(lines(listed(&state)), shown);
    mark(
        &state,
        "2026-10-07",
        GroupMark {
            batch: BatchId::FIRST,
            group: "A",
            mark: Mark::Printed,
        },
        true,
    )
    .unwrap();
    let ticked = &lines(listed(&state))[0]["place"]["order"]["printed"];
    assert_eq!(ticked, true, "its group PDF ticked");

    // Its group PDF deleted: its page opens the input PDF; then every PDF: nothing opens.
    let dir = folder(&program, SEVENTH).dir().to_path_buf();
    fs::remove_file(dir.join("1-A Sepatu x2.pdf")).unwrap();
    let line = &lines(listed(&state))[0]["place"]["order"];
    assert_eq!(
        (&line["opens_input"], &line["archived"]),
        (&json!(true), &json!(false))
    );
    fs::remove_file(dir.join(line["stored_input"].as_str().unwrap())).unwrap();
    let line = &lines(listed(&state))[0]["place"]["order"];
    assert_eq!(
        (&line["opens_input"], &line["archived"]),
        (&json!(false), &json!(true))
    );
}

#[test]
fn a_reverted_order_is_named_to_look_for_and_found_on_the_date_before() {
    let (_program, state) = saved_on("reminders-revert", &[SIXTH, SEVENTH]);
    add(&state, ONE, "Check it.", made()).unwrap();
    look(&state, &[ONE.into()]).unwrap();
    revert(&state, "2026-10-07", BatchId::FIRST, None).unwrap();
    let shown = lines(listed(&state));
    assert_eq!(shown[0]["place"], json!({ "kind": "not_there" }));
    let looked = lines(look(&state, &[ONE.into()]));
    assert_eq!(found_on(&looked[0]), "2026-10-06");
    revert(&state, "2026-10-06", BatchId::FIRST, None).unwrap();
    let looked = lines(look(&state, &[ONE.into()]));
    assert_eq!(looked[0]["place"], json!({ "kind": "not_found" }));
    assert_eq!(looked[0]["notes"], "Check it.");
}

#[test]
fn notes_and_a_delete_change_the_line_and_a_listed_order_id_is_refused() {
    let (_program, state) = saved_on("reminders-notes", &[SEVENTH]);
    add(&state, ONE, "", made()).unwrap();
    add(&state, NONE, "", made()).unwrap();
    look(&state, &[ONE.into()]).unwrap();
    let listed_twice = "580000000000000001 is already in the list.";
    assert_eq!(add(&state, ONE, "", made()).unwrap_err(), listed_twice);
    assert!(
        add(&state, "  ", "Whose?", made()).is_err(),
        "an Order ID it needs"
    );
    let noted = lines(set_notes(&state, ONE, "Black."));
    assert_eq!(noted[0]["notes"], "Black.");
    assert_eq!(found_on(&noted[0]), "2026-10-07", "still where it was");
    let left = lines(delete(&state, &[NONE]));
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["order_id"], ONE);
    let gone = set_notes(&state, NONE, "Pink.").unwrap_err();
    assert_eq!(
        gone,
        "The notes were not saved: 580000000000000099 is no longer in the list."
    );
}

#[test]
fn the_day_shows_the_reminders_of_its_orders_under_their_group_pdf() {
    let (program, state) = saved_on("reminders-day", &[SEVENTH]);
    add(&state, NONE, "", made()).unwrap();
    add(&state, ONE, "Black.", made()).unwrap();
    let pdfs = || {
        let shown = overview(&state, "2026-10-07").unwrap();
        serde_json::to_value(shown).unwrap()["batches"][0]["pdfs"].clone()
    };
    let row = json!([{ "order_id": ONE, "first_page": 1, "last_page": 1, "notes": "Black." }]);
    let shown = pdfs();
    assert_eq!(
        (&shown[0]["reminders"], &shown[1]["reminders"]),
        (&row, &json!([])),
        "the date's own orders, whether they were looked for or not"
    );
    delete(&state, &[ONE]).unwrap();
    let late = Datetime::parse("2026-10-08T00:00:01+07:00").unwrap();
    add(&state, ONE, "Black.", late).unwrap();
    assert_eq!(pdfs()[0]["reminders"], json!([]), "made after its date");
    let file = program.path().join("data").join(APP_TOML);
    fs::write(&file, "schema = \"2.0\"\n").unwrap();
    assert_eq!(pdfs()[0]["reminders"], json!([]), "none to show");
    let newer = listed(&state).unwrap_err();
    assert_eq!(
        newer,
        "app.toml was saved by a newer version of the app. Update the app to open it."
    );
    assert_eq!(add(&state, NONE, "", made()).unwrap_err(), newer);
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "schema = \"2.0\"\n",
        "never written over"
    );
}

#[test]
fn a_key_of_app_toml_this_version_does_not_know_is_named() {
    let (program, state) = saved_on("reminders-unknown", &[]);
    let file = program.path().join("data").join(APP_TOML);
    fs::write(&file, "schema = \"1.0\"\ncolour = \"red\"\n").unwrap();
    add(&state, ONE, "", made()).unwrap();
    assert_eq!(
        settings::unknown_keys(program.path()).unwrap(),
        ["app.toml, line 2: colour is not a key this version knows. It is kept and not used."]
    );
}

#[test]
fn read_only_shows_where_an_order_is_and_writes_nothing() {
    let (program, state) = saved_on("reminders-read-only", &[SEVENTH]);
    add(&state, ONE, "", made()).unwrap();
    let file = program.path().join("data").join(APP_TOML);
    let before = fs::read_to_string(&file).unwrap();
    state
        .with_data(|data| {
            data.read_only = true;
            Ok(())
        })
        .unwrap();
    let looked = lines(look(&state, &[ONE.into()]));
    assert_eq!(found_on(&looked[0]), "2026-10-07");
    for refused in [
        add(&state, NONE, "", made()),
        set_notes(&state, ONE, "Black."),
        delete(&state, &[ONE]),
    ] {
        assert_eq!(refused.unwrap_err(), READ_ONLY);
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
}
