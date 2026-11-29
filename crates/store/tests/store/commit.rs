//! A commit and the open of a date (save.md): a change stopped at each step settles back or
//! forward, a file changed or deleted outside the program, damage, two copies of the app, a date
//! still holding its journal, and a date as `tools/migrate-journal.py` writes it.

use std::fs;
use std::path::Path;

use jiff::civil::date;
use packing_engine::ids::BatchId;
use packing_engine::record::LeftOutReason;
use packing_store::{
    ChangedFile, DAY_TOML, DateFiles, DateFolder, Day, ORDER_CONTENTS_TOML, ORDERS_CSV, Settled,
    StoreError, open_date, partial_dir, unseal,
};
use sha2::{Digest, Sha256};

use crate::common::*;

/// The steps of a commit, in order; a change stopped after each one.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Stop {
    Begun,
    OutputsWritten,
    Staged,
    MovedAside,
    Renamed,
    PartlyMoved,
}

/// Batch 1 saved with bytes naming "one", its input there.
fn saved_date(tag: &str) -> (testkit::TempDir, DateFolder) {
    let (data, folder) = date_folder(tag);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    input_file(&folder, 1);
    (data, folder)
}

/// Batch 1 amended to two orders, its outputs naming "two", done by hand up to `stop`; the day
/// the amend makes.
fn amend_until(folder: &DateFolder, stop: Stop) -> Day {
    let files = read(folder);
    let mut amended = batch(1, outputs(1));
    amended.orders.truncate(2);
    amended.contents.truncate(1);
    let mut next = files.day().clone();
    let replaced = next.live[&BatchId::new(1)].output_files();
    next.save_batch(amended.clone(), true, time("2026-10-07T09:30:00+07:00"))
        .unwrap();
    let dir = folder.dir();
    let partial = files.begin().unwrap();
    if stop >= Stop::OutputsWritten {
        write_outputs(&partial, &amended, "two");
    }
    if stop >= Stop::Staged {
        files.stage(&next).unwrap();
    }
    if stop >= Stop::MovedAside {
        fs::create_dir_all(partial.join("replaced")).unwrap();
        for file in &replaced {
            fs::rename(dir.join(file), partial.join("replaced").join(file)).unwrap();
        }
    }
    if stop >= Stop::Renamed {
        fs::rename(partial.join(DAY_TOML), dir.join(DAY_TOML)).unwrap();
    }
    if stop >= Stop::PartlyMoved {
        for file in [ORDERS_CSV, "1-A Sepatu x2.pdf"] {
            fs::rename(partial.join(file), dir.join(file)).unwrap();
        }
    }
    next
}

#[test]
fn a_change_stopped_at_each_step_settles_back_before_the_rename_and_forward_after() {
    let table = [
        (Stop::Begun, Settled::Back { restored: 0 }),
        (Stop::OutputsWritten, Settled::Back { restored: 0 }),
        (Stop::Staged, Settled::Back { restored: 0 }),
        (Stop::MovedAside, Settled::Back { restored: 3 }),
        (Stop::Renamed, Settled::Forward { moved: 5 }),
        (Stop::PartlyMoved, Settled::Forward { moved: 3 }),
    ];
    for (stop, settled) in table {
        let (_data, folder) = saved_date(&format!("stop-{stop:?}"));
        let before = read(&folder).day().clone();
        let next = amend_until(&folder, stop);
        let opened = open_date(&folder, false).unwrap();
        assert_eq!(opened.settled, settled, "{stop:?}");
        let committed = matches!(settled, Settled::Forward { .. });
        let (want, tag) = if committed {
            (&next, "two")
        } else {
            (&before, "one")
        };
        let files = &opened.files;
        assert_eq!(files.day(), want, "{stop:?}");
        assert!(
            files.damage().is_none() && files.changed().is_empty(),
            "{stop:?}"
        );
        assert!(files.writable() && opened.outputs.is_empty(), "{stop:?}");
        for output in outputs(1) {
            let bytes = fs::read_to_string(folder.dir().join(&output.file)).unwrap();
            assert_eq!(bytes, format!("{} {tag}", output.file), "{stop:?}");
        }
        assert!(!partial_dir(folder.dir()).exists(), "{stop:?}");
    }
}

