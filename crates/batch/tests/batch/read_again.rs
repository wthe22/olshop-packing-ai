//! Read labels again (step 21) and Check data on the repeat fixture: the files written
//! again from the stored label PDFs, a group PDF that does not match stopping it, what
//! differs from the labels named and put right, and a batch saved with no label order read again
//! as it is, then given the legacy order.

use packing_batch::{
    Difference, Field, ReadAgain, ReadAgainOutcome, ReadAgainRequest, commit_read_again,
    read_labels_again, without_label_order, write_legacy_orders,
};
use packing_engine::label_order::LabelOrder;
use packing_store::{DAY_TOML, ORDER_CONTENTS_TOML, ORDERS_CSV, OperationKind};

use super::*;

impl Day {
    /// The date read from disk again, then its labels read again.
    fn read_again(&mut self, accept: bool) -> Result<ReadAgain, BatchError> {
        self.files = DateFiles::read(&self.folder, accept).unwrap();
        let (progress, _) = mpsc::channel();
        let request = ReadAgainRequest {
            worker: &self.worker,
            workflows: &self.workflows,
            accounts: &self.accounts,
            progress,
            cancel: Default::default(),
        };
        read_labels_again(&request, &self.files)
    }

    fn texts(&self) -> [Vec<u8>; 3] {
        [ORDERS_CSV, ORDER_CONTENTS_TOML, DAY_TOML]
            .map(|name| fs::read(self.folder.dir().join(name)).unwrap_or_default())
    }
}

fn committed(outcome: ReadAgainOutcome) {
    match outcome {
        ReadAgainOutcome::Committed { after_commit } => assert!(after_commit.is_empty()),
        ReadAgainOutcome::Findings(findings) => panic!("the verifier found {findings:?}"),
    }
}

#[test]
fn an_excel_saved_orders_csv_is_written_back_the_same_and_a_deleted_one_with_new_ids() {
    let Some(mut day) = day("batch-read-again") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let before = day.texts();
    let csv = day.folder.dir().join(ORDERS_CSV);
    let text = String::from_utf8(before[0].clone()).unwrap();
    fs::write(&csv, format!("\u{feff}{}", text.replace('\n', "\r\n"))).unwrap();
    let changed = DateFiles::read(&day.folder, false).unwrap();
    assert!(!changed.changed().is_empty() && !changed.writable());
    let read = day.read_again(false).unwrap();
    assert!(read.differences.is_empty(), "the same orders");
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert_eq!(day.texts(), before, "the same files");

    fs::remove_file(&csv).unwrap();
    let read = day.read_again(false).unwrap();
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert!(day.files.writable() && no_change_left(&day.folder));
    let again = day.texts();
    let lines = |bytes: &[u8]| String::from_utf8_lossy(bytes).lines().count();
    assert_eq!(lines(&again[0]), lines(&before[0]));
    assert_ne!(
        again[1], before[1],
        "content IDs go on from order-contents.toml, never given twice"
    );
}

#[test]
fn a_group_pdf_that_does_not_match_stops_it_and_writes_nothing() {
    let Some(mut day) = day("batch-read-again-stop") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    fs::remove_file(day.folder.dir().join(ORDERS_CSV)).unwrap();
    fs::copy(testdata(INPUTS[0]), day.output(GROUP_FILE)).unwrap();
    let before = day.texts();
    let read = day.read_again(false).unwrap();
    let ReadAgainOutcome::Findings(findings) =
        commit_read_again(&mut day.files, read.next).unwrap()
    else {
        panic!("a group PDF of other pages is committed");
    };
    assert!(!findings.errors.is_empty());
    assert_eq!(day.texts(), before, "nothing written");
    assert!(no_change_left(&day.folder));
}

#[test]
fn a_deleted_group_pdf_is_not_looked_for() {
    let Some(mut day) = day("batch-read-again-no-group") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    fs::remove_file(day.output(GROUP_FILE)).unwrap();
    let before = day.texts();
    let read = day.read_again(false).unwrap();
    assert!(read.differences.is_empty(), "the same orders");
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert_eq!(day.texts(), before, "the same records");
}

