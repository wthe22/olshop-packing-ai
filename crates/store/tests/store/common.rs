//! Made-up batches and a temporary data folder for the store's tests.

use std::fs;
use std::path::Path;

use jiff::civil::date;
use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{BatchSaved, OutputFile};
use packing_store::{DateFiles, DateFolder, Reprint, input_path};
use testkit::TempDir;

pub use testkit::{batch, sha, time};

/// A fresh data folder and the date 2026-10-07 in it.
pub fn date_folder(tag: &str) -> (TempDir, DateFolder) {
    let data = TempDir::new(tag);
    let folder = DateFolder::new(data.path(), date(2026, 10, 7));
    (data, folder)
}

/// The outputs of batch `number`: group A, group Z and the summary.
pub fn outputs(number: u8) -> Vec<OutputFile> {
    let output = |file: String, group: Option<&str>| OutputFile {
        file,
        group: group.map(str::to_string),
    };
    vec![
        output(format!("{number}-A Sepatu x2.pdf"), Some("A")),
        output(format!("{number}-Z Lainnya x1.pdf"), Some("Z")),
        output(format!("{number} Summary.pdf"), None),
    ]
}

/// Each output of `saved` written into `dir`, its bytes naming `tag`.
pub fn write_outputs(dir: &Path, saved: &BatchSaved, tag: &str) {
    fs::create_dir_all(dir).unwrap();
    for output in &saved.outputs {
        fs::write(dir.join(&output.file), format!("{} {tag}", output.file)).unwrap();
    }
}

/// A batch's first input in the date folder, so the date is not archived; its bytes are not
/// the ones its record hashes.
pub fn input_file(folder: &DateFolder, number: u8) {
    fs::create_dir_all(folder.dir()).unwrap();
    let path = input_path(folder, BatchId::new(number), PdfId::new(1), &sha('a'));
    fs::write(path, b"%PDF made up").unwrap();
}

/// The date's files as on disk, read for a change.
pub fn read(folder: &DateFolder) -> DateFiles {
    DateFiles::read(folder, false).unwrap()
}

/// `saved` committed as a save (or an amend) at 09:12, its outputs written into `.partial/` with
/// bytes naming `tag`, and the outputs an amend replaces moved aside.
pub fn commit_batch(folder: &DateFolder, saved: BatchSaved, amends: bool, tag: &str) -> DateFiles {
    let mut files = read(folder);
    let mut next = files.day().clone();
    let replaced = match amends {
        true => next.live[&saved.batch].output_files(),
        false => Vec::new(),
    };
    next.save_batch(saved.clone(), amends, time("2026-10-07T09:12:00+07:00"))
        .unwrap();
    let partial = files.begin().unwrap();
    write_outputs(&partial, &saved, tag);
    files.stage(&next).unwrap();
    let after = files.commit(next, &replaced).unwrap();
    assert!(after.is_empty(), "{after:?}");
    files
}

/// Batch 2 of the same contents as batch 1, its orders of their own: an order ID is saved once a
/// date.
pub fn second() -> BatchSaved {
    let mut saved = batch(2, outputs(2));
    for order in &mut saved.orders {
        order.order_id = OrderId::new(order.order_id.as_str().replace("5800", "5801"));
    }
    saved.left_out.clear();
    saved
}

/// The newest live batch `number` reverted, its outputs moved away.
pub fn commit_revert(folder: &DateFolder, number: u8) -> DateFiles {
    let mut files = read(folder);
    let mut next = files.day().clone();
    let gone = next.revert(BatchId::new(number)).unwrap();
    files.begin().unwrap();
    files.stage(&next).unwrap();
    files.commit(next, &gone.output_files()).unwrap();
    files
}

/// The date's next reprint of `order_ids`, its file `Reprint {n} x{count}.pdf` written.
pub fn commit_reprint(folder: &DateFolder, order_ids: &[&str]) -> DateFiles {
    let mut files = read(folder);
    let mut next = files.day().clone();
    let number = next.next_reprint().unwrap();
    let file = format!("Reprint {number} x{}.pdf", order_ids.len());
    next.reprints.push(Reprint {
        number,
        file: file.clone(),
        order_ids: order_ids.iter().map(|id| OrderId::new(*id)).collect(),
    });
    let partial = files.begin().unwrap();
    fs::write(partial.join(file), b"%PDF made up").unwrap();
    files.stage(&next).unwrap();
    files.commit(next, &[]).unwrap();
    files
}
