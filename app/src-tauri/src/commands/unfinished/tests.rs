use jiff::civil::date;
use packing_engine::ids::BatchId;
use packing_engine::record::OutputFile;
use packing_store::{DateFiles, DateFolder, Operation, OperationKind, working_of};
use testkit::TempDir;

use super::*;
use crate::commands::read_only::{leave, open_read_only};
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
    let files = DateFiles::read(&folder).unwrap();
    let mut marked = files.day().clone();
    marked.set_printed(BatchId::FIRST, "A", true).unwrap();
    files
        .begin(Operation::new(OperationKind::Mark, &marked))
        .unwrap();
    let state = AppState::new(program.path().to_path_buf());
    (program, state, folder)
}

fn printed(folder: &DateFolder) -> bool {
    let files = DateFiles::read(folder).unwrap();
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
    assert_eq!(
        (change.state, change.can_discard),
        (LeftState::Interrupted, true)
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
    let result = resume_change(&state, "2026-10-07", &|_| {}).unwrap();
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
    let choice = leave(&state).unwrap();
    assert_eq!(choice.unfinished.len(), 1, "asked again, and now written");
    resume_change(&state, &choice.unfinished[0].name, &|_| {}).unwrap();
    assert!(printed(&folder));
}

#[test]
fn a_damaged_operation_is_told_from_one_that_never_began() {
    let (_program, state, folder) = left_mark("app-unfinished-why");
    let name = &working_of(folder.data_dir(), folder.date()).unwrap()[0];
    let dir = packing_store::working_dir(folder.data_dir()).join(name);
    std::fs::write(dir.join(packing_store::OPERATION_TOML), "damaged").unwrap();
    let info = start_information(&state).unwrap();
    let left = &info.unfinished[0];
    assert_eq!(left.state, LeftState::OperationDamaged);
    assert!(left.can_discard);

    std::fs::write(dir.join("progress.txt"), "").unwrap();
    let left = &pending(&state).unwrap()[0];
    assert_eq!(left.state, LeftState::NothingChanged);
}

#[test]
fn a_date_changed_after_the_stop_is_told_as_such() {
    let (_program, state, folder) = left_mark("app-unfinished-date-changed");
    let checksum = (folder.data_dir())
        .join(folder.date().to_string())
        .join(packing_store::CHECKSUM_TOML);
    std::fs::write(checksum, "changed").unwrap();
    let info = start_information(&state).unwrap();
    let left = &info.unfinished[0];
    assert_eq!(left.state, LeftState::DateChanged);
    assert!(left.can_discard);
}
