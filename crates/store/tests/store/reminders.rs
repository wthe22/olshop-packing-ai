//! The reminders of `app.toml`: marked found by each change that prints their order, before its
//! working folder goes; where each order is, and one looked for on the dates it is for; two copies
//! writing at once; and a file that does not read, never written over.

use std::fs;
use std::thread;

use jiff::civil::{Date, date};
use packing_engine::ids::OrderId;
use packing_engine::record::{Datetime, LeftOutReason};
use packing_engine::reminders::{Reminder, add_reminder};
use packing_engine::workflows::APP_TOML;
use packing_store::{
    DataLock, DateFolder, LABEL_PAGES_CSV, OperationKind, ReminderPlace, StoreError,
    change_app_toml, finish_unfinished, look_for, places, read_app_toml, reopen_unfinished, settle,
};
use testkit::TempDir;

use crate::commit::{Stop, amend_until, left, make_outputs, saved_date};
use crate::common::*;

const ONE: &str = "580000000000000001";
const TWO: &str = "580000000000000002";
const NONE: &str = "580000000000000099";

/// Made on the third: for the dates up to the tenth.
fn made() -> Datetime {
    Datetime::parse("2026-10-03T08:00:00+07:00").unwrap()
}

/// The reminders of `ids`, none looked for yet, in the data folder.
fn remind(data: &TempDir, ids: &[&str]) {
    change_app_toml(data.path(), |app| {
        for id in ids {
            add_reminder(&mut app.reminders, id, "Check it.", made()).unwrap();
        }
    })
    .unwrap();
}

/// Each reminder's `found_date`, in the order they were added.
fn found(data: &TempDir) -> Vec<Option<Date>> {
    let app = read_app_toml(data.path()).unwrap();
    app.reminders.iter().map(|one| one.found_date).collect()
}

/// Every reminder looked for, as the page does it; their dates.
fn look(data: &TempDir) -> Vec<Option<Date>> {
    let app = read_app_toml(data.path()).unwrap();
    let looked = look_for(data.path(), &app.reminders).unwrap();
    change_app_toml(data.path(), |app| settle(app, &looked)).unwrap();
    found(data)
}

fn place(data: &TempDir) -> Vec<ReminderPlace> {
    let reminders: Vec<Reminder> = read_app_toml(data.path()).unwrap().reminders;
    places(data.path(), &reminders).unwrap()
}

const SEVENTH: Option<Date> = Some(date(2026, 10, 7));

#[test]
fn a_save_marks_the_reminders_whose_order_it_prints() {
    let (data, folder) = date_folder("reminders-save");
    remind(&data, &[ONE, NONE, TWO]);
    let mut saved = batch(1, outputs(1));
    // Order 1 has two pages; order 2 is only a copy left out.
    let two = saved.orders.pop().unwrap();
    saved.left_out[0].order_id = two.order_id;
    saved.left_out[0].reason = LeftOutReason::RepeatNoneKept;
    saved.orders[0].page_end = 2;
    saved.outputs.pop();
    commit_batch(&folder, saved, false, "one");
    assert_eq!(found(&data), [SEVENTH, None, None]);

    let ReminderPlace::Found {
        date: on,
        order: Some(order),
        archived: true,
    } = &place(&data)[0]
    else {
        panic!("found, on a date without its input PDFs");
    };
    assert_eq!((Some(*on), order.batch.get()), (SEVENTH, 1));
    assert_eq!(
        (order.order.group.as_str(), order.file_pages.clone()),
        ("A", 1..=2)
    );
    assert_eq!(place(&data)[1..], [const { ReminderPlace::NotFound }; 2]);
}

