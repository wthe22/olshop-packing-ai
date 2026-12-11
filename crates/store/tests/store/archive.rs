//! Archive: a date's PDFs deleted, the live inputs last, everything else kept; the dates refused;
//! an archived date told from its folder; the size of a folder.

use std::fs;
use std::path::Path;

use jiff::civil::{Date, date};
use packing_engine::ids::{BatchId, PdfId};
use packing_store::{
    ArchiveWhat, DAY_TOML, DateFolder, DateSizes, NotArchivable, StoreError, Summaries, archive,
    date_sizes, folder_size, holds_pdf, input_path, is_archived, is_input_name, open_date,
    outputs_removed, plan_archive,
};

use crate::common::*;

const TODAY: Date = date(2026, 11, 27);

/// The input of batch 1 as the record names it.
fn input_name(folder: &DateFolder) -> String {
    let path = input_path(folder, BatchId::new(1), PdfId::new(1), &sha('a'));
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// Batch 1 saved on 2026-10-07 with its input, its outputs, a reprint, the summaries made on
/// request, an owner's note and an update folder holding a PDF.
fn saved_date(tag: &str) -> (testkit::TempDir, DateFolder) {
    let (data, folder) = date_folder(tag);
    let dir = folder.dir().to_path_buf();
    commit_batch(&folder, batch(1, outputs(1)), false, "first");
    for name in [
        input_name(&folder).as_str(),
        "R1 x3.pdf",
        "Day Summary.pdf",
        "1 Summary - Toko Alfa.pdf",
    ] {
        fs::write(dir.join(name), b"%PDF made up").unwrap();
    }
    fs::write(dir.join("notes.txt"), b"the owner's").unwrap();
    fs::create_dir_all(dir.join("update-0.8.0")).unwrap();
    fs::write(dir.join("update-0.8.0").join("1 Summary.pdf"), b"kept").unwrap();
    open_date(&folder, false).unwrap();
    (data, folder)
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn refusal(folder: &DateFolder, today: Date) -> Option<NotArchivable> {
    match plan_archive(folder, today, ArchiveWhat::All) {
        Ok(_) => None,
        Err(StoreError::NotArchivable(reason)) => Some(reason),
        Err(error) => panic!("{error}"),
    }
}

#[test]
fn archive_deletes_every_pdf_of_the_date_and_keeps_the_rest() {
    let (_data, folder) = saved_date("archive");
    let dir = folder.dir();
    let input = input_name(&folder);
    let plan = plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap();
    let planned: Vec<&str> = plan.pdfs.iter().map(|pdf| pdf.name.as_str()).collect();
    assert_eq!(planned.len(), 7);
    assert_eq!(planned.last(), Some(&input.as_str()), "the input goes last");
    assert_eq!(
        plan.bytes(),
        plan.pdfs.iter().map(|pdf| pdf.bytes).sum::<u64>()
    );

    let done = archive(plan);
    assert!(done.archived);
    assert!(done.left.is_empty());
    assert_eq!(done.deleted.len(), 7);
    assert_eq!(
        names(dir),
        [
            "day.toml",
            "notes.txt",
            "order-contents.toml",
            "orders.csv",
            "update-0.8.0"
        ]
    );
    assert!(dir.join("update-0.8.0").join("1 Summary.pdf").is_file());

    let opened = open_date(&folder, false).unwrap();
    assert!(opened.archived);
    assert!(
        opened.inputs.is_empty() && opened.outputs.is_empty(),
        "nothing is missing"
    );
    assert_eq!(refusal(&folder, TODAY), Some(NotArchivable::Archived));
}

#[test]
fn output_pdfs_only_keeps_the_label_pdfs_and_the_date_is_not_archived() {
    let (_data, folder) = saved_date("archive-outputs");
    let dir = folder.dir();
    let input = input_name(&folder);
    let opened = open_date(&folder, false).unwrap();
    assert!(!outputs_removed(dir, opened.files.day()));

    let pdf = b"%PDF made up".len() as u64;
    let counts = date_sizes(dir).unwrap();
    assert_eq!(
        (counts.inputs, counts.outputs, counts.input_bytes),
        (1, 6, pdf),
        "the update folder's PDF is not counted"
    );
    assert!(counts.output_bytes > 0);
    assert!(
        counts.data_bytes > 0,
        "day.toml, orders.csv and order-contents.toml"
    );
    let data = counts.data_bytes;
    let plan = plan_archive(&folder, TODAY, ArchiveWhat::Outputs).unwrap();
    assert_eq!(plan.pdfs.len(), 6, "every PDF but the label PDF");
    assert!(plan.pdfs.iter().all(|pdf| pdf.name != input));
    let done = archive(plan);
    assert!(!done.archived, "its label PDFs stay");
    assert!(dir.join(&input).is_file());
    assert!(
        names(dir)
            .iter()
            .all(|name| !name.ends_with(".pdf") || *name == input)
    );

    let opened = open_date(&folder, false).unwrap();
    assert!(!opened.archived);
    assert!(outputs_removed(dir, opened.files.day()));
    assert_eq!(
        date_sizes(dir).unwrap(),
        DateSizes {
            inputs: 1,
            outputs: 0,
            input_bytes: pdf,
            output_bytes: 0,
            data_bytes: data
        }
    );
    assert_eq!(
        plan_archive(&folder, TODAY, ArchiveWhat::Outputs)
            .err()
            .map(|e| e.to_string()),
        Some(StoreError::NotArchivable(NotArchivable::NoOutputs).to_string())
    );
    assert_eq!(
        refusal(&folder, TODAY),
        None,
        "it can still be archived whole"
    );
    archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    let opened = open_date(&folder, false).unwrap();
    assert!(
        !outputs_removed(dir, opened.files.day()),
        "archived, not only its outputs"
    );
}

#[test]
fn a_label_pdf_is_told_by_its_name() {
    assert!(is_input_name("1 Input 01 0123456789ab.pdf"));
    assert!(is_input_name("12 Input 03 abcdef012345.pdf"));
    assert!(!is_input_name("1 Summary.pdf"));
    assert!(!is_input_name("1-A Group.pdf"));
    assert!(!is_input_name("1 Input 01 0123456789ab.csv"));
    assert!(!is_input_name("x Input 01 0123456789ab.pdf"));
    assert!(!is_input_name("1 Input 01 not-a-hash.pdf"));
}

#[cfg(windows)]
#[test]
fn a_pdf_windows_refuses_to_delete_is_left_and_the_date_is_not_archived() {
    use std::os::windows::fs::OpenOptionsExt;

    let (_data, folder) = saved_date("archive-refused");
    let input = folder.dir().join(input_name(&folder));
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&input)
        .unwrap();
    let done = archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert_eq!(done.left, [input_name(&folder)]);
    assert_eq!(done.deleted.len(), 6, "the rest went on");
    assert!(!done.archived);
    assert_eq!(refusal(&folder, TODAY), None, "it can be archived again");

    drop(held);
    let again = archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert_eq!(again.deleted, [input_name(&folder)]);
    assert!(again.archived);
}

#[test]
fn today_a_partial_date_a_date_without_a_batch_and_a_damaged_one_are_not_archived() {
    let (_data, folder) = saved_date("archive-refusals");
    assert_eq!(refusal(&folder, folder.date()), Some(NotArchivable::Today));

    let partial = folder.dir().join(".partial");
    fs::create_dir_all(&partial).unwrap();
    assert_eq!(refusal(&folder, TODAY), Some(NotArchivable::Partial));
    fs::remove_dir_all(&partial).unwrap();
    assert_eq!(refusal(&folder, TODAY), None);

    commit_revert(&folder, 1);
    assert_eq!(refusal(&folder, TODAY), Some(NotArchivable::NoBatch));

    let empty = DateFolder::new(folder.dir().parent().unwrap(), date(2026, 10, 8));
    fs::create_dir_all(empty.dir()).unwrap();
    assert_eq!(refusal(&empty, TODAY), Some(NotArchivable::NoBatch));

    fs::write(empty.dir().join(DAY_TOML), b"schema = \"3.0\"\n").unwrap();
    assert_eq!(refusal(&empty, TODAY), Some(NotArchivable::Damaged));
}

#[test]
fn a_date_is_archived_when_none_of_its_live_inputs_is_there() {
    let data = testkit::TempDir::new("archived-table");
    let dir = data.path();
    fs::write(dir.join("1 Input 01 a.pdf"), b"").unwrap();
    let inputs = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    for (live, archived) in [
        (inputs(&[]), false),
        (inputs(&["1 Input 01 a.pdf"]), false),
        (inputs(&["1 Input 01 a.pdf", "2 Input 01 b.pdf"]), false),
        (inputs(&["2 Input 01 b.pdf"]), true),
        (inputs(&["2 Input 01 b.pdf", "3 Input 01 c.pdf"]), true),
    ] {
        assert_eq!(is_archived(dir, &live), archived, "{live:?}");
    }
}

#[test]
fn the_summaries_tell_the_archived_dates_from_their_folders() {
    let (data, folder) = saved_date("archive-summaries");
    let mut summaries = Summaries::default();
    archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert!(
        !summaries.archived(data.path(), folder.date()),
        "not before it is read"
    );
    summaries.take_in(data.path(), folder.date()).unwrap();
    assert!(summaries.archived(data.path(), folder.date()));
}

#[test]
fn a_folders_size_is_every_file_in_it_and_its_subfolders() {
    let data = testkit::TempDir::new("folder-size");
    let dir = data.path();
    assert_eq!(folder_size(&dir.join("not there")).unwrap(), 0);
    fs::write(dir.join("a.pdf"), [0u8; 100]).unwrap();
    fs::create_dir_all(dir.join("sub").join("deeper")).unwrap();
    fs::write(dir.join("sub").join("b.toml"), [0u8; 20]).unwrap();
    fs::write(dir.join("sub").join("deeper").join("c"), [0u8; 3]).unwrap();
    assert_eq!(folder_size(dir).unwrap(), 123);
}

#[test]
fn a_folder_holds_a_pdf_whatever_the_case_of_its_extension() {
    let dir = testkit::TempDir::new("holds-pdf");
    assert!(
        !holds_pdf(&dir.path().join("missing")).unwrap(),
        "no folder"
    );
    assert!(!holds_pdf(dir.path()).unwrap(), "an empty folder");
    fs::write(dir.path().join("day.toml"), "").unwrap();
    fs::create_dir(dir.path().join("notes.pdf")).unwrap();
    assert!(
        !holds_pdf(dir.path()).unwrap(),
        "a folder named like a PDF is not one"
    );
    fs::write(dir.path().join("1 Input 01 E731BBE96035.PDF"), "").unwrap();
    assert!(holds_pdf(dir.path()).unwrap());
}
