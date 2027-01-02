//! The migration of a date to this copy's schema: which dates are behind, a 3.2 and a 4.0 date
//! written again as the six files, and the dates it leaves as they are.

use std::fs;
use std::path::Path;

use jiff::civil::date;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::LeftOutReason;
use packing_store::{
    CHECKSUM_TOML, DAY_TOML, DateFolder, LABEL_PAGES_CSV, ORDER_CONTENTS_CSV, ORDER_CONTENTS_TOML,
    ORDERS_CSV, OperationKind, PAGES_CSV, PROBLEMS_TOML, SUMMARY_TOML, StoreError, migrate_date,
    open_date, read_older, stale_dates,
};

use crate::common::*;

/// A file of a date as files.md showed it: `v3/` for 3.2, `v4_0/` for 4.0, LF line ends.
fn design(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/store/expected")
        .join(name);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// `folder` holding the date as 3.2 wrote it: `day.toml`, `orders.csv`, `order-contents.toml`.
fn written_by_3_2(folder: &DateFolder) {
    fs::create_dir_all(folder.dir()).unwrap();
    for name in [DAY_TOML, ORDERS_CSV, ORDER_CONTENTS_TOML] {
        fs::write(folder.dir().join(name), design(&format!("v3/{name}"))).unwrap();
    }
}

/// `folder` holding the date as 4.0 wrote it: its rules in the words of then, its pages in `pages.csv`.
fn written_by_4_0(folder: &DateFolder) {
    fs::create_dir_all(folder.dir()).unwrap();
    for name in [DAY_TOML, PAGES_CSV, CHECKSUM_TOML] {
        fs::write(folder.dir().join(name), design(&format!("v4_0/{name}"))).unwrap();
    }
    for name in [ORDER_CONTENTS_CSV, PROBLEMS_TOML, SUMMARY_TOML] {
        fs::write(folder.dir().join(name), design(name)).unwrap();
    }
}

fn names(folder: &DateFolder) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder.dir())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn text(folder: &DateFolder, name: &str) -> String {
    fs::read_to_string(folder.dir().join(name)).unwrap()
}

#[test]
fn the_dates_of_3_2_and_4_0_are_listed_and_one_of_this_format_is_not() {
    let (data, folder) = date_folder("migrate-list");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    written_by_3_2(&DateFolder::new(data.path(), date(2026, 10, 8)));
    written_by_4_0(&DateFolder::new(data.path(), date(2026, 10, 9)));
    let stale: Vec<_> = (stale_dates(data.path()).unwrap().into_iter())
        .map(|one| (one.date, one.schema))
        .collect();
    assert_eq!(
        stale,
        [
            (date(2026, 10, 8), "3.2".to_string()),
            (date(2026, 10, 9), "4.0".to_string())
        ]
    );
}

#[test]
fn a_date_without_day_toml_or_of_another_x_is_not_listed() {
    let (data, folder) = date_folder("migrate-skip");
    fs::create_dir_all(folder.dir()).unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    fs::write(folder.dir().join(DAY_TOML), "schema = \"2.0\"\n").unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    fs::write(folder.dir().join(DAY_TOML), "schema = \"4.1\"\n").unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
}

#[test]
fn an_older_date_reads_with_every_value_its_files_saved() {
    let (_data, folder) = date_folder("migrate-read");
    written_by_3_2(&folder);
    let day = read_older(&folder).unwrap();
    assert_eq!(day.input_shops[&PdfId::new(1)], ["Toko Alfa".to_string()]);
    let live = &day.live[&BatchId::FIRST];
    assert_eq!(live.saved.orders.len(), 3);
    assert_eq!(live.saved.orders[2].shop, None);
    assert_eq!(live.sent.get("A"), Some(&time("2026-10-07T09:14:00+07:00")));
    assert!(live.printed.contains("A") && !live.printed.contains("Z"));
    assert_eq!(
        live.saved.sort_rule.label_order,
        Some(LabelOrder::legacy()),
        "a rule saved with no label order keeps the order it sorted by"
    );
    let kept = LeftOutReason::Repeat {
        pdf: PdfId::new(1),
        page_start: 1,
    };
    assert_eq!(live.saved.left_out[0].reason, kept);
    assert!(
        live.saved.warnings.is_empty(),
        "3.2 kept its warnings as sentences only"
    );
}

#[test]
fn migrating_writes_the_six_files_and_takes_the_old_two_away() {
    let (data, folder) = date_folder("migrate-run");
    written_by_3_2(&folder);
    let before = read_older(&folder).unwrap();
    migrate_date(data.path(), date(2026, 10, 7)).unwrap();
    assert_eq!(
        names(&folder),
        [
            CHECKSUM_TOML,
            DAY_TOML,
            LABEL_PAGES_CSV,
            ORDER_CONTENTS_CSV,
            PROBLEMS_TOML,
            SUMMARY_TOML
        ]
    );
    for name in [DAY_TOML, LABEL_PAGES_CSV, ORDER_CONTENTS_CSV] {
        assert_eq!(
            text(&folder, name),
            design(name),
            "{name} as files.md shows it"
        );
    }
    let problems = text(&folder, PROBLEMS_TOML);
    assert!(problems.contains("type = \"repeat\"") && !problems.contains("qty_total_differs"));

    let opened = open_date(&folder).unwrap();
    let files = &opened.files;
    assert!(files.damage().is_none() && files.changed().is_empty() && files.writable());
    assert_eq!(files.day(), &before, "every value read is kept");
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    assert!(no_change_left(&folder));
}

