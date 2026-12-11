use jiff::civil::date;
use packing_engine::ids::BatchId;
use packing_engine::record::OutputFile;
use packing_store::{DateFiles, DateFolder, Operation, OperationKind, working_of};
use testkit::TempDir;

use super::*;
use crate::commands::read_only::open_read_only;
use crate::commands::start::start_information;
use crate::{settings, testing};

/// A data folder with batch 1 saved on 2026-10-07, and a mark of it begun and left as a stop
/// leaves it.
fn left_mark(tag: &str) -> (TempDir, AppState, DateFolder) {
    let program = TempDir::new(tag);
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    let folder = DateFolder::new(&dir, date(2026, 10, 7));
    let output = |file: &str, group: &str| OutputFile {
        file: file.into(),
        group: Some(group.into()),
    };
    let outputs = vec![
        output("1-A Sepatu x2.pdf", "A"),
        output("1-Z Lainnya x1.pdf", "Z"),
    ];
    testing::save(&folder, testkit::batch(1, outputs));
    let files = DateFiles::read(&folder, false).unwrap();
    let mut marked = files.day().clone();
    marked.set_printed(BatchId::FIRST, "A", true).unwrap();
    files
        .begin(Operation::new(OperationKind::Mark, &marked))
        .unwrap();
    let state = AppState::new(program.path().to_path_buf());
    (program, state, folder)
}

fn printed(folder: &DateFolder) -> bool {
    let files = DateFiles::read(folder, false).unwrap();
    files.day().live[&BatchId::FIRST].printed.contains("A")
}

#[test]
fn start_names_a_change_that_did_not_finish_and_writes_nothing() {
    let (_program, state, folder) = left_mark("app-unfinished-ask");
    let info = start_information(&state).unwrap();
    let [change] = info.unfinished.as_slice() else {
        panic!("{:?}", info.unfinished);
    };
    assert_eq!(
        (change.name.as_str(), change.date.as_str()),
        ("2026-10-07", "2026-10-07")
    );
    assert_eq!(change.operation.as_deref(), Some("mark"));
    assert!(!change.switched && change.cannot_resume.is_none() && change.cannot_discard.is_none());
    assert!(
        change.steps[0].ends_with("started mark"),
        "{:?}",
        change.steps
    );
    assert!(
        change.steps[1].starts_with("20") && change.steps[1].ends_with(" operation_written"),
        "no offset and no SHA-256: {:?}",
        change.steps
    );
    assert!(!printed(&folder), "nothing is written before the answer");
    assert_eq!(
        working_of(folder.data_dir(), folder.date()).unwrap().len(),
        1
    );
}

#[test]
fn resume_carries_the_change_out_and_discard_takes_it_away() {
    let (_program, state, folder) = left_mark("app-unfinished-resume");
    start_information(&state).unwrap();
    let result = resume_change(&state, "2026-10-07", false, &|_| {}).unwrap();
    assert!(result.errors.is_empty() && result.left_out.is_empty() && result.unfinished.is_empty());
    assert!(printed(&folder));

    let (_other, state, folder) = left_mark("app-unfinished-discard");
    start_information(&state).unwrap();
    assert!(discard_change(&state, "2026-10-07").unwrap().is_empty());
    assert!(!printed(&folder));
    assert!(
        working_of(folder.data_dir(), folder.date())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn none_is_asked_about_read_only_or_while_another_copy_writes() {
    let (_program, state, folder) = left_mark("app-unfinished-locked");
    start_information(&state).unwrap();
    let held = DataLock::acquire(folder.data_dir()).unwrap();
    assert!(
        pending(&state).unwrap().is_empty(),
        "it may be that copy's change"
    );
    drop(held);
    assert_eq!(pending(&state).unwrap().len(), 1);
    open_read_only(&state).unwrap();
    assert!(pending(&state).unwrap().is_empty());
}

#[test]
fn why_a_change_cannot_be_resumed_or_discarded_reads_in_plain_words() {
    let (_program, state, folder) = left_mark("app-unfinished-why");
    let name = &working_of(folder.data_dir(), folder.date()).unwrap()[0];
    let dir = packing_store::working_dir(folder.data_dir()).join(name);
    std::fs::write(dir.join(packing_store::OPERATION_TOML), "damaged").unwrap();
    let info = start_information(&state).unwrap();
    assert_eq!(
        info.unfinished[0].cannot_resume.as_deref(),
        Some("its record of what it was doing is missing or damaged")
    );
    assert_eq!(
        resume_reason(CannotResume::DateChanged),
        "the date was changed after it began"
    );
    assert_eq!(
        resume_reason(CannotResume::RecordsGone("orders.csv")),
        "the date's orders.csv is missing or damaged"
    );
    assert_eq!(
        discard_reason(CannotDiscard::KeptRecordsDamaged("day.toml")),
        "the copy of the date's day.toml from before it is missing or damaged"
    );
}
