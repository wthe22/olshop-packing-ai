use std::fs;

use jiff::ToSpan;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::OutputFile;
use packing_store::{DateFolder, input_path};
use serde_json::Value;
use testkit::{TempDir, batch, sha};

use super::*;
use crate::commands::day::{overview, revert};
use crate::commands::panel::panel;
use crate::commands::start::use_folder;
use crate::settings::{self, DEFAULT_DATA_DIR, Theme};
use crate::{ARCHIVED, testing};

#[test]
fn the_dates_older_than_a_number_of_days_are_counted_from_today() {
    let today = date(2026, 11, 27);
    let all = [
        date(2026, 9, 27),
        date(2026, 9, 28),
        date(2026, 9, 29),
        date(2026, 11, 26),
        today,
    ];
    for (days, older) in [
        (60, vec![date(2026, 9, 27)]),
        (59, vec![date(2026, 9, 27), date(2026, 9, 28)]),
        (1, all[..3].to_vec()),
        (0, all[..4].to_vec()),
        (400, Vec::new()),
    ] {
        assert_eq!(older_than(&all, today, days), older, "{days} days");
    }
}

fn date(year: i16, month: i8, day: i8) -> Date {
    jiff::civil::date(year, month, day)
}

/// Batch 1 saved `days_ago` days before today, with its input, its two group PDFs and the summary
/// PDF an older save wrote in its folder.
fn saved_date(data_dir: &std::path::Path, days_ago: i64) -> Date {
    let date = today().saturating_sub(days_ago.days());
    let folder = DateFolder::new(data_dir, date);
    fs::create_dir_all(folder.dir()).unwrap();
    let output = |file: &str, group: Option<&str>| OutputFile {
        file: file.into(),
        group: group.map(str::to_string),
    };
    let outputs = vec![
        output("1-A Sepatu x2.pdf", Some("A")),
        output("1-Z Lainnya x1.pdf", Some("Z")),
        output("1 Summary.pdf", None),
    ];
    let input = input_path(&folder, BatchId::new(1), PdfId::new(1), &sha('a'));
    fs::write(input, b"%PDF made up").unwrap();
    testing::save(&folder, batch(1, outputs));
    date
}

/// A data folder with a date saved 100 days ago, one 10 days ago and today, opened.
fn three_dates(tag: &str) -> (TempDir, AppState, [Date; 3]) {
    let program = TempDir::new(tag);
    let data_dir = program.path().join(DEFAULT_DATA_DIR);
    let dates = [100, 10, 0].map(|days_ago| saved_date(&data_dir, days_ago));
    let state = AppState::new(program.path().to_path_buf());
    use_folder(&state, &data_dir).unwrap();
    (program, state, dates)
}

