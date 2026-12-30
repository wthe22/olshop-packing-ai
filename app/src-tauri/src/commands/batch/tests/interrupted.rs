//! A save stopped before its switch (save.md, *A change that did not finish*): its Sort screen built
//! again as it was left, saved from there or cancelled; and one whose input PDF is gone.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use packing_engine::ids::BatchId;
use packing_engine::repeats::Choices;
use packing_store::working_dir;
use testkit::TempDir;

use super::super::save::save_draft;
use super::super::views::PlanEdit;
use super::{DAY, GROUP_FILE, day, edit, overview, read, save, started};
use crate::AppState;
use crate::commands::batch::interrupted_start;
use crate::commands::start::start_information;
use crate::commands::unfinished::{LeftState, discard_change, pending};

fn copy_all(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().map(Result::unwrap) {
        let target = to.join(entry.file_name());
        match entry.path().is_dir() {
            true => copy_all(&entry.path(), &target),
            false => drop(fs::copy(entry.path(), target).unwrap()),
        }
    }
}

/// The open draft's save stopped before its switch, as a power cut there leaves the data folder, and the
/// program started again.
fn cut(program: &TempDir, state: &AppState) -> AppState {
    let data = program.path().join("data");
    let kept = program.path().join("kept");
    let first = Cell::new(true);
    let saved = save_draft(state, false, &|_| {
        if first.replace(false) {
            copy_all(&data, &kept);
        }
    });
    assert!(saved.unwrap().saved);
    fs::remove_dir_all(data.join(DAY)).unwrap();
    copy_all(&kept, &data);
    let again = AppState::new(program.path().to_path_buf());
    start_information(&again).unwrap();
    let left = pending(&again).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].state, LeftState::Interrupted);
    again
}

#[test]
fn an_interrupted_save_opens_its_sort_screen_as_it_was_left() {
    let (program, state, _guard) = started("app-cut-save");
    read(&state);
    // A repeat left out whole, which the read alone would keep.
    let repeat = state
        .with_draft(|open| {
            let left = &open.draft.orders.left_out[0];
            let order = open.draft.copies[left.copy].order_id.clone();
            let mut choices = Choices::default();
            choices.by_hand.insert(order.clone(), None);
            open.draft.choose(choices).unwrap();
            Ok(order)
        })
        .unwrap();
    let state = cut(&program, &state);
    let name = pending(&state).unwrap()[0].name.clone();
    let start = interrupted_start(&state, &name, |_| {}).unwrap().unwrap();
    assert_eq!((start.batch, start.files.len()), (BatchId::new(1), 2));
    assert_eq!((start.read.orders, start.read.amend), (3, None));
    state
        .with_draft(|open| {
            assert_eq!(open.draft.choices.by_hand.get(&repeat), Some(&None));
            Ok(())
        })
        .unwrap();
    assert_eq!(pending(&state).unwrap().len(), 1, "it waits for the answer");

    assert!(discard_change(&state, &name).unwrap().is_empty());
    assert!(day(&state)["batches"].as_array().unwrap().is_empty());
    assert_eq!(save(&state).batch, BatchId::new(1), "saved from the screen");
    assert_eq!(day(&state)["batches"].as_array().unwrap().len(), 1);
}

#[test]
fn an_interrupted_amend_opens_as_an_amend() {
    let (program, state, _guard) = started("app-cut-amend");
    read(&state);
    save(&state);
    let data = program.path().join("data");
    super::amend_start(&state, super::date(), BatchId::new(1), |_| {}).unwrap();
    let before = program.path().join("before");
    copy_all(&data.join(DAY), &before);
    let kept = program.path().join("kept");
    let first = Cell::new(true);
    save_draft(&state, false, &|_| {
        if first.replace(false) {
            copy_all(&working_dir(&data), &kept);
        }
    })
    .unwrap();
    fs::remove_dir_all(data.join(DAY)).unwrap();
    copy_all(&before, &data.join(DAY));
    copy_all(&kept, &working_dir(&data));
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    let name = pending(&state).unwrap()[0].name.clone();
    let start = interrupted_start(&state, &name, |_| {}).unwrap().unwrap();
    assert_eq!(start.read.amend, Some(BatchId::new(1)));
    assert_eq!(start.read.orders, 4);
    discard_change(&state, &name).unwrap();
    assert!(data.join(DAY).join(GROUP_FILE).is_file(), "as it was");
    assert_eq!(save(&state).batch, BatchId::new(1));
}

#[test]
fn a_changed_plan_comes_back_and_a_missing_input_is_told() {
    let (program, state, _guard) = started("app-cut-custom");
    let folder = program.path().join("downloads");
    fs::create_dir_all(&folder).unwrap();
    let paths: Vec<_> = (super::inputs().iter())
        .map(|from| {
            let to = folder.join(from.file_name().unwrap());
            fs::copy(from, &to).unwrap();
            to
        })
        .collect();
    let reading = super::Reading {
        paths: paths.clone(),
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: super::date(),
        left: None,
    };
    super::read_into_draft(&state, reading, |_| {}, &|_| {})
        .map_err(|stop| stop.message)
        .unwrap();
    edit(
        &state,
        &[PlanEdit::SetSkipped {
            index: 0,
            skipped: true,
        }],
    )
    .unwrap();
    let state = cut(&program, &state);
    let name = pending(&state).unwrap()[0].name.clone();
    let start = interrupted_start(&state, &name, |_| {}).unwrap().unwrap();
    assert_eq!(start.read.plan.sort_rule, "Custom - Batch 1");

    fs::remove_file(&paths[0]).unwrap();
    assert!(interrupted_start(&state, &name, |_| {}).unwrap().is_none());
    assert!(overview(&state, DAY).is_ok());
    assert_eq!(pending(&state).unwrap().len(), 1);
}