/// Every value, the rules in the words of today, before the migration and after it; no input PDF is
/// there.
#[test]
fn a_date_of_4_0_reads_and_is_written_with_its_rules_in_the_words_of_today() {
    let (data, folder) = date_folder("migrate-4-0");
    written_by_4_0(&folder);
    let before = read(&folder);
    assert!(before.damage().is_none() && before.changed().is_empty() && before.writable());
    assert_eq!(read_older(&folder).unwrap(), *before.day());

    migrate_date(data.path(), date(2026, 10, 7)).unwrap();
    let written = [
        CHECKSUM_TOML,
        DAY_TOML,
        LABEL_PAGES_CSV,
        ORDER_CONTENTS_CSV,
        PROBLEMS_TOML,
        SUMMARY_TOML,
    ];
    assert_eq!(names(&folder), written);
    for name in written {
        assert_eq!(text(&folder, name), design(name), "{name}");
    }
    let after = read(&folder);
    assert!(after.damage().is_none() && after.changed().is_empty() && after.writable());
    assert_eq!(after.day(), before.day());
    assert!(no_change_left(&folder));
}

#[test]
fn a_rule_of_4_0_keeps_what_was_no_filter_and_takes_the_new_names_of_its_order() {
    let (data, folder) = date_folder("migrate-4-0-rules");
    written_by_4_0(&folder);
    let older = text(&folder, DAY_TOML)
        .replace("name contains \"sepatu\"", "name has \"sepatu\"")
        .replace("order_content asc", "variation desc\", \"line_quantity asc");
    fs::write(folder.dir().join(DAY_TOML), older).unwrap();
    migrate_date(data.path(), date(2026, 10, 7)).unwrap();
    let day = text(&folder, DAY_TOML);
    for kept in [
        "filter = 'name has \"sepatu\"'",
        "order_by = [\"content_orders desc\", \"variant desc\", \"quantity asc\"]",
    ] {
        assert!(day.contains(kept), "{kept} in {day}");
    }
}

/// A mark on a date of 4.0, which the owner did not migrate yet.
#[test]
fn any_change_of_a_date_of_4_0_leaves_it_in_this_format() {
    let (_data, folder) = date_folder("mark-4-0");
    written_by_4_0(&folder);
    let mut files = read(&folder);
    let mut next = files.day().clone();
    next.set_printed(BatchId::FIRST, "Z", true).unwrap();
    files.change(OperationKind::Mark, next.clone()).unwrap();
    assert!(!folder.dir().join(PAGES_CSV).exists());
    let again = read(&folder);
    assert!(again.damage().is_none() && again.changed().is_empty());
    assert_eq!(again.day(), &next);
}

#[test]
fn what_is_wrong_with_a_date_of_4_0_names_its_own_file() {
    let (data, folder) = date_folder("damage-4-0");
    written_by_4_0(&folder);
    let pages = folder.dir().join(PAGES_CSV);
    fs::write(&pages, "broken\n").unwrap();
    let files = read(&folder);
    assert_eq!(files.damage().unwrap().file, PAGES_CSV);
    assert_eq!(files.changed()[0].file, PAGES_CSV);
    fs::remove_file(&pages).unwrap();
    assert!(!read(&folder).writable());
    match migrate_date(data.path(), date(2026, 10, 7)) {
        Err(StoreError::Rejected(why)) => assert!(why.starts_with("pages.csv is missing"), "{why}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_date_whose_orders_were_changed_outside_the_program_is_migrated_as_it_is() {
    let (data, folder) = date_folder("migrate-edited");
    written_by_3_2(&folder);
    let orders = folder.dir().join(ORDERS_CSV);
    let edited = fs::read_to_string(&orders)
        .unwrap()
        .replace("Toko Alfa", "Toko Beta");
    fs::write(&orders, &edited).unwrap();
    migrate_date(data.path(), date(2026, 10, 7)).unwrap();
    assert!(text(&folder, LABEL_PAGES_CSV).contains("Toko Beta"));
    assert_eq!(stale_dates(data.path()).unwrap(), []);
}

#[test]
fn a_date_missing_one_of_its_files_is_not_migrated_and_nothing_changes() {
    let (data, folder) = date_folder("migrate-missing");
    written_by_3_2(&folder);
    fs::remove_file(folder.dir().join(ORDER_CONTENTS_TOML)).unwrap();
    let refused = migrate_date(data.path(), date(2026, 10, 7));
    assert!(
        matches!(refused, Err(StoreError::Rejected(_))),
        "{refused:?}"
    );
    assert_eq!(names(&folder), [DAY_TOML, ORDERS_CSV]);
    assert!(no_change_left(&folder));
}
