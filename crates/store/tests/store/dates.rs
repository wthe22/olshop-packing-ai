//! The dates of the data folder: the list, the seals of their `day.toml`, the newest batch's rule,
//! data of older versions, and dates that open again as they were.

use std::fs;

use jiff::civil::date;
use packing_engine::ids::BatchId;
use packing_engine::record::BatchSaved;
use packing_store::{
    DAY_TOML, DateFolder, OlderData, OlderVersion, Settled, date_seals, dates, newest_batch_rule,
    older_data, open_date,
};
use testkit::TempDir;

use crate::common::{batch, commit_batch, input_file, outputs, second};

fn commit(data: &TempDir, day: i8, saved: BatchSaved) {
    let folder = DateFolder::new(data.path(), date(2026, 10, day));
    commit_batch(&folder, saved, false, "made up");
}

#[test]
fn the_dates_are_the_folders_named_as_a_date() {
    let data = TempDir::new("dates");
    assert!(dates(data.path()).unwrap().is_empty());
    assert!(date_seals(data.path()).unwrap().is_empty());
    commit(&data, 8, batch(1, outputs(1)));
    for other in [
        "2026-10-06",
        "2026-10-7",
        "2026-13-01",
        "Toko Contoh",
        "labels",
    ] {
        fs::create_dir_all(data.path().join(other)).unwrap();
    }
    fs::write(data.path().join("2026-10-09"), b"a file, not a folder").unwrap();
    assert_eq!(
        dates(data.path()).unwrap(),
        [date(2026, 10, 6), date(2026, 10, 8)]
    );
    let seals = date_seals(data.path()).unwrap();
    assert_eq!(seals[&date(2026, 10, 6)], None, "no day.toml yet");
    let eighth = fs::read_to_string(data.path().join("2026-10-08").join(DAY_TOML)).unwrap();
    let last = eighth.lines().last().unwrap();
    assert_eq!(
        seals[&date(2026, 10, 8)].as_deref(),
        last.strip_prefix("# sha256: ")
    );
}

#[test]
fn the_newest_batchs_rule_is_found_on_whichever_date_it_was_saved() {
    let data = TempDir::new("newest-rule");
    assert_eq!(newest_batch_rule(data.path()).unwrap(), None);
    let save = |day: i8, mut saved: BatchSaved, rule: &str| {
        saved.sort_rule.name = rule.into();
        commit(&data, day, saved);
    };
    save(6, batch(1, outputs(1)), "lama");
    save(7, batch(1, outputs(1)), "default");
    save(7, second(), "harian");
    fs::create_dir_all(data.path().join("2026-10-08")).unwrap();
    let damaged = data.path().join("2026-10-09");
    fs::create_dir_all(&damaged).unwrap();
    fs::write(damaged.join(DAY_TOML), b"not a day\n").unwrap();
    assert_eq!(
        newest_batch_rule(data.path()).unwrap().as_deref(),
        Some("harian"),
        "a later date with no batch, or a damaged one, is passed over"
    );
}

#[test]
fn data_of_older_versions_is_named_and_left_as_it_is() {
    let data = TempDir::new("older");
    assert!(older_data(data.path()).unwrap().is_empty());
    commit(&data, 7, batch(1, outputs(1)));
    fs::create_dir_all(data.path().join("labels").join("2026-10-07")).unwrap();
    fs::write(data.path().join("state.json"), b"{}").unwrap();
    fs::create_dir_all(data.path().join("Toko Alfa")).unwrap();
    fs::write(data.path().join("Toko Alfa").join("settings.toml"), b"").unwrap();
    let beta = data.path().join("Toko Beta").join("2026-10-07");
    fs::create_dir_all(&beta).unwrap();
    fs::write(beta.join("journal.jsonl"), b"").unwrap();
    fs::create_dir_all(data.path().join("Toko Gamma").join("2026-10-07")).unwrap();
    fs::create_dir_all(data.path().join("2026-10-07").join("output")).unwrap();
    assert_eq!(
        older_data(data.path()).unwrap(),
        [
            OlderData {
                version: OlderVersion::V0_1,
                names: vec!["labels".into(), "state.json".into()],
            },
            OlderData {
                version: OlderVersion::V0_4,
                names: vec!["Toko Alfa".into(), "Toko Beta".into()],
            },
            OlderData {
                version: OlderVersion::V0_7,
                names: vec!["2026-10-07".into()],
            },
        ],
        "a folder with neither settings nor a journal is no workspace; a date with output/ is of v0.7"
    );
    assert_eq!(dates(data.path()).unwrap(), [date(2026, 10, 7)]);
}

/// Two dates written, opened, then opened again: the same day, nothing written.
#[test]
fn each_date_opens_again_as_it_was_saved() {
    let data = TempDir::new("reopen");
    let folder = |day: i8| DateFolder::new(data.path(), date(2026, 10, day));
    commit(&data, 7, batch(1, outputs(1)));
    commit(&data, 8, batch(1, outputs(1)));
    commit(&data, 8, second());
    for (day, number) in [(7, 1), (8, 1), (8, 2)] {
        input_file(&folder(day), number);
    }
    assert_eq!(
        dates(data.path()).unwrap(),
        [date(2026, 10, 7), date(2026, 10, 8)]
    );

    for day in [7, 8] {
        let first = open_date(&folder(day), false).unwrap();
        assert!(first.files.damage().is_none() && first.files.changed().is_empty());
        assert!(!first.archived && first.outputs.is_empty(), "day {day}");
        let day_toml = fs::read_to_string(folder(day).dir().join(DAY_TOML)).unwrap();
        assert!(day_toml.starts_with(&format!("schema = \"3.0\"\ndate = \"2026-10-0{day}\"\n")));

        let again = open_date(&folder(day), false).unwrap();
        assert_eq!(again.files.day(), first.files.day(), "day {day}");
        assert_eq!(again.settled, Settled::Nothing);
        assert_eq!(
            fs::read_to_string(folder(day).dir().join(DAY_TOML)).unwrap(),
            day_toml
        );
    }
    let live = |day: i8| {
        let opened = open_date(&folder(day), false).unwrap();
        opened.files.day().live.keys().copied().collect::<Vec<_>>()
    };
    assert_eq!(live(7), [BatchId::new(1)]);
    assert_eq!(
        live(8),
        [BatchId::new(1), BatchId::new(2)],
        "each date counts its batches from 1"
    );
}
