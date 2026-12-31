//! The data folder's lock, and the inputs stored by content and checked at open.

use std::fs;

use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::Sha256;
use packing_store::{
    CopyIn, DataLock, InputState, StoreError, check_inputs, copy_in, input_name, input_path,
    open_date, sha256_of,
};
use testkit::TempDir;

use crate::common::*;

#[test]
fn one_copy_at_a_time_holds_the_lock_and_says_so() {
    let data = TempDir::new("lock");
    let lock = DataLock::acquire(data.path()).unwrap();
    let holder = fs::read_to_string(data.path().join(".lock-holder")).unwrap();
    assert!(
        holder.contains(&format!("process {}", std::process::id())),
        "{holder}"
    );

    assert!(
        DataLock::try_acquire(data.path()).unwrap().is_none(),
        "held by another handle"
    );
    drop(lock);
    assert!(
        DataLock::try_acquire(data.path()).unwrap().is_some(),
        "free again once dropped"
    );
}

#[test]
fn a_data_folder_that_is_gone_is_said_and_never_made() {
    let program = TempDir::new("lock-gone");
    let gone = program.path().join("packing-data");
    let Err(error) = DataLock::acquire(&gone) else {
        panic!("a folder that is not there has no lock")
    };
    assert_eq!(
        error.to_string(),
        format!(
            "The data folder {} was not found, so nothing was changed. Put it back or connect its \
             drive, then try again.",
            gone.display()
        )
    );
    assert!(!gone.exists());
}

/// `source` stored as input `pdf` of batch 1 in the date folder, as a save moves it in.
fn store(folder: &packing_store::DateFolder, pdf: u8, source: &std::path::Path) -> Sha256 {
    let sha256 = sha256_of(source).unwrap();
    fs::create_dir_all(folder.dir()).unwrap();
    fs::copy(
        source,
        input_path(folder, BatchId::FIRST, PdfId::new(pdf), &sha256),
    )
    .unwrap();
    sha256
}

#[test]
fn an_input_is_copied_in_once_by_its_content_and_never_when_it_changed() {
    let (data, _folder) = date_folder("inputs-copy");
    let source = data.path().join("labels_1.pdf");
    fs::write(&source, b"%PDF-1.4 made up").unwrap();
    let sha256 = sha256_of(&source).unwrap();
    let copy = CopyIn {
        file: input_name(BatchId::new(2), PdfId::new(3), &sha256),
        source: source.clone(),
        sha256,
        size: 16,
    };
    let into = data.path().join("working");
    fs::create_dir_all(&into).unwrap();
    copy_in(&copy, &into).unwrap();
    assert_eq!(
        fs::read(into.join(&copy.file)).unwrap(),
        b"%PDF-1.4 made up"
    );
    copy_in(&copy, &into).unwrap();
    let names: Vec<_> = fs::read_dir(&into).unwrap().collect();
    assert_eq!(names.len(), 1, "copied once, no temporary file left");

    fs::write(into.join(&copy.file), b"%PDF-1.4 cut sh").unwrap();
    copy_in(&copy, &into).unwrap();
    assert_eq!(
        fs::read(into.join(&copy.file)).unwrap(),
        b"%PDF-1.4 made up",
        "a bad copy replaced"
    );

    fs::write(&source, b"%PDF-1.4 made uP").unwrap();
    fs::remove_file(into.join(&copy.file)).unwrap();
    let changed = copy_in(&copy, &into);
    assert!(
        matches!(changed, Err(StoreError::InputChanged { .. })),
        "{changed:?}"
    );
    assert!(
        fs::read_dir(&into).unwrap().next().is_none(),
        "nothing copied"
    );
}

#[test]
fn an_input_is_named_by_its_batch_number_and_short_hash() {
    let (_data, folder) = date_folder("inputs-name");
    let sha256 = Sha256::try_from(format!("0123456789ab{}", "f".repeat(52))).unwrap();
    for (batch, pdf, name) in [
        (1, 1, "1 Input 01 0123456789ab.pdf"),
        (2, 12, "2 Input 12 0123456789ab.pdf"),
        (12, 123, "12 Input 123 0123456789ab.pdf"),
    ] {
        assert_eq!(
            input_path(&folder, BatchId::new(batch), PdfId::new(pdf), &sha256),
            folder.dir().join(name)
        );
    }
}

#[test]
fn an_input_missing_or_changed_is_named_at_open() {
    let (data, folder) = date_folder("inputs-check");
    let source = data.path().join("labels_1.pdf");
    fs::write(&source, b"%PDF-1.4 made up").unwrap();
    let stored = store(&folder, 1, &source);
    let second = data.path().join("labels_2.pdf");
    fs::write(&second, b"%PDF-1.4 the second").unwrap();
    let kept = store(&folder, 2, &second);
    let mut saved = batch(1, outputs(1));
    saved.inputs[0].sha256 = stored.clone();
    let mut other = saved.inputs[0].clone();
    (other.pdf, other.sha256, other.filename) = (PdfId::new(2), kept, "labels_2.pdf".into());
    saved.inputs.push(other);
    let files = commit_batch(&folder, saved, false, "one");
    assert!(check_inputs(&folder, files.day()).unwrap().is_empty());

    let path = input_path(&folder, BatchId::FIRST, PdfId::FIRST, &stored);
    fs::write(&path, b"%PDF-1.4 changed").unwrap();
    let opened = open_date(&folder).unwrap();
    assert_eq!(opened.inputs.len(), 1);
    assert_eq!(opened.inputs[0].state, InputState::Changed);
    assert_eq!(opened.inputs[0].filename, "labels_1.pdf");

    fs::remove_file(&path).unwrap();
    let opened = open_date(&folder).unwrap();
    assert_eq!(opened.inputs[0].state, InputState::Missing);
    assert!(!opened.archived, "the other input is there");
}

#[test]
fn a_date_without_its_files_is_empty_and_makes_no_folder() {
    let (_data, folder) = date_folder("empty-date");
    let opened = open_date(&folder).unwrap();
    assert!(opened.files.day().live.is_empty() && opened.files.damage().is_none());
    assert!(opened.files.writable());
    assert!(!folder.dir().exists());
}
