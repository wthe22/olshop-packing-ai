//! The migration of a date of 3.2 with its inputs read: a date whose inputs are gone is migrated
//! from its files alone; one whose input is another file than saved is left, its name said, and
//! nothing of it changes.

use std::path::Path;

use jiff::civil::Date;
use packing_batch::{CheckRequest, migrate_date};
use packing_store::{DAY_TOML, ORDER_CONTENTS_TOML, ORDERS_CSV, PAGES_CSV, read_older};

use super::*;

/// The store's design fixture of a date of 3.2, for 2026-10-07.
fn v3(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../store/tests/store/expected/v3")
        .join(name);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

fn written_by_3_2(data: &Path) -> DateFolder {
    let folder = DateFolder::new(data, date(2026, 10, 7));
    testkit::written_by_3_2(folder.dir());
    folder
}

impl Day {
    fn migrate(&self, date: Date) -> Result<(), BatchError> {
        let (progress, _) = mpsc::channel();
        let request = CheckRequest {
            worker: &self.worker,
            workflows: &self.workflows,
            accounts: &self.accounts,
            progress,
            cancel: Default::default(),
        };
        migrate_date(&request, self.folder.data_dir(), date).map(|after| assert!(after.is_empty()))
    }
}

#[test]
fn a_date_whose_inputs_are_gone_is_migrated_from_its_files_alone() {
    let Some(day) = day("batch-migrate-files") else {
        return skipped();
    };
    let folder = written_by_3_2(day.folder.data_dir());
    let before = read_older(&folder).unwrap();
    day.migrate(folder.date()).unwrap();
    let opened = DateFiles::read(&folder).unwrap();
    assert!(opened.writable() && opened.changed().is_empty());
    assert_eq!(opened.day(), &before, "every value its files saved");
    assert!(!folder.dir().join(ORDERS_CSV).exists());
    assert!(folder.dir().join(PAGES_CSV).exists());
}

#[test]
fn a_date_whose_input_is_another_file_is_left_with_its_name_and_nothing_changes() {
    let Some(day) = day("batch-migrate-other-input") else {
        return skipped();
    };
    let folder = written_by_3_2(day.folder.data_dir());
    let older = read_older(&folder).unwrap();
    let input = &older.live[&BatchId::FIRST].saved.inputs[0];
    let path = input_path(&folder, BatchId::FIRST, input.pdf, &input.sha256);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    // Two pages, where the date saved four.
    fs::copy(testdata(INPUTS[1]), &path).unwrap();
    let result = day.migrate(folder.date());
    let Err(BatchError::PageCount { file, saved, now }) = result else {
        panic!("an input of other pages is migrated: {result:?}");
    };
    assert_eq!((file.as_str(), saved), (input.filename.as_str(), 4));
    assert_ne!(now, 4);
    for name in [DAY_TOML, ORDERS_CSV, ORDER_CONTENTS_TOML] {
        assert_eq!(
            fs::read_to_string(folder.dir().join(name)).unwrap(),
            v3(name)
        );
    }
    assert!(!folder.dir().join(PAGES_CSV).exists(), "nothing written");
}