fn rewrite(folder: &DateFolder, name: &str, edit: impl Fn(String) -> String) {
    let path = folder.dir().join(name);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(&path, edit(text)).unwrap();
}

/// A cell changed and saved again as Excel saves: a BOM, CRLF.
fn as_excel_saves(text: String) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let edited = lines[1].replacen("Toko Alfa", "Toko Beta", 1);
    let mut rows = vec![lines[0], edited.as_str()];
    rows.extend(&lines[2..]);
    format!("\u{feff}{}\r\n", rows.join("\r\n"))
}

#[test]
fn an_orders_csv_edited_by_hand_is_written_only_once_accepted() {
    let (_data, folder) = saved_date("csv-edited");
    rewrite(&folder, ORDERS_CSV, as_excel_saves);
    let files = read(&folder);
    let changed = ChangedFile {
        file: ORDERS_CSV,
        missing: false,
    };
    assert_eq!(files.changed(), [changed]);
    assert!(!files.writable());
    assert!(matches!(files.begin(), Err(StoreError::FilesChanged)));

    let mut accepted = DateFiles::read(&folder, true).unwrap();
    assert!(accepted.writable() && accepted.damage().is_none());
    let day = accepted.day().clone();
    let shop = &day.live[&BatchId::new(1)].saved.orders[0].shop;
    assert_eq!(shop.as_deref(), Some("Toko Beta"));
    accepted.change(day.clone()).unwrap();
    let again = read(&folder);
    assert!(again.changed().is_empty() && again.writable());
    assert_eq!(again.day(), &day);
    let text = fs::read_to_string(folder.dir().join(ORDERS_CSV)).unwrap();
    assert!(
        !text.starts_with('\u{feff}') && !text.contains('\r'),
        "written as the program writes"
    );
}

#[test]
fn an_orders_csv_deleted_is_named_and_never_written() {
    let (_data, folder) = saved_date("csv-deleted");
    fs::remove_file(folder.dir().join(ORDERS_CSV)).unwrap();
    for accept in [false, true] {
        let files = DateFiles::read(&folder, accept).unwrap();
        let missing = ChangedFile {
            file: ORDERS_CSV,
            missing: true,
        };
        assert_eq!(files.changed(), [missing], "accept {accept}");
        assert!(files.damage().is_none());
        assert!(files.day().live[&BatchId::new(1)].saved.orders.is_empty());
        assert!(!files.writable(), "accept {accept}");
        assert!(matches!(files.begin(), Err(StoreError::FilesChanged)));
    }
}

#[test]
fn an_orders_csv_saved_in_another_code_page_is_never_accepted() {
    let (_data, folder) = saved_date("csv-ansi");
    let path = folder.dir().join(ORDERS_CSV);
    let mut bytes = fs::read(&path).unwrap();
    bytes.extend([0xe9, b'\n']);
    fs::write(&path, bytes).unwrap();
    assert_eq!(read(&folder).changed().len(), 1);
    let damage = DateFiles::read(&folder, true)
        .unwrap()
        .damage()
        .cloned()
        .unwrap();
    assert_eq!(damage.file, ORDERS_CSV);
    assert!(damage.reason.contains("UTF-8"), "{damage}");
}

#[test]
fn a_day_toml_edited_by_hand_or_of_another_date_is_damage() {
    let (data, folder) = saved_date("day-damaged");
    let other = DateFolder::new(data.path(), date(2026, 10, 8));
    fs::create_dir_all(other.dir()).unwrap();
    for name in [DAY_TOML, ORDERS_CSV, ORDER_CONTENTS_TOML] {
        fs::copy(folder.dir().join(name), other.dir().join(name)).unwrap();
    }
    let damage = read(&other).damage().cloned().unwrap();
    assert_eq!(damage.file, DAY_TOML);
    assert!(damage.reason.contains("2026-10-07"), "{damage}");

    rewrite(&folder, DAY_TOML, |text| {
        text.replace("\"default\"", "\"harian\"")
    });
    let files = read(&folder);
    assert_eq!(files.damage().map(|d| d.file), Some(DAY_TOML));
    assert!(!files.writable());
    assert!(matches!(files.begin(), Err(StoreError::Damaged(_))));
}

