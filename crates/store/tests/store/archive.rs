//! Cleanup: a date's known PDFs deleted, the live inputs last, every other file kept; its output
//! PDFs only; the dates refused; a date whose PDFs were deleted told from its folder; the known
//! input PDFs; the size of a folder.

use std::fs;
use std::path::Path;

use jiff::civil::{Date, date};
use packing_engine::ids::{BatchId, PdfId};
use packing_store::{
    ArchiveWhat, DAY_TOML, DateFolder, DateRead, DateSizes, NotArchivable, StoreError, Summaries,
    archive, folder_size, holds_pdf, input_path, is_archived, is_known_input, look_at_date,
    open_date, plan_archive, working_dir,
};

use crate::common::*;

const TODAY: Date = date(2026, 11, 27);

/// The input of batch 1 as the record names it.
fn input_name(folder: &DateFolder) -> String {
    let path = input_path(folder, BatchId::new(1), PdfId::new(1), &sha('a'));
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// Batch 1 saved on 2026-10-07 with its input, its group PDFs and the summary PDF an older save
/// wrote; and files that are not the app's: summaries saved by hand, a backup copy, an older
/// version's reprint, an owner's note and an update folder holding a PDF.
fn saved_date(tag: &str) -> (testkit::TempDir, DateFolder) {
    let (data, folder) = date_folder(tag);
    let dir = folder.dir().to_path_buf();
    commit_batch(&folder, batch(1, outputs(1)), false, "first");
    for name in [
        input_name(&folder).as_str(),
        "Reprint 1 x1.pdf",
        "Day Summary.pdf",
        "1 Summary - Toko Alfa.pdf",
        "backup.pdf",
    ] {
        fs::write(dir.join(name), b"%PDF made up").unwrap();
    }
    fs::write(dir.join("notes.txt"), b"the owner's").unwrap();
    fs::create_dir_all(dir.join("update-0.8.0")).unwrap();
    fs::write(dir.join("update-0.8.0").join("1 Summary.pdf"), b"kept").unwrap();
    open_date(&folder).unwrap();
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
fn a_cleanup_deletes_the_known_pdfs_and_keeps_every_other_file() {
    let (_data, folder) = saved_date("archive");
    let dir = folder.dir();
    let input = input_name(&folder);
    let plan = plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap();
    let planned: Vec<&str> = plan.pdfs.iter().map(|pdf| pdf.name.as_str()).collect();
    assert_eq!(planned.len(), 3, "the group PDFs and the input");
    assert_eq!(planned.last(), Some(&input.as_str()), "the input goes last");
    assert_eq!(
        plan.bytes(),
        plan.pdfs.iter().map(|pdf| pdf.bytes).sum::<u64>()
    );

    let done = archive(plan);
    assert!(done.archived);
    assert!(done.left.is_empty());
    assert_eq!(done.deleted.len(), 3);
    assert_eq!(
        names(dir),
        [
            "1 Summary - Toko Alfa.pdf",
            "Day Summary.pdf",
            "Reprint 1 x1.pdf",
            "backup.pdf",
            "checksum.toml",
            "day.toml",
            "label-pages.csv",
            "notes.txt",
            "order-contents.csv",
            "problems.toml",
            "summary.toml",
            "update-0.8.0"
        ]
    );
    assert!(dir.join("update-0.8.0").join("1 Summary.pdf").is_file());

    let opened = open_date(&folder).unwrap();
    assert!(opened.archived);
    assert!(
        opened.inputs.is_empty() && opened.outputs.is_empty(),
        "nothing is missing"
    );
    assert_eq!(refusal(&folder, TODAY), Some(NotArchivable::Archived));
}

#[test]
fn delete_output_pdfs_keeps_the_input_pdfs_and_every_other_file() {
    let (_data, folder) = saved_date("archive-outputs");
    let dir = folder.dir();
    let input = input_name(&folder);
    let pdf = b"%PDF made up".len() as u64;
    let before = look_at_date(&folder, TODAY).unwrap();
    let sizes = before.sizes;
    assert_eq!(
        (sizes.inputs, sizes.outputs, sizes.input_bytes),
        (1, 2, pdf),
        "the group PDFs; no file the app does not make"
    );
    assert!(sizes.output_bytes > 0);
    assert!(sizes.data_bytes > 0, "the date's six files");
    let plan = before.outputs.unwrap();
    assert_eq!(plan.pdfs.len(), 2);
    assert!(plan.pdfs.iter().all(|pdf| pdf.name != input));
    let done = archive(plan);
    assert!(!done.archived, "its input PDFs stay");
    for kept in [
        input.as_str(),
        "1 Summary - Toko Alfa.pdf",
        "backup.pdf",
        "Reprint 1 x1.pdf",
    ] {
        assert!(dir.join(kept).is_file(), "{kept}");
    }
    assert!(!dir.join("1-A Sepatu x2.pdf").exists());

    assert!(!open_date(&folder).unwrap().archived);
    let after = look_at_date(&folder, TODAY).unwrap();
    assert_eq!(
        after.sizes,
        DateSizes {
            inputs: 1,
            outputs: 0,
            input_bytes: pdf,
            output_bytes: 0,
            data_bytes: sizes.data_bytes
        }
    );
    assert_eq!(after.outputs.err(), Some(NotArchivable::NoOutputs));
    assert_eq!(
        plan_archive(&folder, TODAY, ArchiveWhat::Outputs)
            .err()
            .map(|e| e.to_string()),
        Some(StoreError::NotArchivable(NotArchivable::NoOutputs).to_string())
    );
    assert_eq!(
        refusal(&folder, TODAY),
        None,
        "all its PDFs can still be deleted"
    );
    archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert!(open_date(&folder).unwrap().archived);
}

#[test]
fn an_input_pdf_is_known_by_its_name_and_its_record() {
    let (_data, folder) = saved_date("archive-known");
    let day = open_date(&folder).unwrap().files.day().clone();
    let input = input_name(&folder);
    assert!(is_known_input(&input, &day));
    for name in [
        input.replace(".pdf", " - copy.pdf"),
        "1 Input 01 0123456789ab.pdf".to_string(),
        input.replace(" 01 ", " 09 "),
        "1 Summary.pdf".to_string(),
        "1-A Sepatu x2.pdf".to_string(),
        input.replace(".pdf", ".csv"),
    ] {
        assert!(!is_known_input(&name, &day), "{name}");
    }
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
    assert_eq!(done.deleted.len(), 2, "the rest went on");
    assert!(!done.archived);
    assert_eq!(refusal(&folder, TODAY), None, "it can be archived again");

    drop(held);
    let again = archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert_eq!(again.deleted, [input_name(&folder)]);
    assert!(again.archived);
}

#[cfg(windows)]
#[test]
fn a_group_pdf_that_is_open_keeps_the_input_pdfs_so_the_date_can_be_cleaned_up_again() {
    use std::os::windows::fs::OpenOptionsExt;

    let (_data, folder) = saved_date("archive-output-open");
    let plan = plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap();
    let output = plan.pdfs[0].name.clone();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(folder.dir().join(&output))
        .unwrap();
    let done = archive(plan);
    assert_eq!(done.left, [output.as_str()]);
    assert_eq!(done.deleted.len(), 1, "the other group PDF");
    assert!(!done.archived);
    assert!(folder.dir().join(input_name(&folder)).is_file());

    drop(held);
    let again = archive(plan_archive(&folder, TODAY, ArchiveWhat::All).unwrap());
    assert_eq!(again.deleted, [output, input_name(&folder)]);
    assert!(again.archived);
}

#[test]
fn today_an_unfinished_date_a_date_without_a_batch_and_a_damaged_one_are_not_archived() {
    let (_data, folder) = saved_date("archive-refusals");
    assert_eq!(refusal(&folder, folder.date()), Some(NotArchivable::Today));

    let unfinished = working_dir(folder.data_dir()).join(format!("{}_2", folder.date()));
    fs::create_dir_all(&unfinished).unwrap();
    assert_eq!(refusal(&folder, TODAY), Some(NotArchivable::Unfinished));
    fs::remove_dir_all(&unfinished).unwrap();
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
fn output_pdfs_that_cannot_be_made_again_are_not_deleted_on_their_own() {
    let (_data, folder) = saved_date("archive-input-missing");
    commit_batch(&folder, second(), false, "second");
    let looked = || look_at_date(&folder, TODAY).unwrap();
    assert_eq!(looked().outputs.err(), Some(NotArchivable::InputMissing));
    assert!(looked().all.is_ok(), "all its PDFs can still be deleted");
    input_file(&folder, 2);
    assert_eq!(looked().outputs.unwrap().pdfs.len(), 4);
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
    summaries.take(DateRead::of(data.path(), folder.date()).unwrap());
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
    let holds = |what| holds_pdf(dir.path(), what).unwrap();
    assert!(
        !holds_pdf(&dir.path().join("missing"), ArchiveWhat::All).unwrap(),
        "no folder"
    );
    assert!(!holds(ArchiveWhat::All), "an empty folder");
    fs::write(dir.path().join("day.toml"), "").unwrap();
    fs::create_dir(dir.path().join("notes.pdf")).unwrap();
    assert!(
        !holds(ArchiveWhat::All),
        "a folder named like a PDF is not one"
    );
    fs::write(dir.path().join("1 Input 01 E731BBE96035.pdf"), "").unwrap();
    assert!(holds(ArchiveWhat::All));
    assert!(
        !holds(ArchiveWhat::Outputs),
        "a stored input PDF is not an output PDF"
    );
    fs::write(dir.path().join("1-A Sepatu x2.PDF"), "").unwrap();
    assert!(holds(ArchiveWhat::Outputs));
}