#[test]
fn a_change_that_prints_no_new_order_marks_nothing() {
    let (data, folder) = date_folder("reminders-mark");
    let mut files = commit_batch(&folder, batch(1, outputs(1)), false, "one");
    remind(&data, &[ONE]);
    let mut marked = files.day().clone();
    marked
        .set_printed(packing_engine::ids::BatchId::FIRST, "Z", true)
        .unwrap();
    files.change(OperationKind::Mark, marked.clone()).unwrap();
    assert_eq!(found(&data), [None]);
    // A **Fix** may give an order another Order ID.
    files.change(OperationKind::Fix, marked).unwrap();
    assert_eq!(found(&data), [SEVENTH]);
}

#[test]
fn a_reverted_order_is_looked_for_on_the_other_dates_newest_first() {
    let (data, seventh) = date_folder("reminders-revert");
    let on = |day: i8| DateFolder::new(data.path(), date(2026, 10, day));
    remind(&data, &[&format!(" {ONE}"), "jy0000001234"]);
    for folder in [on(5), on(6), seventh.clone()] {
        let mut saved = batch(1, outputs(1));
        saved.orders[1].order_id = OrderId::new("JY0000001234");
        commit_batch(&folder, saved, false, "one");
    }
    commit_batch(&on(3), batch(1, outputs(1)), false, "an older date");
    assert_eq!(found(&data), [SEVENTH; 2], "the newest date stays");

    commit_revert(&seventh, 1);
    assert_eq!(found(&data), [SEVENTH; 2], "a revert writes no reminder");
    assert_eq!(place(&data), [const { ReminderPlace::NotThere }; 2]);
    let sixth = Some(date(2026, 10, 6));
    assert_eq!(look(&data), [sixth; 2], "upper and lower case alike");

    // The sixth's pages are damaged: the date is still named, and is passed over by a look.
    fs::write(on(6).dir().join(LABEL_PAGES_CSV), format!("{ONE},broken\n")).unwrap();
    assert!(matches!(
        &place(&data)[0],
        ReminderPlace::Found { order: None, .. }
    ));
    assert_eq!(look(&data)[0], Some(date(2026, 10, 5)));

    for day in [3, 5] {
        commit_revert(&on(day), 1);
    }
    assert_eq!(look(&data), [None; 2]);
    assert_eq!(place(&data), [const { ReminderPlace::NotFound }; 2]);
    let app = read_app_toml(data.path()).unwrap();
    assert_eq!(app.reminders[0].notes, "Check it.", "its notes stay");
}

#[test]
fn an_order_saved_outside_the_7_days_is_not_found() {
    let (data, _) = date_folder("reminders-7-days");
    let on = |day: i8| DateFolder::new(data.path(), date(2026, 10, day));
    remind(&data, &[ONE]);
    for day in [2, 11] {
        commit_batch(&on(day), batch(1, outputs(1)), false, "one");
        assert_eq!(found(&data), [None], "a save on the {day} marks nothing");
    }
    assert_eq!(look(&data), [None]);
    let tenth = Some(date(2026, 10, 10));
    commit_batch(&on(10), batch(1, outputs(1)), false, "one");
    assert_eq!(found(&data), [tenth], "the last of the 7 days");
    change_app_toml(data.path(), |app| app.reminders[0].found_date = None).unwrap();
    assert_eq!(look(&data), [tenth]);

    // One made by a version that kept no time is looked for on every date.
    change_app_toml(data.path(), |app| app.reminders[0].create_time = None).unwrap();
    assert_eq!(look(&data), [Some(date(2026, 10, 11))]);
}

#[test]
fn a_look_leaves_what_a_save_marked_meanwhile() {
    let (data, folder) = date_folder("reminders-meanwhile");
    remind(&data, &[ONE]);
    let before = read_app_toml(data.path()).unwrap();
    let looked = look_for(data.path(), &before.reminders).unwrap();
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    change_app_toml(data.path(), |app| settle(app, &looked)).unwrap();
    assert_eq!(found(&data), [SEVENTH]);
}

