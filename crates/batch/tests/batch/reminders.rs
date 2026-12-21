//! The reminders found by the batch steps: marked by the save that prints their order, not there
//! after an amend that leaves the order out, and not found after a revert.

use jiff::civil::Date;
use packing_engine::record::Datetime;
use packing_engine::reminders::add_reminder;
use packing_store::{ReminderPlace, change_app_toml, look_for, places, read_app_toml, settle};

use super::*;

/// The orders of `ids` reminded on the day's own date, none looked for yet.
pub(super) fn remind(day: &Day, ids: &[&str]) {
    let made = format!("{}T08:00:00+07:00", day.folder.date());
    let made = Datetime::parse(&made).unwrap();
    change_app_toml(day.folder.data_dir(), |app| {
        for id in ids {
            add_reminder(&mut app.reminders, id, "Check it.", made.clone()).unwrap();
        }
    })
    .unwrap();
}

pub(super) fn found(day: &Day) -> Vec<Option<Date>> {
    let app = read_app_toml(day.folder.data_dir()).unwrap();
    app.reminders.iter().map(|one| one.found_date).collect()
}

#[test]
fn a_save_marks_them_and_an_amend_without_the_order_does_not_keep_it_found() {
    let Some(mut day) = day("batch-reminders") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let second_only = |record: &BatchSaved| {
        let second = record.inputs[1].pdf;
        let order = record.orders.iter().find(|order| order.pdf == second);
        order.unwrap().order_id.clone()
    };
    let all: Vec<String> = (draft.copies.iter())
        .map(|copy| copy.order_id.to_string())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    let ids: Vec<&str> = all.iter().map(String::as_str).collect();
    remind(&day, &ids);
    let first = saved(day.save(&draft, false));
    assert!(first.after_commit.is_empty(), "{:?}", first.after_commit);
    let date = Some(day.folder.date());
    assert_eq!(found(&day), vec![date; ids.len()]);

    let gone = second_only(&first.record);
    let redo = amend(&day.folder, day.files.day(), &day.workflows).unwrap();
    let paths = [redo.files[0].path.clone()];
    let draft = day.read(&paths, &redo.rule, Some(redo.batch)).unwrap();
    saved(day.save(&draft, false));
    let dir = day.folder.data_dir().to_path_buf();
    let reminders = read_app_toml(&dir).unwrap().reminders;
    let at = ids.iter().position(|id| *id == gone.as_str()).unwrap();
    assert_eq!(
        places(&dir, &reminders).unwrap()[at],
        ReminderPlace::NotThere
    );

    revert(&mut day.files, RevertedPdfs::Discard).unwrap();
    let looked = look_for(&dir, &reminders).unwrap();
    change_app_toml(&dir, |app| settle(app, &looked)).unwrap();
    assert_eq!(found(&day), vec![None; ids.len()]);
}