#[test]
fn an_orders_csv_row_of_a_batch_day_toml_lacks_is_damage_once_accepted() {
    let (_data, folder) = saved_date("csv-batch");
    rewrite(&folder, ORDERS_CSV, |text| {
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        lines[2] = lines[2].replace(",2026-10-08,1,A,", ",2026-10-08,9,A,");
        format!("{}\n", lines.join("\n"))
    });
    assert!(
        read(&folder).damage().is_none(),
        "named as changed until accepted"
    );
    let damage = DateFiles::read(&folder, true)
        .unwrap()
        .damage()
        .cloned()
        .unwrap();
    assert_eq!((damage.file, damage.line), (ORDERS_CSV, Some(3)));
    assert!(damage.reason.contains("batch 9"), "{damage}");
}

#[test]
fn a_copy_that_read_the_date_before_another_committed_is_refused() {
    let (_data, folder) = saved_date("two-copies");
    let mut first = read(&folder);
    let second = read(&folder);
    let mut next = first.day().clone();
    next.set_printed(BatchId::new(1), "Z", true).unwrap();
    first.change(next).unwrap();
    assert!(!first.changed_on_disk());
    assert!(second.changed_on_disk());
    assert!(matches!(
        second.begin(),
        Err(StoreError::DateChanged { .. })
    ));
    assert!(!partial_dir(folder.dir()).exists());

    let again = read(&folder);
    assert!(again.day().live[&BatchId::new(1)].printed.contains("Z"));
    again.begin().unwrap();
    again.discard().unwrap();
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn a_date_still_holding_its_journal_is_named_and_left_as_it_is() {
    let (_data, folder) = date_folder("journal");
    let partial = partial_dir(folder.dir());
    fs::create_dir_all(&partial).unwrap();
    fs::write(partial.join(DAY_TOML), b"made up").unwrap();
    fs::write(folder.dir().join(packing_store::JOURNAL), b"{}\n").unwrap();
    let before = names(folder.dir());

    let opened = open_date(&folder, false).unwrap();
    assert_eq!(opened.settled, Settled::Nothing);
    let files = &opened.files;
    assert!(files.has_journal() && !files.writable());
    let damage = files.damage().unwrap();
    assert!(
        damage.reason.contains("tools/migrate-journal.py"),
        "{damage}"
    );
    assert!(matches!(files.begin(), Err(StoreError::Damaged(_))));
    assert_eq!(names(folder.dir()), before);
    assert!(
        partial.join(DAY_TOML).is_file(),
        "the .partial is not settled"
    );
}

/// A design file as the script writes it: LF line ends.
fn expected(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/store/expected")
        .join(name);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

/// `body` with its last line: `# sha256: ` and the SHA-256 of `body`.
fn sealed(body: &str) -> String {
    format!("{body}# sha256: {:x}\n", Sha256::digest(body.as_bytes()))
}

#[test]
fn a_date_converted_by_the_script_opens_as_its_files_show_it() {
    let (_data, folder) = date_folder("converted");
    fs::create_dir_all(folder.dir()).unwrap();
    for name in [ORDERS_CSV, ORDER_CONTENTS_TOML] {
        fs::write(folder.dir().join(name), expected(name)).unwrap();
    }
    let day_toml = expected(DAY_TOML);
    let (body, _) = unseal(&day_toml).unwrap();
    let none_kept = "\n[[label_batches.left_out]]\norder_id = \"580000000000000002\"\npdf = 1\n\
                     page_start = 5\npage_end = 5\nreason = \"repeat_none_kept\"\n";
    let day_toml = sealed(&format!("{body}{none_kept}"));
    fs::write(folder.dir().join(DAY_TOML), day_toml).unwrap();

    let opened = open_date(&folder, false).unwrap();
    let files = &opened.files;
    assert!(files.damage().is_none() && files.changed().is_empty() && files.writable());
    let live = &files.day().live[&BatchId::new(1)];
    assert_eq!(live.saved.orders.len(), 3);
    assert_eq!(live.sent.get("A"), Some(&time("2026-10-07T09:14:00+07:00")));
    assert!(live.printed.contains("A") && !live.printed.contains("Z"));
    let reasons: Vec<&LeftOutReason> = live.saved.left_out.iter().map(|c| &c.reason).collect();
    assert!(matches!(
        reasons[..],
        [LeftOutReason::Repeat { .. }, LeftOutReason::RepeatNoneKept]
    ));
}
