//! A change and the open of a date (save.md): a change stopped at each step, resumed or discarded
//! from its working folder alone; a file changed or deleted outside the program, damage, two copies
//! of the app, and a date written as files.md shows it.

use std::fs;
use std::path::Path;

use jiff::civil::date;
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{LeftOutReason, SavedFinding};
use packing_store::{
    CHECKSUM_TOML, CannotDiscard, CannotResume, ChangedFile, Code, CopyIn, DAY_TOML, DateFiles,
    DateFolder, Day, LABEL_PAGES_CSV, OPERATION_TOML, ORDER_CONTENTS_CSV, Operation, OperationKind,
    PROBLEMS_TOML, PROGRESS_TXT, REPLACED, SUMMARY_TOML, StoreError, Unfinished, Work, copy_in,
    discard_unfinished, finish_unfinished, input_name, open_date, reopen_unfinished, sha256_of,
    unfinished, working_dir,
};

use crate::common::*;

/// The steps of a change after it began, in order; a change stopped after each one.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Stop {
    Begun,
    OutputsMade,
    RecordsKept,
    SetAside,
    Switched,
    PartlyMoved,
}

const STOPS: [Stop; 6] = [
    Stop::Begun,
    Stop::OutputsMade,
    Stop::RecordsKept,
    Stop::SetAside,
    Stop::Switched,
    Stop::PartlyMoved,
];

/// Batch 1 saved with bytes naming "one", its input there.
pub fn saved_date(tag: &str) -> (testkit::TempDir, DateFolder) {
    let (data, folder) = date_folder(tag);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    input_file(&folder, 1);
    (data, folder)
}

/// Batch 1 amended to two orders.
pub fn amended() -> packing_engine::record::BatchSaved {
    let mut amended = batch(1, outputs(1));
    amended.orders.truncate(2);
    amended.contents.truncate(1);
    amended
        .outputs
        .retain(|output| output.group.as_deref() != Some("Z"));
    amended
}

/// Each output made into the working folder with bytes naming "two", and checked.
pub fn make_outputs(work: &Work) {
    make_outputs_of(work, &amended());
}

/// [`make_outputs`] of `saved`.
pub fn make_outputs_of(work: &Work, saved: &packing_engine::record::BatchSaved) {
    write_outputs(work.dir(), saved, "two");
    for output in &saved.outputs {
        let sha256 = sha256_of(&work.dir().join(&output.file)).unwrap();
        work.progress(Code::PdfChecked, &[sha256.as_str(), &output.file])
            .unwrap();
    }
}

/// Batch 1 amended, carried out by hand up to `stop` as the program carries it out; the day it
/// leaves.
pub fn amend_until(folder: &DateFolder, stop: Stop) -> Day {
    amend_noting(folder, stop, Vec::new())
}

/// [`amend_until`], the check's `findings` kept with the batch as *Save anyway* keeps them.
pub fn amend_noting(folder: &DateFolder, stop: Stop, findings: Vec<SavedFinding>) -> Day {
    amend_work(folder, stop, findings).1
}

/// [`amend_noting`], with the change's working folder.
fn amend_work(folder: &DateFolder, stop: Stop, findings: Vec<SavedFinding>) -> (Work, Day) {
    let files = read(folder);
    let operation = save_operation(&files, &amended(), true);
    let mut next = operation.next_day().unwrap();
    let replaced = operation.remove.clone();
    let work = files.begin(operation).unwrap();
    let (dir, kept) = (folder.dir(), work.dir().join(REPLACED));
    if stop >= Stop::OutputsMade {
        make_outputs(&work);
        if !findings.is_empty() {
            let batch = next.live.get_mut(&BatchId::FIRST).unwrap();
            batch.saved.errors.extend(findings);
            work.stage(&next).unwrap();
        }
    }
    if stop >= Stop::RecordsKept {
        fs::create_dir_all(&kept).unwrap();
        for name in [
            LABEL_PAGES_CSV,
            ORDER_CONTENTS_CSV,
            PROBLEMS_TOML,
            SUMMARY_TOML,
            CHECKSUM_TOML,
            DAY_TOML,
        ] {
            fs::copy(dir.join(name), kept.join(name)).unwrap();
        }
    }
    if stop >= Stop::SetAside {
        for file in &replaced {
            fs::rename(dir.join(file), kept.join(file)).unwrap();
        }
    }
    if stop >= Stop::Switched {
        fs::rename(work.dir().join(DAY_TOML), dir.join(DAY_TOML)).unwrap();
    }
    if stop >= Stop::PartlyMoved {
        for file in [LABEL_PAGES_CSV, "1-A Sepatu x2.pdf"] {
            fs::rename(work.dir().join(file), dir.join(file)).unwrap();
        }
    }
    (work, next)
}

