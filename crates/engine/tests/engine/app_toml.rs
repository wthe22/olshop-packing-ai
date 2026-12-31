//! `app.toml`: the days of old output PDFs and the reminders read, written with the rest of the file
//! kept, and each fault named at its place.

use jiff::civil::date;
use packing_engine::ids::OrderId;
use packing_engine::record::Datetime;
use packing_engine::reminders::Reminder;
use packing_engine::workflows::{AppToml, newer_app_toml, unknown_app_toml_keys};

const FILE: &str = r#"# kept by hand
schema = "1.0"
delete_output_pdfs_after_days = 31

[[reminders]]
order_id = "580000000000000001"
create_time = "2026-10-06T14:26:00+07:00"
notes = "Buyer wants black, not pink."
found_date = "2026-10-07"

# the second one
[[reminders]]
order_id = "580000000000000014"
notes = "Add bubble wrap."
colour = "red"
"#;

const MADE: &str = "2026-10-06T14:26:00+07:00";

fn reminder(id: &str, notes: &str) -> Reminder {
    Reminder {
        order_id: OrderId::new(id),
        create_time: None,
        notes: notes.to_string(),
        found_date: None,
    }
}

#[test]
fn the_days_and_the_reminders_are_read_and_a_missing_file_holds_none() {
    let read = AppToml::read(FILE).unwrap();
    assert_eq!(read.delete_output_pdfs_after_days, Some(31));
    let first = Reminder {
        create_time: Some(Datetime::parse(MADE).unwrap()),
        found_date: Some(date(2026, 10, 7)),
        ..reminder("580000000000000001", "Buyer wants black, not pink.")
    };
    let second = reminder("580000000000000014", "Add bubble wrap.");
    assert_eq!(read.reminders, [first, second]);
    assert_eq!(read.written(FILE).unwrap(), FILE, "nothing changed");
    assert_eq!(AppToml::read("").unwrap(), AppToml::default());
    let unknown: Vec<String> = (unknown_app_toml_keys(FILE).iter())
        .map(ToString::to_string)
        .collect();
    assert_eq!(unknown, ["line 15: reminders[1].colour"]);
}

#[test]
fn a_first_file_is_written_with_its_schema() {
    let app = AppToml {
        delete_output_pdfs_after_days: Some(30),
        reminders: vec![
            Reminder {
                create_time: Some(Datetime::parse(MADE).unwrap()),
                found_date: Some(date(2026, 10, 7)),
                ..reminder("580000000000000001", "Say \"thanks\".")
            },
            reminder("JY0000001234", ""),
        ],
    };
    let written = app.written("").unwrap();
    assert_eq!(
        written,
        r#"schema = "1.0"
delete_output_pdfs_after_days = 30

[[reminders]]
order_id = "580000000000000001"
create_time = "2026-10-06T14:26:00+07:00"
notes = 'Say "thanks".'
found_date = "2026-10-07"

[[reminders]]
order_id = "JY0000001234"
notes = ""
"#
    );
    assert_eq!(AppToml::read(&written).unwrap(), app);
}

#[test]
fn a_change_keeps_the_comments_and_the_keys_this_version_does_not_know() {
    let mut app = AppToml::read(FILE).unwrap();
    app.delete_output_pdfs_after_days = None;
    app.reminders.remove(0);
    app.reminders[0].order_id = OrderId::new("580000000000000015");
    app.reminders[0].found_date = Some(date(2026, 10, 8));
    let kept = app.written(FILE).unwrap();
    assert!(!kept.contains("delete_output") && !kept.contains("black"));

    let mut app = AppToml::read(FILE).unwrap();
    app.reminders[1].order_id = OrderId::new("580000000000000015");
    app.reminders.push(reminder("580000000000000016", "New."));
    let written = app.written(FILE).unwrap();
    assert!(written.starts_with("# kept by hand\n"), "{written}");
    assert!(
        written.contains(
            "# the second one\n[[reminders]]\norder_id = \"580000000000000015\"\n\
             notes = \"Add bubble wrap.\"\ncolour = \"red\"\n"
        ),
        "{written}"
    );
    let newer = FILE.replace("\"1.0\"", "\"1.4\"");
    let written = app.written(&newer).unwrap();
    assert!(written.contains("schema = \"1.4\""), "a newer Y stays");
    assert!(unknown_app_toml_keys(&newer).is_empty());
}

#[test]
fn each_fault_names_its_place_and_nothing_is_written_over_it() {
    let faults = [
        (
            "\"1.0\"",
            "\"2.0\"",
            "app.toml was saved by a newer version of the app. Update the app to open it.",
        ),
        (
            "= 31",
            "= 0",
            "app.toml, line 3, column 33: delete_output_pdfs_after_days must be at least 1",
        ),
        (
            "\"580000000000000014\"",
            "\" 580000000000000001\"",
            "app.toml, line 13, column 12: reminder 580000000000000001 is listed twice",
        ),
        (
            "\"580000000000000014\"",
            "\" \"",
            "app.toml, line 13, column 12: this reminder has no order_id",
        ),
        (
            "\"2026-10-07\"",
            "\"7 Oct\"",
            "app.toml, line 9, column 14: found_date \"7 Oct\" is not a date: write it like 2026-10-07",
        ),
        (
            "\"2026-10-06T14:26:00+07:00\"",
            "\"2026-10-06\"",
            "app.toml, line 7, column 15: create_time \"2026-10-06\" is not a time: write it like 2026-10-07T14:26:00+07:00",
        ),
        (
            "order_id = \"580000000000000014\"\n",
            "",
            "app.toml, line 12, column 1: missing field `order_id`",
        ),
    ];
    for (from, to, says) in faults {
        let text = FILE.replacen(from, to, 1);
        let error = AppToml::read(&text).unwrap_err();
        assert_eq!(error.to_string(), says);
        assert!(AppToml::default().written(&text).is_err(), "{says}");
        assert_eq!(newer_app_toml(&text), says.contains("newer"), "{says}");
    }
    assert!(AppToml::read("schema =").is_err());
}
