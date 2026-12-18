//! A date's three files: their text for a small batch, read back as written, and each change
//! (save, amend, revert, marks) as the files of the design give it, an older version's reprints
//! kept.

use std::fs;

use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{Area, Weight};
use packing_store::{DAY_TOML, DateFolder, ORDER_CONTENTS_TOML, ORDERS_CSV, OperationKind};

use crate::common::*;

/// Batch 1 saved, its group A sent at 09:14 and ticked as printed.
fn marked_batch(tag: &str) -> (testkit::TempDir, DateFolder) {
    let (data, folder) = date_folder(tag);
    let mut saved = batch(1, outputs(1));
    saved.orders[2].shop = None;
    saved.orders[2].area = Area::default();
    let mut files = commit_batch(&folder, saved, false, "one");
    let mut next = files.day().clone();
    let one = BatchId::new(1);
    next.set_sent(one, "A", Some(time("2026-10-07T09:14:00+07:00")))
        .unwrap();
    next.set_printed(one, "A", true).unwrap();
    files.change(OperationKind::Mark, next).unwrap();
    (data, folder)
}

fn text(folder: &DateFolder, name: &str) -> String {
    fs::read_to_string(folder.dir().join(name)).unwrap()
}

fn expected(name: &str) -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/store/expected")
        .join(name);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn the_files_of_a_small_batch_are_the_designs() {
    let (_data, folder) = marked_batch("files-text");
    for name in [ORDERS_CSV, ORDER_CONTENTS_TOML, DAY_TOML] {
        assert_eq!(text(&folder, name), expected(name), "{name}");
    }
    assert!(no_change_left(&folder));
}

#[test]
fn a_date_reads_back_as_it_was_written() {
    let (_data, folder) = marked_batch("files-read-back");
    let mut files = read(&folder);
    let day = files.day().clone();
    let live = &day.live[&BatchId::new(1)];
    assert_eq!(live.saved.orders.len(), 3);
    assert_eq!(live.saved.orders[2].shop, None);
    assert_eq!(live.saved.orders[0].weight, Weight::Grams(500));
    assert!(live.printed.contains("A") && live.sent.contains_key("A"));
    assert_eq!(live.saved.warnings[0].pdf.map(|p| p.get()), Some(1));
    files.change(OperationKind::Migrate, day.clone()).unwrap();
    assert_eq!(
        read(&folder).day(),
        &day,
        "written again, it reads the same"
    );
    assert_eq!(text(&folder, DAY_TOML), expected(DAY_TOML));
}

#[test]
fn an_amend_replaces_the_batch_and_a_revert_takes_it_away() {
    let (_data, folder) = marked_batch("files-amend");
    commit_batch(&folder, second(), false, "two");
    let mut amended = second();
    amended.orders.truncate(2);
    amended.contents.truncate(1);
    let files = commit_batch(&folder, amended, true, "two again");
    let two = &files.day().live[&BatchId::new(2)];
    assert_eq!(two.saved.orders.len(), 2);
    assert!(
        two.sent.is_empty() && two.printed.is_empty(),
        "an amend starts unmarked"
    );
    assert_eq!(two.content_ids, [1], "a content batch 1 has keeps its ID");
    let file = folder.dir().join("2-A Sepatu x2.pdf");
    assert_eq!(
        fs::read_to_string(file).unwrap(),
        "2-A Sepatu x2.pdf two again"
    );

    commit_revert(&folder, 2);
    let day = read(&folder).day().clone();
    assert_eq!(day.live.keys().map(|b| b.get()).collect::<Vec<_>>(), [1]);
    assert!(!folder.dir().join("2-A Sepatu x2.pdf").exists());
    assert_eq!(
        day.inputs.len(),
        1,
        "batch 1 uses the input too: it stays numbered"
    );
    assert!(!text(&folder, ORDERS_CSV).contains(",2,A,"));
}

#[test]
fn an_undone_batch_frees_the_numbers_of_the_inputs_only_it_used() {
    let (_data, folder) = marked_batch("files-free-numbers");
    let mut own = second();
    own.inputs[0].pdf = PdfId::new(2);
    own.inputs[0].sha256 = sha('b');
    for order in &mut own.orders {
        order.pdf = PdfId::new(2);
    }
    commit_batch(&folder, own, false, "two");
    let day = read(&folder).day().clone();
    assert_eq!((day.inputs.len(), day.next_pdf()), (2, PdfId::new(3)));
    assert_eq!(
        day.without(BatchId::new(2)).next_pdf(),
        PdfId::new(2),
        "an amend numbers from 2"
    );

    commit_revert(&folder, 2);
    let day = read(&folder).day().clone();
    assert_eq!(
        day.inputs.keys().copied().collect::<Vec<_>>(),
        [PdfId::FIRST]
    );
    assert_eq!(
        day.next_pdf(),
        PdfId::new(2),
        "no gap: the next input is 2 again"
    );
}

#[test]
fn a_change_the_date_does_not_allow_is_refused() {
    let (_data, folder) = marked_batch("files-refused");
    let mut day = read(&folder).day().clone();
    let one = BatchId::new(1);
    assert!(
        day.save_batch(
            batch(3, outputs(3)),
            false,
            time("2026-10-07T10:00:00+07:00")
        )
        .is_err()
    );
    assert!(
        day.save_batch(
            batch(2, outputs(2)),
            true,
            time("2026-10-07T10:00:00+07:00")
        )
        .is_err()
    );
    assert!(day.set_printed(one, "B", true).is_err(), "no group B");
    assert!(
        day.set_sent(BatchId::new(2), "A", None).is_err(),
        "no batch 2"
    );
    let mut other = batch(2, outputs(2));
    other.inputs[0].sha256 = sha('b');
    assert!(
        day.save_batch(other, false, time("2026-10-07T10:00:00+07:00"))
            .is_err()
    );
    day.save_batch(
        batch(2, outputs(2)),
        false,
        time("2026-10-07T10:00:00+07:00"),
    )
    .unwrap();
    assert!(day.revert(one).is_err(), "only the newest");
}

#[test]
fn an_older_versions_reprint_is_written_back_unchanged() {
    let (_data, folder) = marked_batch("files-reprint");
    commit_old_reprint(&folder, &["580000000000000001"]);
    let mut files = read(&folder);
    let mut next = files.day().clone();
    next.set_printed(BatchId::new(1), "A", false).unwrap();
    files.change(OperationKind::Mark, next).unwrap();
    let day = read(&folder).day().clone();
    assert_eq!(
        day.reprints[0].order_ids,
        [OrderId::new("580000000000000001")]
    );
    assert!(text(&folder, DAY_TOML).contains("output_path = \"Reprint 1 x1.pdf\""));
}