/// The one change left in the data folder.
pub fn left(folder: &DateFolder) -> Unfinished {
    let mut all = unfinished(folder.data_dir()).unwrap();
    assert_eq!(all.len(), 1);
    all.remove(0)
}

/// The date opens whole as `want`, each output's bytes naming `tag`, no change left.
fn opens_as(folder: &DateFolder, want: &Day, tag: &str, at: &str) {
    let opened = open_date(folder).unwrap();
    let files = &opened.files;
    assert_eq!(files.day(), want, "{at}");
    assert!(
        files.damage().is_none() && files.changed().is_empty(),
        "{at}"
    );
    assert!(files.writable() && opened.outputs.is_empty(), "{at}");
    for file in want.live[&BatchId::FIRST].output_files() {
        let bytes = fs::read_to_string(folder.dir().join(&file)).unwrap();
        assert_eq!(bytes, format!("{file} {tag}"), "{at}");
    }
    assert!(no_change_left(folder), "{at}");
}

#[test]
fn a_change_stopped_at_each_step_is_resumed_whole() {
    for stop in STOPS {
        let (_data, folder) = saved_date(&format!("resume-{stop:?}"));
        let next = amend_until(&folder, stop);
        let change = left(&folder);
        assert_eq!(change.switched, stop >= Stop::Switched, "{stop:?}");
        assert_eq!(
            (change.date, change.batch),
            (folder.date(), Some(BatchId::FIRST))
        );
        let kind = change.operation.as_ref().map(|op| op.operation);
        assert_eq!(kind, Some(OperationKind::Amend), "{stop:?}");
        assert_eq!(
            (change.resume, change.discard),
            (Ok(()), Ok(())),
            "{stop:?}"
        );
        if change.switched {
            let finished = finish_unfinished(folder.data_dir(), &change.name).unwrap();
            assert!(finished.left_out.is_empty(), "{stop:?}");
        } else {
            let (work, operation) = reopen_unfinished(folder.data_dir(), &change.name).unwrap();
            make_outputs(&work);
            let after = read(&folder)
                .commit(&work, operation.next_day().unwrap())
                .unwrap();
            assert!(after.is_empty(), "{stop:?}");
        }
        opens_as(&folder, &next, "two", &format!("{stop:?}"));
    }
}

/// Windows can say the rename of `day.toml` failed after it did it: the change is saved then.
#[test]
fn a_change_given_up_after_its_switch_stays_to_be_finished() {
    let (_data, folder) = saved_date("given-up-switched");
    let (work, next) = amend_work(&folder, Stop::Switched, Vec::new());
    read(&folder).discard(work).unwrap();
    let change = left(&folder);
    assert!(change.switched && change.resume.is_ok());
    finish_unfinished(folder.data_dir(), &change.name).unwrap();
    opens_as(&folder, &next, "two", "finished");
}

#[test]
fn a_change_stopped_at_each_step_is_discarded_whole() {
    for stop in STOPS {
        let (_data, folder) = saved_date(&format!("discard-{stop:?}"));
        let before = read(&folder).day().clone();
        amend_until(&folder, stop);
        discard_unfinished(folder.data_dir(), &left(&folder).name).unwrap();
        opens_as(&folder, &before, "one", &format!("{stop:?}"));
    }
}