#[test]
fn a_change_stopped_before_the_step_marks_them_when_it_is_resumed() {
    for stop in [Stop::OutputsMade, Stop::Switched, Stop::PartlyMoved] {
        let (data, folder) = saved_date(&format!("reminders-{stop:?}"));
        remind(&data, &[ONE, TWO]);
        look(&data);
        assert_eq!(found(&data), [SEVENTH; 2]);
        change_app_toml(data.path(), |app| app.reminders[0].found_date = None).unwrap();
        // The amend leaves order 2 out.
        amend_until(&folder, stop);
        let name = left(&folder).name;
        if stop >= Stop::Switched {
            let finished = finish_unfinished(data.path(), &name).unwrap();
            assert!(finished.after_commit.is_empty(), "{stop:?}");
        } else {
            let (work, operation) = reopen_unfinished(data.path(), &name).unwrap();
            make_outputs(&work);
            let next = operation.next_day().unwrap();
            assert!(read(&folder).commit(&work, next).unwrap().is_empty());
        }
        assert!(no_change_left(&folder), "{stop:?}");
        assert_eq!(found(&data), [SEVENTH; 2], "{stop:?}");
        assert_eq!(place(&data)[1], ReminderPlace::NotThere, "{stop:?}");
        assert_eq!(look(&data), [SEVENTH, None], "{stop:?}");
    }
}

#[test]
fn a_file_that_does_not_read_is_told_after_the_save_and_never_written_over() {
    let newer = "schema = \"2.0\"\nreminders = 3\n";
    let texts = [
        (newer, "app.toml was saved by a newer version"),
        ("schema = \"1.0\"\n[[reminders]\n", "app.toml, line "),
    ];
    for (at, (text, why)) in texts.into_iter().enumerate() {
        let (data, folder) = date_folder(&format!("reminders-broken-{at}"));
        fs::write(data.path().join(APP_TOML), text).unwrap();
        assert!(matches!(
            read_app_toml(data.path()),
            Err(StoreError::AppToml(_))
        ));
        let mut files = read(&folder);
        let saved = batch(1, outputs(1));
        let operation = save_operation(&files, &saved, false);
        let next = operation.next_day().unwrap();
        let work = files.begin(operation).unwrap();
        write_outputs(work.dir(), &saved, "one");
        let after = files.commit(&work, next.clone()).unwrap();
        let told: Vec<String> = after.iter().map(ToString::to_string).collect();
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(
            told[0].starts_with(&format!("Saved, but Reminders could not be updated. {why}")),
            "{told:?}"
        );
        assert_eq!(read(&folder).day(), &next, "the batch is saved");
        assert!(no_change_left(&folder));
        let kept = fs::read_to_string(data.path().join(APP_TOML)).unwrap();
        assert_eq!(kept, text);
    }
}

#[test]
fn a_switched_change_finished_without_marking_says_so() {
    let (data, folder) = saved_date("reminders-finish-broken");
    amend_until(&folder, Stop::Switched);
    fs::write(data.path().join(APP_TOML), "schema = 1").unwrap();
    let finished = finish_unfinished(data.path(), &left(&folder).name).unwrap();
    assert!(matches!(
        finished.after_commit[..],
        [StoreError::Reminders(_)]
    ));
    assert!(no_change_left(&folder));
}

#[test]
fn two_copies_writing_at_once_keep_each_others_reminders() {
    let data = TempDir::new("reminders-two");
    let add = |copy: usize| {
        for at in 0..10 {
            let _lock = DataLock::acquire(data.path()).unwrap();
            let id = format!("5800000000000{copy}{at:04}");
            change_app_toml(data.path(), |app| {
                add_reminder(&mut app.reminders, &id, "", made()).unwrap();
            })
            .unwrap();
        }
    };
    thread::scope(|scope| {
        scope.spawn(|| add(1));
        scope.spawn(|| add(2));
    });
    assert_eq!(found(&data).len(), 20);
}

#[test]
fn nothing_to_keep_writes_no_file() {
    let (data, folder) = date_folder("reminders-no-file");
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    change_app_toml(data.path(), |app| app.reminders.clear()).unwrap();
    assert!(!data.path().join(APP_TOML).exists());
}
