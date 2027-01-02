//! A change stopped where the steps of `commit.rs` do not reach: a date's first save before its
//! switch, a save with the check's findings after it, a working folder half deleted, and a file of
//! the date open in Excel.

use std::fs;

use packing_engine::ids::BatchId;
use packing_engine::record::{FindingKind, SavedFinding};
use packing_store::{
    DAY_TOML, DateFiles, DateFolder, LABEL_PAGES_CSV, PAGES_CSV, PROBLEMS_TOML, REPLACED,
    discard_unfinished, finish_unfinished, open_date, reopen_unfinished, unfinished, working_dir,
};

use crate::commit::{Stop, amend_noting, amended, left, make_outputs_of, saved_date};
use crate::common::*;

/// The date's first save, stopped once the date's files were kept: it had none, so an empty
/// `day.toml` stands for them, and a file beside it was cut short.
fn first_save_kept(folder: &DateFolder) -> String {
    let saved = batch(1, outputs(1));
    let files = read(folder);
    let work = files.begin(save_operation(&files, &saved, false)).unwrap();
    write_outputs(work.dir(), &saved, "one");
    let kept = work.dir().join(REPLACED);
    fs::create_dir_all(&kept).unwrap();
    fs::write(kept.join(DAY_TOML), "").unwrap();
    fs::write(kept.join("label-pages.csv.tmp"), "pdf_id,pa").unwrap();
    left(folder).name
}

#[test]
fn a_first_save_stopped_before_the_switch_is_discarded_or_resumed() {
    let (_data, folder) = date_folder("first-kept-discarded");
    let name = first_save_kept(&folder);
    discard_unfinished(folder.data_dir(), &name).unwrap();
    assert!(no_change_left(&folder));
    let there = fs::read_dir(folder.dir()).map_or(0, Iterator::count);
    assert_eq!(there, 0, "the date is as it was: nothing in it");

    let (_data, folder) = date_folder("first-kept-resumed");
    let name = first_save_kept(&folder);
    let (work, operation) = reopen_unfinished(folder.data_dir(), &name).unwrap();
    let next = operation.next_day().unwrap();
    let after = read(&folder).commit(&work, next.clone()).unwrap();
    assert!(after.is_empty(), "{after:?}");
    let opened = open_date(&folder).unwrap();
    assert_eq!(opened.files.day(), &next);
    assert!(opened.files.damage().is_none() && opened.outputs.is_empty());
    assert!(!folder.dir().join("label-pages.csv.tmp").exists());
    assert!(no_change_left(&folder));
}

/// A save the program of 4.0 began, stopped before its switch and after it, then resumed by this one.
#[test]
fn a_save_an_older_version_began_is_resumed() {
    for switched in [false, true] {
        let (_data, folder) = date_folder(&format!("older-save-{switched}"));
        let saved = batch(1, outputs(1));
        let mut operation = save_operation(&read(&folder), &saved, false);
        let want = operation.next_day().unwrap();
        in_format_4_0(&mut operation.records);
        let work = read(&folder).begin(operation).unwrap();
        assert!(
            work.dir().join(PAGES_CSV).is_file(),
            "as it was written then"
        );
        make_outputs_of(&work, &saved);
        let name = left(&folder).name;
        if switched {
            let kept = work.dir().join(REPLACED);
            fs::create_dir_all(&kept).unwrap();
            fs::create_dir_all(folder.dir()).unwrap();
            fs::write(kept.join(DAY_TOML), "").unwrap();
            fs::rename(work.dir().join(DAY_TOML), folder.dir().join(DAY_TOML)).unwrap();
            let finished = finish_unfinished(folder.data_dir(), &name).unwrap();
            assert!(finished.left_out.is_empty(), "{finished:?}");
        } else {
            let (work, operation) = reopen_unfinished(folder.data_dir(), &name).unwrap();
            assert_eq!(operation.next_day().unwrap(), want);
            assert_eq!(
                left(&folder).resume,
                Ok(()),
                "stopped here it is resumed again"
            );
            let after = read(&folder).commit(&work, want.clone()).unwrap();
            assert!(after.is_empty(), "{after:?}");
        }
        let opened = open_date(&folder).unwrap();
        assert_eq!(opened.files.day(), &want, "{switched}");
        assert!(opened.files.damage().is_none() && opened.files.changed().is_empty());
        assert!(opened.outputs.is_empty() && no_change_left(&folder));
        let there = |file: &str| folder.dir().join(file).exists();
        assert_eq!(
            (there(PAGES_CSV), there(LABEL_PAGES_CSV)),
            (switched, !switched)
        );
    }
}

#[test]
fn after_the_switch_a_save_with_findings_keeps_them() {
    for stop in [Stop::Switched, Stop::PartlyMoved] {
        let (_data, folder) = saved_date(&format!("findings-{stop:?}"));
        let finding = SavedFinding {
            kind: FindingKind::new("missing"),
            pdf: None,
            page: None,
            order_id: None,
            group: Some("A".to_string()),
            answer: None,
            text: "Group PDF A: a page that was saved is missing.".to_string(),
        };
        let next = amend_noting(&folder, stop, vec![finding]);
        finish_unfinished(folder.data_dir(), &left(&folder).name).unwrap();
        let opened = open_date(&folder).unwrap();
        assert!(opened.files.changed().is_empty(), "{stop:?}");
        let errors = |files: &DateFiles| files.day().live[&BatchId::FIRST].saved.errors.len();
        assert_eq!(errors(&opened.files), 1, "{stop:?}");
        assert_eq!(opened.files.day(), &next, "{stop:?}");
        let problems = fs::read_to_string(folder.dir().join(PROBLEMS_TOML)).unwrap();
        assert!(problems.contains("\"missing\""), "{stop:?}");
    }
}

#[test]
fn a_finished_change_whose_working_folder_was_half_deleted_is_not_asked_about() {
    let (_data, folder) = saved_date("half-deleted");
    let done = working_dir(folder.data_dir()).join(format!("{}_1.done", folder.date()));
    fs::create_dir_all(done.join(REPLACED)).unwrap();
    fs::write(done.join(REPLACED).join(DAY_TOML), "").unwrap();
    assert!(unfinished(folder.data_dir()).unwrap().is_empty());
    assert!(!done.exists(), "what is left of it goes");
}

#[cfg(windows)]
#[test]
fn a_file_of_the_date_open_in_excel_stops_the_save_before_the_switch_and_is_named() {
    use std::os::windows::fs::OpenOptionsExt;

    use packing_store::{LABEL_PAGES_CSV, StoreError};

    const SHARE_READ: u32 = 1;
    let (_data, folder) = saved_date("open-in-excel");
    let before = read(&folder).day().clone();
    let mut files = read(&folder);
    let smaller = amended();
    let operation = save_operation(&files, &smaller, true);
    let next = operation.next_day().unwrap();
    let work = files.begin(operation).unwrap();
    write_outputs(work.dir(), &smaller, "two");
    let pages = folder.dir().join(LABEL_PAGES_CSV);
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ)
        .open(&pages)
        .unwrap();
    match files.commit(&work, next) {
        Err(StoreError::FileInUse { path }) => assert_eq!(path, pages),
        other => panic!("{other:?}"),
    }
    drop(held);
    assert!(!left(&folder).switched);
    discard_unfinished(folder.data_dir(), &left(&folder).name).unwrap();
    let opened = open_date(&folder).unwrap();
    assert_eq!(opened.files.day(), &before);
    assert!(opened.files.changed().is_empty() && opened.outputs.is_empty());
}
