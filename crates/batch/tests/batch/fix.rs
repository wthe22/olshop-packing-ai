//! Check data's Check and Fix (step 21) on the repeat fixture: a date checked as its files are, a
//! group PDF that does not match noted and the Fix done, what differs from the labels named and put
//! right, the courier problems of the problems fixture kept by type, and what stops it: an input
//! gone, a record file missing.

use packing_batch::{CheckRequest, Checked, Difference, Field, FixOutcome, check_date, commit_fix};
use packing_engine::ids::CourierCode;
use packing_store::{
    CHECKSUM_TOML, DAY_TOML, ORDER_CONTENTS_CSV, PAGES_CSV, PROBLEMS_TOML, SUMMARY_TOML, StoreError,
};

use super::*;

impl Day {
    /// The date read from disk again, then checked against its labels.
    fn check(&mut self) -> Result<Checked, BatchError> {
        self.files = DateFiles::read(&self.folder).unwrap();
        let (progress, _) = mpsc::channel();
        let request = CheckRequest {
            worker: &self.worker,
            workflows: &self.workflows,
            accounts: &self.accounts,
            progress,
            cancel: Default::default(),
        };
        check_date(&request, &self.files)
    }

    fn texts(&self) -> [Vec<u8>; 6] {
        [
            PAGES_CSV,
            ORDER_CONTENTS_CSV,
            PROBLEMS_TOML,
            SUMMARY_TOML,
            CHECKSUM_TOML,
            DAY_TOML,
        ]
        .map(|name| fs::read(self.folder.dir().join(name)).unwrap_or_default())
    }
}

fn committed(outcome: FixOutcome) {
    match outcome {
        FixOutcome::Committed { after_commit } => assert!(after_commit.is_empty()),
        FixOutcome::Findings(findings) => panic!("the Fix stopped: {findings:?}"),
    }
}

#[test]
fn a_pages_csv_saved_by_excel_is_checked_as_it_is_and_fixed_back_the_same() {
    let Some(mut day) = day("batch-fix-excel") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let before = day.texts();
    let csv = day.folder.dir().join(PAGES_CSV);
    let text = String::from_utf8(before[0].clone()).unwrap();
    fs::write(&csv, format!("\u{feff}{}", text.replace('\n', "\r\n"))).unwrap();
    let changed = DateFiles::read(&day.folder).unwrap();
    assert!(
        !changed.changed().is_empty() && changed.writable(),
        "named, and read as it is"
    );
    let checked = day.check().unwrap();
    assert!(checked.differences.is_empty(), "the same orders");
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    assert_eq!(day.texts(), before, "the same files");
    assert!(no_change_left(&day.folder));
}

#[test]
fn a_record_file_missing_stops_it_and_writes_nothing() {
    let Some(mut day) = day("batch-fix-missing") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    fs::remove_file(day.folder.dir().join(PROBLEMS_TOML)).unwrap();
    let before = day.texts();
    let Err(BatchError::Store(StoreError::FilesChanged)) = day.check() else {
        panic!("a date missing problems.toml is checked");
    };
    assert_eq!(day.texts(), before, "nothing written");
}

#[test]
fn a_group_pdf_that_does_not_match_is_noted_on_its_batch_and_the_fix_goes_on() {
    let Some(mut day) = day("batch-fix-group") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    fs::copy(testdata(INPUTS[0]), day.output(GROUP_FILE)).unwrap();
    let checked = day.check().unwrap();
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    assert!(no_change_left(&day.folder));
    let opened = DateFiles::read(&day.folder).unwrap();
    let errors = &opened.day().live[&BatchId::FIRST].saved.errors;
    assert!(!errors.is_empty(), "noted in problems.toml");
    assert!(
        errors.iter().all(|e| e.group.is_some() || e.pdf.is_some()),
        "each about its group PDF or input: {errors:?}"
    );

    // The group PDF deleted by Cleanup: a Fix does not look at it, and what was noted on it stays.
    fs::remove_file(day.output(GROUP_FILE)).unwrap();
    let checked = day.check().unwrap();
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    let opened = DateFiles::read(&day.folder).unwrap();
    assert!(
        !opened.day().live[&BatchId::FIRST].saved.errors.is_empty(),
        "a group PDF deleted is not looked at: what was noted on it stands"
    );
}

#[test]
fn a_deleted_group_pdf_is_not_looked_for() {
    let Some(mut day) = day("batch-fix-no-group") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    fs::remove_file(day.output(GROUP_FILE)).unwrap();
    let before = day.texts();
    let checked = day.check().unwrap();
    assert!(checked.differences.is_empty(), "the same orders");
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    assert_eq!(day.texts(), before, "the same records");
}