/// The panel's row of `date`, its month shown.
fn panel_row(state: &AppState, date: Date) -> Value {
    let month = date.strftime("%Y-%m").to_string();
    let shown = serde_json::to_value(panel(state, &[month]).unwrap()).unwrap();
    shown["dates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["date"] == date.to_string())
        .unwrap()
        .clone()
}

fn ticked(dates: &[Date]) -> ArchiveScope {
    ArchiveScope::Dates {
        dates: dates.iter().map(ToString::to_string).collect(),
        what: ArchiveWhat::All,
    }
}

/// The Archive page's row of `date`.
fn page_row(state: &AppState, date: Date) -> Value {
    let shown = serde_json::to_value(page(state, |_| {}).unwrap()).unwrap();
    shown["dates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["date"] == date.to_string())
        .unwrap()
        .clone()
}

#[test]
fn an_old_date_is_archived_and_shown_without_its_pdfs() {
    let (_program, state, [old, recent, today]) = three_dates("app-archive");
    overview(&state, &old.to_string()).unwrap();
    let mut read = Vec::new();
    let shown =
        serde_json::to_value(page(&state, |progress| read.push(progress)).unwrap()).unwrap();
    assert_eq!(
        read.last(),
        Some(&Progress { done: 3, all: 3 }),
        "each date read is told"
    );
    let listed: Vec<&str> = shown["dates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["date"].as_str().unwrap())
        .collect();
    assert_eq!(
        listed,
        [today.to_string(), recent.to_string(), old.to_string()],
        "newest first"
    );
    assert!(shown["total_bytes"].as_u64().unwrap() > 0);
    let before = page_row(&state, old);
    assert_eq!(
        (
            &before["archived"],
            &before["orders"],
            &before["archive"]["pdfs"]
        ),
        (&Value::Bool(false), &Value::from(3), &Value::from(3)),
        "three orders; the input and the two group PDFs to delete, not the summary PDF"
    );
    assert_eq!(
        page_row(&state, today)["archive"],
        Value::Null,
        "today has no tick"
    );

    let asked = preview(&state, &ArchiveScope::OlderThan { days: 60 }).unwrap();
    assert_eq!(asked.dates, [old.to_string()]);
    assert_eq!(asked.pdfs, 3);
    let all = preview(&state, &ticked(&[old, recent, today])).unwrap();
    assert_eq!(
        all.dates,
        [old.to_string(), recent.to_string()],
        "today is passed over"
    );

    let steps = std::sync::Mutex::new(Vec::new());
    let done = archive_dates(&state, &ticked(&[old]), &|step| {
        steps
            .lock()
            .unwrap()
            .push((step.date, step.number, step.of));
    })
    .unwrap();
    assert_eq!(done.archived, [old.to_string()]);
    assert!(done.left.is_empty());
    assert_eq!(*steps.lock().unwrap(), [(old.to_string(), 1, 1)]);

    let after = page_row(&state, old);
    assert_eq!(
        (&after["archived"], &after["archive"]),
        (&Value::Bool(true), &Value::Null)
    );
    assert!(after["size_bytes"].as_u64() < before["size_bytes"].as_u64());
    assert_eq!(panel_row(&state, old)["archived"], true);
    let shown = serde_json::to_value(overview(&state, &old.to_string()).unwrap()).unwrap();
    assert_eq!(shown["archived"], true);
    assert_eq!(
        shown["problems"],
        serde_json::json!([]),
        "no missing input is named"
    );
    assert_eq!(shown["batches"][0]["pdfs"][0]["problem"], "deleted");
    assert_eq!(
        revert(&state, &old.to_string(), BatchId::new(1), None),
        Err(ARCHIVED.to_string())
    );
    assert!(
        preview(&state, &ticked(&[old])).unwrap().dates.is_empty(),
        "archived already"
    );
}

#[test]
fn delete_output_pdfs_keeps_the_input_pdfs_and_the_date_says_so() {
    let (_program, state, [_, recent, _]) = three_dates("app-archive-outputs");
    let day = recent.to_string();
    let before = page_row(&state, recent);
    assert_eq!(
        (&before["outputs"]["pdfs"], &before["outputs_removed"]),
        (&Value::from(2), &Value::Bool(false)),
        "the two group PDFs: not the input PDF, nor the summary PDF an older save wrote"
    );
    assert_eq!(
        (&before["input_pdfs"], &before["output_pdfs"]),
        (&Value::from(1), &Value::from(2))
    );
    assert!(
        before["other_bytes"].as_u64() > Some(0),
        "the summary PDF is other"
    );
    assert!(before["input_bytes"].as_u64() > Some(0) && before["output_bytes"].as_u64() > Some(0));
    assert!(before["data_bytes"].as_u64() > Some(0));
    let parts: u64 = ["input_bytes", "output_bytes", "data_bytes", "other_bytes"]
        .iter()
        .map(|part| before[part].as_u64().unwrap())
        .sum();
    assert_eq!(
        Some(parts),
        before["size_bytes"].as_u64(),
        "the parts make the whole"
    );
    let outputs = ArchiveScope::Dates {
        dates: vec![day.clone()],
        what: ArchiveWhat::Outputs,
    };
    assert_eq!(preview(&state, &outputs).unwrap().pdfs, 2);
    let done = archive_dates(&state, &outputs, &|_| {}).unwrap();
    assert!(
        done.archived.is_empty() && done.left.is_empty(),
        "not archived"
    );

    let after = page_row(&state, recent);
    assert_eq!(
        (
            &after["archived"],
            &after["outputs_removed"],
            &after["outputs"]
        ),
        (&Value::Bool(false), &Value::Bool(true), &Value::Null)
    );
    assert_eq!(after["archive"]["pdfs"], 1, "the input PDF is left");
    assert_eq!(
        (
            &after["input_pdfs"],
            &after["output_pdfs"],
            &after["output_bytes"]
        ),
        (&Value::from(1), &Value::from(0), &Value::from(0))
    );
    let shown = serde_json::to_value(overview(&state, &day).unwrap()).unwrap();
    assert_eq!(shown["archived"], Value::Bool(false));
    assert_eq!(
        shown["batches"][0]["pdfs"][0]["problem"],
        Value::from("missing"),
        "not in the folder, and its made-up input is not the one the record hashes: no button"
    );
    assert!(
        preview(&state, &outputs).unwrap().dates.is_empty(),
        "no output PDF left"
    );
}

#[test]
fn read_only_archives_nothing() {
    let (_program, state, [old, ..]) = three_dates("app-archive-read-only");
    state
        .with_data(|data| {
            data.read_only = true;
            Ok(())
        })
        .unwrap();
    let refused = archive_dates(&state, &ticked(&[old]), &|_| {}).unwrap_err();
    assert_eq!(refused, crate::READ_ONLY);
    assert_eq!(panel_row(&state, old)["archived"], false);
}

#[test]
fn archive_after_days_is_written_and_removed_with_the_other_settings_kept() {
    let program = TempDir::new("app-archive-setting");
    let dir = program.path().join(DEFAULT_DATA_DIR);
    settings::set_data_dir(program.path(), &dir).unwrap();
    settings::set_theme(program.path(), Theme::Dark).unwrap();
    assert_eq!(settings::archive_after_days(program.path()).unwrap(), None);
    for days in [Some(60), Some(1), None] {
        settings::set_archive_after_days(program.path(), days).unwrap();
        assert_eq!(settings::archive_after_days(program.path()).unwrap(), days);
        assert_eq!(settings::theme(program.path()).unwrap(), Theme::Dark);
        assert_eq!(
            settings::data_dir(program.path()).unwrap(),
            Some(dir.clone())
        );
    }
    let written = fs::read_to_string(program.path().join(settings::APP_FILE)).unwrap();
    assert!(!written.contains("archive_after_days"), "{written}");
}