#[test]
fn check_data_names_what_differs_from_the_labels_and_reading_again_puts_it_right() {
    let Some(mut day) = day("batch-check-data") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let csv = day.folder.dir().join(ORDERS_CSV);
    let text = fs::read_to_string(&csv).unwrap();
    let emptied = text.replacen(",Toko Contoh,", ",,", 1);
    assert_ne!(emptied, text, "the fixture names Toko Contoh");
    fs::write(&csv, emptied).unwrap();

    let read = day.read_again(true).unwrap();
    let order = &day.files.day().live.values().next().unwrap().saved.orders;
    let emptied = order.iter().find(|order| order.shop.is_none()).unwrap();
    assert_eq!(
        read.differences,
        vec![Difference {
            batch: BatchId::FIRST,
            order_id: emptied.order_id.clone(),
            field: Field::Shop,
            saved: None,
            label: Some("Toko Contoh".to_string()),
        }]
    );
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert_eq!(fs::read_to_string(&csv).unwrap(), text);
    assert!(day.read_again(false).unwrap().differences.is_empty());
}

#[test]
fn an_input_that_is_gone_stops_it_with_its_name() {
    let Some(mut day) = day("batch-read-again-input") else {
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
    let Err(BatchError::InputChanged { file, .. }) = day.read_again(false) else {
        panic!("a missing input is read");
    };
    assert_eq!(file, input.filename);
}

#[test]
fn a_batch_saved_with_no_label_order_reads_again_as_it_is_and_is_given_the_legacy_order() {
    let Some(mut day) = day("batch-legacy-order") else {
        return skipped();
    };
    // Printed in the legacy order, as a batch of before v0.10 was.
    let paths: Vec<PathBuf> = INPUTS.iter().map(|name| testdata(name)).collect();
    let mut rule = day.workflows.sort_rule("default").unwrap().clone();
    rule.label_order = LabelOrder::legacy();
    let draft = day.read(&paths, &rule, None).unwrap();
    saved(day.save(&draft, false));
    assert!(
        without_label_order(&day.files).is_empty(),
        "saved today with its order"
    );
    let mut before = day.files.day().clone();
    for live in before.live.values_mut() {
        live.saved.sort_rule.label_order = None;
    }
    day.files.change(OperationKind::Fix, before).unwrap();
    assert_eq!(without_label_order(&day.files), [BatchId::FIRST]);

    let read = day.read_again(false).unwrap();
    assert!(read.differences.is_empty(), "the same orders");
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert_eq!(
        without_label_order(&day.files),
        [BatchId::FIRST],
        "read again, it keeps no label order"
    );

    write_legacy_orders(&mut day.files).unwrap();
    let again = DateFiles::read(&day.folder, false).unwrap();
    assert!(without_label_order(&again).is_empty());
    let rule = &again.day().live[&BatchId::FIRST].saved.sort_rule;
    assert_eq!(rule.label_order, Some(LabelOrder::legacy()));
}

#[test]
fn an_order_id_read_wrong_before_is_paired_by_its_page_and_put_right() {
    let Some(mut day) = day("batch-check-data") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    saved(day.save(&draft, false));
    let csv = day.folder.dir().join(ORDERS_CSV);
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
    assert_ne!(misread, text, "orders.csv names the order");
    fs::write(&csv, misread).unwrap();

    let read = day.read_again(true).unwrap();
    assert_eq!(
        read.differences,
        vec![Difference {
            batch: BatchId::FIRST,
            order_id: OrderId::new(&wrong),
            field: Field::OrderId,
            saved: Some(wrong.clone()),
            label: Some(right.clone()),
        }]
    );
    assert!(read.pages.is_empty(), "the page is paired");
    committed(commit_read_again(&mut day.files, read.next).unwrap());
    assert_eq!(fs::read_to_string(&csv).unwrap(), text);
    assert!(day.read_again(false).unwrap().differences.is_empty());
}