#[test]
fn check_names_what_differs_from_the_labels_and_fix_puts_it_right() {
    let Some(mut day) = day("batch-fix-shop") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let csv = day.folder.dir().join(PAGES_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    let emptied = text.replacen(",Toko Contoh,", ",,", 1);
    assert_ne!(emptied, text, "the fixture names Toko Contoh");
    fs::write(&csv, emptied).unwrap();

    let checked = day.check().unwrap();
    let orders = &day.files.day().live.values().next().unwrap().saved.orders;
    let emptied = orders.iter().find(|order| order.shop.is_none()).unwrap();
    assert_eq!(
        checked.differences,
        vec![Difference {
            batch: BatchId::FIRST,
            order_id: emptied.order_id.clone(),
            field: Field::Shop,
            saved: None,
            label: Some("Toko Contoh".to_string()),
        }]
    );
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    assert_eq!(fs::read_to_string(&csv).unwrap(), text);
    assert!(day.check().unwrap().differences.is_empty());
}

#[test]
fn a_fix_of_a_date_unchanged_writes_the_courier_problems_its_save_wrote() {
    let Some(mut day) = day("batch-fix-couriers") else {
        return skipped();
    };
    let rule = day.workflows.sort_rule("default").unwrap().clone();
    let mut draft = (day.read(&[testdata("labels-problems.pdf")], &rule, None)).unwrap();
    // The owner picks SiCepat for 805, whose J&T site and 12-digit ID name two couriers.
    let conflict = (draft.copies.iter())
        .find(|copy| copy.order_id.as_str() == "580000000000000805")
        .unwrap()
        .first_page();
    draft
        .given
        .couriers
        .insert(conflict, CourierCode::new("sicepat"));
    draft.reclassify(&day.workflows).unwrap();
    let record = saved(day.save(&draft, false)).record;
    let courier_problems = |record: &BatchSaved| -> Vec<(String, String, Option<String>)> {
        let kinds = ["unknown_logo", "unknown_courier", "courier_conflict"];
        (record.warnings.iter())
            .filter(|found| kinds.contains(&found.kind.as_str()))
            .map(|found| {
                let order = found.order_id.as_ref().unwrap().to_string();
                (order, found.kind.as_str().to_string(), found.answer.clone())
            })
            .collect()
    };
    let problem = |order: &str, kind: &str, answer: Option<&str>| {
        let order = format!("580000000000000{order}");
        (order, kind.to_string(), answer.map(str::to_string))
    };
    assert_eq!(
        courier_problems(&record),
        [
            problem("803", "unknown_courier", None),
            problem("804", "unknown_courier", None),
            problem("805", "courier_conflict", Some("sicepat")),
        ],
        "no clue, and clues that name two couriers, the courier picked its answer"
    );

    let checked = day.check().unwrap();
    assert!(checked.differences.is_empty(), "{:?}", checked.differences);
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    let opened = DateFiles::read(&day.folder).unwrap();
    let fixed = &opened.day().live[&record.batch].saved;
    let kinds = |problems: Vec<(String, String, Option<String>)>| -> Vec<(String, String)> {
        problems
            .into_iter()
            .map(|(order, kind, _)| (order, kind))
            .collect()
    };
    assert_eq!(
        kinds(courier_problems(fixed)),
        kinds(courier_problems(&record)),
        "the labels read again give the same types"
    );
}

#[test]
fn an_input_that_is_gone_stops_it_with_its_name() {
    let Some(mut day) = day("batch-fix-input") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    let input = &record.inputs[0];
    fs::remove_file(input_path(
        &day.folder,
        record.batch,
        input.pdf,
        &input.sha256,
    ))
    .unwrap();
    let Err(BatchError::InputChanged { file, .. }) = day.check() else {
        panic!("a missing input is read");
    };
    assert_eq!(file, input.filename);
}

#[test]
fn an_order_id_read_wrong_before_is_paired_by_its_page_and_put_right() {
    let Some(mut day) = day("batch-fix-order-id") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let csv = day.folder.dir().join(PAGES_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    let saved_day = day.files.day().live.values().next().unwrap().saved.clone();
    let order = (saved_day.orders.iter())
        .find(|order| {
            !saved_day
                .left_out
                .iter()
                .any(|left| left.order_id == order.order_id)
        })
        .unwrap();
    let right = order.order_id.as_str().to_string();
    let wrong = format!("{}9", &right[..right.len() - 1]);
    assert_ne!(wrong, right);
    let misread = text.replace(&right, &wrong);
    assert_ne!(misread, text, "pages.csv names the order");
    fs::write(&csv, misread).unwrap();

    let checked = day.check().unwrap();
    assert_eq!(
        checked.differences,
        vec![Difference {
            batch: BatchId::FIRST,
            order_id: OrderId::new(&wrong),
            field: Field::OrderId,
            saved: Some(wrong.clone()),
            label: Some(right.clone()),
        }]
    );
    assert!(checked.pages.is_empty(), "the page is paired");
    reminders::remind(&day, &[&right]);
    committed(commit_fix(&mut day.files, checked.next).unwrap());
    assert_eq!(
        reminders::found(&day),
        [Some(day.folder.date())],
        "a reminder of the order is found under its right ID"
    );
    assert_eq!(fs::read_to_string(&csv).unwrap(), text);
    assert!(day.check().unwrap().differences.is_empty());
}