#[test]
fn progress_txt_names_each_step_in_codes() {
    let (_data, folder) = saved_date("progress-codes");
    amend_until(&folder, Stop::OutputsMade);
    let change = left(&folder);
    let codes: Vec<Code> = change.steps.iter().map(|step| step.code).collect();
    assert_eq!(
        codes[..3],
        [Code::Started, Code::OperationWritten, Code::RecordsWritten]
    );
    assert_eq!(change.steps[0].fields, ["amend"]);
    let dir = working_dir(folder.data_dir()).join(&change.name);
    let text = fs::read_to_string(dir.join(PROGRESS_TXT)).unwrap();
    let second: Vec<&str> = text.lines().nth(1).unwrap().split('\t').collect();
    assert_eq!(second[1], "operation_written");
    assert_eq!(second[2].len(), 64, "the SHA-256 of operation.toml");
}

/// A damage done to a working folder, by its name.
type Damage = (&'static str, fn(&Path));

#[test]
fn an_operation_toml_damaged_or_not_named_cannot_be_resumed_but_is_discarded() {
    let damages: [Damage; 2] = [
        ("damaged", |dir| {
            let path = dir.join(OPERATION_TOML);
            let text = fs::read_to_string(&path).unwrap();
            fs::write(&path, text.replacen("amend", "save", 1)).unwrap();
        }),
        ("not named", |dir| {
            let path = dir.join(PROGRESS_TXT);
            let text = fs::read_to_string(&path).unwrap();
            let kept: Vec<&str> = text
                .lines()
                .filter(|line| !line.contains("operation_written"))
                .collect();
            fs::write(&path, format!("{}\n", kept.join("\n"))).unwrap();
        }),
    ];
    for (tag, damage) in damages {
        let (_data, folder) = saved_date(&format!("operation-{}", tag.replace(' ', "-")));
        let before = read(&folder).day().clone();
        amend_until(&folder, Stop::SetAside);
        let name = left(&folder).name;
        damage(&working_dir(folder.data_dir()).join(&name));
        let change = left(&folder);
        assert!(change.operation.is_none(), "{tag}");
        assert_eq!(change.resume, Err(CannotResume::NoOperation), "{tag}");
        assert!(
            reopen_unfinished(folder.data_dir(), &name).is_err(),
            "{tag}"
        );
        discard_unfinished(folder.data_dir(), &name).unwrap();
        opens_as(&folder, &before, "one", tag);
    }
}

#[test]
fn a_date_changed_after_the_change_began_cannot_be_resumed() {
    let (data, folder) = saved_date("date-changed");
    amend_until(&folder, Stop::OutputsMade);
    let name = left(&folder).name;
    let (dir, away) = (
        working_dir(data.path()).join(&name),
        data.path().join("away"),
    );
    fs::rename(&dir, &away).unwrap();
    let mut files = read(&folder);
    let mut marked = files.day().clone();
    marked.set_printed(BatchId::FIRST, "Z", true).unwrap();
    files.change(OperationKind::Mark, marked.clone()).unwrap();
    fs::rename(&away, &dir).unwrap();

    assert_eq!(left(&folder).resume, Err(CannotResume::DateChanged));
    discard_unfinished(data.path(), &name).unwrap();
    opens_as(&folder, &marked, "one", "discarded");
}

#[test]
fn a_date_with_a_change_left_takes_no_other() {
    let (_data, folder) = saved_date("one-change");
    amend_until(&folder, Stop::Begun);
    let files = read(&folder);
    let refused = files.begin(Operation::new(OperationKind::Mark, files.day()));
    assert!(
        matches!(refused, Err(StoreError::Unfinished { .. })),
        "{refused:?}"
    );
}

#[test]
fn after_the_switch_a_damaged_copy_of_the_date_cannot_be_discarded_but_is_resumed() {
    let (_data, folder) = saved_date("kept-damaged");
    let next = amend_until(&folder, Stop::Switched);
    let name = left(&folder).name;
    let kept = working_dir(folder.data_dir()).join(&name).join(REPLACED);
    fs::write(kept.join(DAY_TOML), "damaged\n").unwrap();
    let change = left(&folder);
    assert_eq!(
        change.discard,
        Err(CannotDiscard::KeptRecordsDamaged(DAY_TOML))
    );
    assert!(discard_unfinished(folder.data_dir(), &name).is_err());
    finish_unfinished(folder.data_dir(), &name).unwrap();
    opens_as(&folder, &next, "two", "resumed");
}

#[test]
fn after_the_switch_a_made_pdf_not_proven_whole_is_left_out() {
    let (_data, folder) = saved_date("left-out");
    amend_until(&folder, Stop::Switched);
    let name = left(&folder).name;
    let file = "1-A Sepatu x2.pdf";
    fs::write(working_dir(folder.data_dir()).join(&name).join(file), "cut").unwrap();
    let finished = finish_unfinished(folder.data_dir(), &name).unwrap();
    assert_eq!(finished.left_out, [file]);
    let opened = open_date(&folder).unwrap();
    let missing: Vec<&str> = opened.outputs.iter().map(|m| m.file.as_str()).collect();
    assert_eq!(missing, [file], "shown missing, to make again");
    assert!(no_change_left(&folder));
}

#[test]
fn a_discard_after_the_switch_stopped_halfway_is_run_again() {
    let (_data, folder) = saved_date("discard-again");
    let before = read(&folder).day().clone();
    amend_until(&folder, Stop::PartlyMoved);
    let name = left(&folder).name;
    let work = working_dir(folder.data_dir()).join(&name);
    let mut progress = fs::read_to_string(work.join(PROGRESS_TXT)).unwrap();
    progress.push_str("2026-10-07T09:40:00+07:00\ttaken_out\n");
    fs::write(work.join(PROGRESS_TXT), progress).unwrap();
    let kept = work.join(REPLACED);
    for file in ["1-A Sepatu x2.pdf", LABEL_PAGES_CSV] {
        fs::rename(kept.join(file), folder.dir().join(file)).unwrap();
    }
    let change = left(&folder);
    assert!(change.switched && change.discard.is_ok());
    discard_unfinished(folder.data_dir(), &name).unwrap();
    opens_as(&folder, &before, "one", "discarded again");
}

/// The first save of the date, its input copied in from `source`, stopped right after the switch;
/// the name of its change and of its input.
fn first_save_switched(folder: &DateFolder, source: &Path) -> (String, String) {
    fs::write(source, b"%PDF-1.4 made up labels").unwrap();
    let sha256 = sha256_of(source).unwrap();
    let mut saved = batch(1, outputs(1));
    saved.inputs[0].sha256 = sha256.clone();
    let files = read(folder);
    let mut operation = save_operation(&files, &saved, false);
    let file = input_name(BatchId::FIRST, PdfId::FIRST, &sha256);
    operation.copy = vec![CopyIn {
        file: file.clone(),
        source: source.to_path_buf(),
        sha256,
        size: fs::metadata(source).unwrap().len(),
    }];
    let copy = operation.copy[0].clone();
    let work = files.begin(operation).unwrap();
    copy_in(&copy, work.dir()).unwrap();
    write_outputs(work.dir(), &saved, "one");
    for output in &saved.outputs {
        let sha256 = sha256_of(&work.dir().join(&output.file)).unwrap();
        work.progress(Code::PdfChecked, &[sha256.as_str(), &output.file])
            .unwrap();
    }
    let kept = work.dir().join(REPLACED);
    fs::create_dir_all(&kept).unwrap();
    fs::write(kept.join(DAY_TOML), "").unwrap();
    fs::create_dir_all(folder.dir()).unwrap();
    fs::rename(work.dir().join(DAY_TOML), folder.dir().join(DAY_TOML)).unwrap();
    (left(folder).name, file)
}

#[test]
fn after_the_switch_an_input_copy_damaged_is_copied_again_from_its_source() {
    let (data, folder) = date_folder("input-again");
    let source = data.path().join("labels_1.pdf");
    let (name, file) = first_save_switched(&folder, &source);
    let work = working_dir(folder.data_dir()).join(&name);
    fs::write(work.join(&file), b"%PDF-1.4 cut").unwrap();
    finish_unfinished(folder.data_dir(), &name).unwrap();
    assert_eq!(
        fs::read(folder.dir().join(&file)).unwrap(),
        fs::read(&source).unwrap()
    );
    assert!(no_change_left(&folder));
    let opened = open_date(&folder).unwrap();
    assert!(opened.inputs.is_empty() && opened.outputs.is_empty());
}

#[test]
fn after_the_switch_a_first_save_is_discarded_to_an_empty_date_with_or_without_its_operation() {
    for whole in [true, false] {
        let (data, folder) = date_folder(&format!("first-discarded-{whole}"));
        let (name, file) = first_save_switched(&folder, &data.path().join("labels_1.pdf"));
        let work = working_dir(folder.data_dir()).join(&name);
        for moved in [LABEL_PAGES_CSV, "1-A Sepatu x2.pdf"] {
            fs::rename(work.join(moved), folder.dir().join(moved)).unwrap();
        }
        if !whole {
            fs::write(work.join(OPERATION_TOML), "damaged").unwrap();
        }
        let change = left(&folder);
        assert!(change.switched && change.discard.is_ok(), "{whole}");
        assert_eq!(change.operation.is_some(), whole);
        discard_unfinished(folder.data_dir(), &name).unwrap();
        let there: Vec<String> = fs::read_dir(folder.dir())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(there.is_empty(), "{whole}: {there:?}, {file} brought in");
        assert!(no_change_left(&folder));
    }
}

#[test]
fn after_the_switch_records_found_nowhere_else_are_written_from_the_operation() {
    let (_data, folder) = saved_date("records-from-operation");
    let next = amend_until(&folder, Stop::Switched);
    let name = left(&folder).name;
    let work = working_dir(folder.data_dir()).join(&name);
    for file in [LABEL_PAGES_CSV, ORDER_CONTENTS_CSV] {
        fs::remove_file(work.join(file)).unwrap();
    }
    assert!(left(&folder).resume.is_ok());
    finish_unfinished(folder.data_dir(), &name).unwrap();
    opens_as(&folder, &next, "two", "written from operation.toml");

    let (_data, folder) = saved_date("records-gone");
    amend_until(&folder, Stop::Switched);
    let name = left(&folder).name;
    let work = working_dir(folder.data_dir()).join(&name);
    fs::remove_file(work.join(LABEL_PAGES_CSV)).unwrap();
    fs::write(work.join(OPERATION_TOML), "damaged").unwrap();
    assert_eq!(left(&folder).resume, Err(CannotResume::NoOperation));
}

#[test]
fn a_discarded_undo_takes_back_only_its_own_copies_from_the_owners_folder() {
    let (data, folder) = saved_date("undo-copies");
    let input = input_name(BatchId::FIRST, PdfId::FIRST, &sha('a'));
    for (out, theirs) in [("copies", true), ("copies only", false)] {
        let out = data.path().join(out);
        let files = read(&folder);
        let mut next = files.day().clone();
        let gone = next.revert(BatchId::FIRST).unwrap();
        let mut operation = Operation::new(OperationKind::Undo, &next);
        operation.remove = gone.output_files();
        operation.remove.push(input.clone());
        operation.copy_out_to = Some(out.clone());
        fs::create_dir_all(&out).unwrap();
        fs::copy(folder.dir().join(&input), out.join(&input)).unwrap();
        if theirs {
            fs::write(out.join("mine.txt"), "the owner's").unwrap();
        }
        files.begin(operation).unwrap();
        discard_unfinished(folder.data_dir(), &left(&folder).name).unwrap();
        assert!(!out.join(&input).exists(), "{theirs}");
        assert_eq!(out.join("mine.txt").exists(), theirs);
        assert_eq!(out.exists(), theirs, "a folder of copies alone goes");
        assert!(folder.dir().join(&input).exists() && no_change_left(&folder));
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
fn an_orders_csv_edited_by_hand_is_named_read_as_it_is_and_written_again() {
    let (_data, folder) = saved_date("csv-edited");
    rewrite(&folder, LABEL_PAGES_CSV, as_excel_saves);
    let changed = ChangedFile {
        file: LABEL_PAGES_CSV,
        missing: false,
    };
    let mut accepted = DateFiles::read(&folder).unwrap();
    assert_eq!(accepted.changed(), [changed]);
    assert!(accepted.writable() && accepted.damage().is_none());
    let day = accepted.day().clone();
    let shop = &day.live[&BatchId::new(1)].saved.orders[0].shop;
    assert_eq!(shop.as_deref(), Some("Toko Beta"));
    accepted.change(OperationKind::Mark, day.clone()).unwrap();
    let again = read(&folder);
    assert!(again.changed().is_empty() && again.writable());
    assert_eq!(again.day(), &day);
    let text = fs::read_to_string(folder.dir().join(LABEL_PAGES_CSV)).unwrap();
    assert!(
        !text.starts_with('\u{feff}') && !text.contains('\r'),
        "written as the program writes"
    );
}

#[test]
fn a_made_up_input_hash_is_read_and_its_input_only_warned_about_as_changed() {
    let (_data, folder) = saved_date("made-up-hash");
    let real = "a".repeat(64);
    rewrite(&folder, DAY_TOML, |text| {
        text.replace(&real, "made-up-hash")
    });
    let stored = |short: &str| folder.dir().join(format!("1 Input 01 {short}.pdf"));
    fs::rename(stored(&real[..12]), stored("made-up-hash")).unwrap();
    let opened = open_date(&folder).unwrap();
    assert!(
        opened.files.damage().is_none(),
        "{:?}",
        opened.files.damage()
    );
    assert!(opened.files.writable());
    let states: Vec<_> = opened.inputs.iter().map(|input| input.state).collect();
    assert_eq!(states, [packing_store::InputState::Changed]);
}

#[test]
fn a_kept_for_speed_file_deleted_is_named_and_written_again_by_the_next_change() {
    let (_data, folder) = saved_date("speed-deleted");
    let summary = fs::read_to_string(folder.dir().join(SUMMARY_TOML)).unwrap();
    for name in [SUMMARY_TOML, CHECKSUM_TOML] {
        fs::remove_file(folder.dir().join(name)).unwrap();
    }
    let mut files = read(&folder);
    let missing = |file| ChangedFile {
        file,
        missing: true,
    };
    assert_eq!(
        files.changed(),
        [missing(SUMMARY_TOML), missing(CHECKSUM_TOML)]
    );
    assert!(files.damage().is_none() && files.writable());
    assert_eq!(files.day().live[&BatchId::new(1)].saved.orders.len(), 3);
    let mut next = files.day().clone();
    next.set_printed(BatchId::new(1), "Z", true).unwrap();
    files.change(OperationKind::Mark, next).unwrap();
    let again = read(&folder);
    assert!(again.changed().is_empty());
    assert_eq!(
        fs::read_to_string(folder.dir().join(SUMMARY_TOML)).unwrap(),
        summary
    );
}

#[test]
fn a_date_of_a_newer_minor_version_is_read_and_never_written() {
    let versions = [
        (DAY_TOML, "schema = \"4.1\"", "schema = \"4.2\""),
        (DAY_TOML, "sort_rule_syntax = 2", "sort_rule_syntax = 3"),
        (LABEL_PAGES_CSV, ",schema:1.1", ",colour,schema:1.2"),
        (ORDER_CONTENTS_CSV, ",schema:1.0", ",schema:1.2"),
        (PROBLEMS_TOML, "schema = \"1.0\"", "schema = \"1.1\""),
    ];
    for (file, ours, newer) in versions {
        let (_data, folder) = saved_date(&format!("newer-{file}"));
        let before = read(&folder).day().clone();
        rewrite(&folder, file, |text| {
            assert!(text.contains(ours), "{file}");
            text.replacen(ours, newer, 1)
        });
        let files = read(&folder);
        assert!(files.damage().is_none(), "{file}: {:?}", files.damage());
        assert_eq!(files.day(), &before, "{file} reads as before");
        let refused = files.begin(mark(&files));
        assert!(matches!(refused, Err(StoreError::SavedByNewer)), "{file}");
        assert!(no_change_left(&folder), "{file}");
    }
}

#[test]
fn a_date_that_does_not_say_its_rules_syntax_is_damage() {
    let cases = [
        ("", "sort_rule_syntax is missing"),
        ("sort_rule_syntax = 1\n", "sort_rule_syntax must be 2"),
    ];
    for (line, reason) in cases {
        let (_data, folder) = saved_date("syntax-missing");
        rewrite(&folder, DAY_TOML, |text| {
            text.replace("sort_rule_syntax = 2\n", line)
        });
        let damage = read(&folder).damage().cloned().unwrap();
        assert_eq!((damage.file, damage.reason.as_str()), (DAY_TOML, reason));
    }
}

#[test]
fn a_problem_of_a_type_this_copy_does_not_know_is_damage() {
    let (_data, folder) = saved_date("type-unknown");
    rewrite(&folder, PROBLEMS_TOML, |text| {
        text.replace("type = \"repeat\"", "type = \"made_up\"")
    });
    let damage = read(&folder).damage().cloned().unwrap();
    assert_eq!(damage.file, PROBLEMS_TOML);
    assert!(damage.reason.contains("made_up"), "{damage}");
}

#[test]
fn a_pages_csv_deleted_is_named_and_never_written() {
    let (_data, folder) = saved_date("csv-deleted");
    fs::remove_file(folder.dir().join(LABEL_PAGES_CSV)).unwrap();
    let files = DateFiles::read(&folder).unwrap();
    let missing = ChangedFile {
        file: LABEL_PAGES_CSV,
        missing: true,
    };
    assert_eq!(files.changed(), [missing]);
    assert!(files.damage().is_none());
    assert!(files.day().live[&BatchId::new(1)].saved.orders.is_empty());
    assert!(!files.writable());
    assert!(matches!(
        files.begin(mark(&files)),
        Err(StoreError::FilesChanged)
    ));
}

#[test]
fn a_pages_csv_saved_in_another_code_page_is_damage() {
    let (_data, folder) = saved_date("csv-ansi");
    let path = folder.dir().join(LABEL_PAGES_CSV);
    let mut bytes = fs::read(&path).unwrap();
    bytes.extend([0xe9, b'\n']);
    fs::write(&path, bytes).unwrap();
    assert_eq!(read(&folder).changed().len(), 1);
    let damage = DateFiles::read(&folder).unwrap().damage().cloned().unwrap();
    assert_eq!(damage.file, LABEL_PAGES_CSV);
    assert!(damage.reason.contains("UTF-8"), "{damage}");
}

#[test]
fn a_day_toml_of_another_date_is_damage_and_one_edited_by_hand_is_read_with_a_warning() {
    let (data, folder) = saved_date("day-damaged");
    let other = DateFolder::new(data.path(), date(2026, 10, 8));
    fs::create_dir_all(other.dir()).unwrap();
    for name in [DAY_TOML, LABEL_PAGES_CSV, ORDER_CONTENTS_CSV] {
        fs::copy(folder.dir().join(name), other.dir().join(name)).unwrap();
    }
    let damage = read(&other).damage().cloned().unwrap();
    assert_eq!(damage.file, DAY_TOML);
    assert!(damage.reason.contains("Wed, 7 Oct 2026"), "{damage}");

    rewrite(&folder, DAY_TOML, |text| {
        text.replace("\"default\"", "\"harian\"")
    });
    let files = read(&folder);
    assert!(files.damage().is_none(), "{:?}", files.damage());
    let changed = ChangedFile {
        file: DAY_TOML,
        missing: false,
    };
    assert_eq!(files.changed(), [changed]);
    assert!(files.writable());
}

#[test]
fn a_pages_csv_row_of_another_batch_or_a_page_missing_is_damage() {
    let (_data, folder) = saved_date("csv-batch");
    rewrite(&folder, LABEL_PAGES_CSV, |text| {
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        lines[2] = lines[2].replacen("1,2,1,", "1,2,9,", 1);
        format!("{}\n", lines.join("\n"))
    });
    assert_eq!(read(&folder).changed().len(), 1);
    let damage = DateFiles::read(&folder).unwrap().damage().cloned().unwrap();
    assert_eq!((damage.file, damage.line), (LABEL_PAGES_CSV, Some(3)));
    assert!(
        damage.reason.contains("belongs to batch 1, not to batch 9"),
        "{damage}"
    );

    rewrite(&folder, LABEL_PAGES_CSV, |text| {
        let mut lines: Vec<&str> = text.lines().collect();
        lines.remove(2);
        format!("{}\n", lines.join("\n"))
    });
    let damage = DateFiles::read(&folder).unwrap().damage().cloned().unwrap();
    assert_eq!((damage.file, damage.line), (LABEL_PAGES_CSV, Some(3)));
    assert!(damage.reason.contains("page 2 is missing"), "{damage}");
}

#[test]
fn a_copy_that_read_the_date_before_another_committed_is_refused() {
    let (_data, folder) = saved_date("two-copies");
    let mut first = read(&folder);
    let second = read(&folder);
    let mut next = first.day().clone();
    next.set_printed(BatchId::new(1), "Z", true).unwrap();
    first.change(OperationKind::Mark, next).unwrap();
    assert!(!first.changed_on_disk());
    assert!(second.changed_on_disk());
    assert!(matches!(
        second.begin(mark(&second)),
        Err(StoreError::DateChanged)
    ));
    assert!(no_change_left(&folder));

    let again = read(&folder);
    assert!(again.day().live[&BatchId::new(1)].printed.contains("Z"));
    let work = again.begin(mark(&again)).unwrap();
    again.discard(work).unwrap();
    assert!(no_change_left(&folder));
}

/// A mark of the date as read, which changes nothing.
fn mark(files: &DateFiles) -> Operation {
    Operation::new(OperationKind::Mark, files.day())
}

/// A design file as files.md shows it: LF line ends.
fn expected(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/store/expected")
        .join(name);
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

#[test]
fn a_date_as_files_md_shows_it_opens_as_its_files_show_it() {
    let (_data, folder) = date_folder("converted");
    fs::create_dir_all(folder.dir()).unwrap();
    for name in [
        LABEL_PAGES_CSV,
        ORDER_CONTENTS_CSV,
        PROBLEMS_TOML,
        SUMMARY_TOML,
        CHECKSUM_TOML,
        DAY_TOML,
    ] {
        fs::write(folder.dir().join(name), expected(name)).unwrap();
    }
    let opened = open_date(&folder).unwrap();
    let files = &opened.files;
    assert!(files.damage().is_none() && files.changed().is_empty() && files.writable());
    let live = &files.day().live[&BatchId::new(1)];
    assert_eq!(live.saved.orders.len(), 3);
    assert_eq!(live.sent.get("A"), Some(&time("2026-10-07T09:14:00+07:00")));
    assert!(live.printed.contains("A") && !live.printed.contains("Z"));
    let reasons: Vec<&LeftOutReason> = live.saved.left_out.iter().map(|c| &c.reason).collect();
    let kept = LeftOutReason::Repeat {
        pdf: PdfId::new(1),
        page_start: 1,
    };
    assert_eq!(reasons, [&kept], "the printed copy of the same order");

    rewrite(&folder, PROBLEMS_TOML, |text| {
        text.replace("type = \"repeat\"", "type = \"changed_copies\"")
    });
    let files = read(&folder);
    let live = &files.day().live[&BatchId::new(1)];
    assert_eq!(live.saved.left_out[0].reason, LeftOutReason::RepeatNoneKept);
    let changed = ChangedFile {
        file: PROBLEMS_TOML,
        missing: false,
    };
    assert_eq!(files.changed(), [changed]);
}
