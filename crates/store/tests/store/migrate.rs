//! The migration of a date to this copy's schema: which dates are behind, a date written
//! again with the shops of its inputs, and the dates it leaves as they are.

use std::fs;

use jiff::civil::date;
use packing_engine::ids::PdfId;
use packing_store::{
    DAY_TOML, DAY_TOML_SCHEMA, DateFiles, DateFolder, ORDERS_CSV, StoreError, migrate_date,
    stale_dates, unseal,
};
use sha2::{Digest, Sha256};

use crate::common::*;

/// `folder`'s `day.toml` as an earlier copy wrote it: schema 3.0, no `shops`, sealed again.
fn written_by_3_0(folder: &DateFolder) {
    let path = folder.dir().join(DAY_TOML);
    let text = fs::read_to_string(&path).unwrap();
    let (body, _) = unseal(&text).unwrap();
    let old: String = body
        .replace("schema = \"3.1\"", "schema = \"3.0\"")
        .lines()
        .filter(|line| !line.starts_with("shops = "))
        .map(|line| format!("{line}\n"))
        .collect();
    let seal = format!("{:x}", Sha256::digest(old.as_bytes()));
    fs::write(&path, format!("{old}# sha256: {seal}\n")).unwrap();
}

fn day_text(folder: &DateFolder) -> String {
    fs::read_to_string(folder.dir().join(DAY_TOML)).unwrap()
}

#[test]
fn a_date_of_an_older_y_is_listed_and_one_of_this_y_is_not() {
    let (data, folder) = date_folder("migrate-list");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    written_by_3_0(&folder);
    let stale = stale_dates(data.path()).unwrap();
    assert_eq!(stale.len(), 1);
    assert_eq!(
        (stale[0].date, stale[0].schema.as_str()),
        (date(2026, 10, 7), "3.0")
    );
}

#[test]
fn a_date_without_day_toml_or_of_another_x_is_not_listed() {
    let (data, folder) = date_folder("migrate-skip");
    fs::create_dir_all(folder.dir()).unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    fs::write(folder.dir().join(DAY_TOML), "schema = \"2.0\"\n").unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
    fs::write(folder.dir().join(DAY_TOML), "schema = \"4.0\"\n").unwrap();
    assert_eq!(stale_dates(data.path()).unwrap(), []);
}

#[test]
fn an_older_date_reads_with_the_shops_of_its_orders() {
    let (_data, folder) = date_folder("migrate-read");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    written_by_3_0(&folder);
    let files = DateFiles::read(&folder, false).unwrap();
    assert!(files.damage().is_none(), "{:?}", files.damage());
    assert_eq!(
        files.day().input_shops[&PdfId::new(1)],
        ["Toko Alfa".to_string()]
    );
}

#[test]
fn migrating_writes_the_date_as_this_copy_does_and_nothing_else_changes() {
    let (data, folder) = date_folder("migrate-run");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    let current = day_text(&folder);
    let orders = fs::read(folder.dir().join(ORDERS_CSV)).unwrap();
    written_by_3_0(&folder);
    migrate_date(data.path(), date(2026, 10, 7)).unwrap();
    assert_eq!(day_text(&folder), current);
    assert!(current.contains(&format!("schema = \"{DAY_TOML_SCHEMA}\"")));
    assert!(current.contains("shops = [\"Toko Alfa\"]"));
    assert_eq!(fs::read(folder.dir().join(ORDERS_CSV)).unwrap(), orders);
    assert_eq!(stale_dates(data.path()).unwrap(), []);
}

#[test]
fn a_date_whose_orders_were_changed_outside_the_program_is_not_migrated() {
    let (data, folder) = date_folder("migrate-edited");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    written_by_3_0(&folder);
    let orders = folder.dir().join(ORDERS_CSV);
    let edited = fs::read_to_string(&orders)
        .unwrap()
        .replace("Toko Alfa", "Toko Beta");
    fs::write(&orders, &edited).unwrap();
    let before = day_text(&folder);
    let error = migrate_date(data.path(), date(2026, 10, 7)).unwrap_err();
    assert!(matches!(error, StoreError::FilesChanged), "{error:?}");
    assert_eq!(day_text(&folder), before);
    assert_eq!(fs::read_to_string(&orders).unwrap(), edited);
    assert_eq!(stale_dates(data.path()).unwrap().len(), 1);
}
