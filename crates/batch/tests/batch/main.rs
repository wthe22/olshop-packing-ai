//! The batch steps on the repeat fixture (an order printed twice in a row, an order in both
//! inputs): read → plan → save → verify → reopen, a second read of the same files, revert, the
//! marks, amend, a finding that stops the save until *Save anyway*, reprint, restore and the shop
//! prompt.
//!
//! Skipped with a message when `pdfium.dll` has not been downloaded (tools/get-pdfium.sh).

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

use jiff::civil::date;
use packing_batch::{
    BatchError, Draft, ReadRequest, ReprintOutcome, ReprintRequest, RestoreOutcome, RestoreRequest,
    RevertedPdfs, SaveOutcome, SaveRequest, Saved, SummaryOutcome, SummaryRequest, amend,
    check_files, read_draft, reprint, restore, restore_reprint, revert, save, save_summary,
    set_printed, set_sent,
};
use packing_engine::account_questions::ShopQuestion;
use packing_engine::accounts::{Account, ShopAccount, add_shop};
use packing_engine::accounts::{NO_ACCOUNT, account_of_shop};
use packing_engine::copies::Given;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::BatchSaved;
use packing_engine::repeats::LeftOutBecause;
use packing_engine::workflows::{SortRule, Workflows, load_bundled};
use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::worker::PdfWorker;
use packing_store::{DateFiles, DateFolder, input_path, open_date, working_of};
use testkit::{PdfiumGuard, TempDir, shop_accounts, testdata, vendor_dir};

mod range;
mod read_again;
mod resume;

const INPUTS: [&str; 2] = ["labels-repeat-1.pdf", "labels-repeat-2.pdf"];
const APP: &str = "0.3.3";
const GROUP_FILE: &str = "1-Z Lainnya x4.pdf";

/// A date of a fresh data folder, opened, with the worker, the bundled rules and an account for
/// each shop of the repeat fixture.
struct Day {
    folder: DateFolder,
    files: DateFiles,
    workflows: Workflows,
    accounts: Vec<Account>,
    worker: PdfWorker,
    _guard: PdfiumGuard,
    _data: TempDir,
}

fn day(tag: &str) -> Option<Day> {
    let vendor = vendor_dir()?;
    let guard = testkit::pdfium_lock();
    let data = TempDir::new(tag);
    let folder = DateFolder::new(data.path(), date(2026, 10, 8));
    let files = open_date(&folder, false).unwrap().files;
    Some(Day {
        files,
        folder,
        workflows: load_bundled(),
        accounts: shop_accounts(&["Toko Contoh", "Toko Lain"]),
        worker: PdfWorker::spawn(vendor).unwrap(),
        _guard: guard,
        _data: data,
    })
}

impl Day {
    fn read(
        &self,
        paths: &[PathBuf],
        rule: &SortRule,
        redo: Option<BatchId>,
    ) -> Result<Draft, BatchError> {
        let files = check_files(&self.worker, paths, &self.folder, self.files.day(), redo)?;
        let (progress, _) = mpsc::channel();
        read_draft(ReadRequest {
            worker: &self.worker,
            files,
            workflows: &self.workflows,
            rule,
            day: self.files.day(),
            accounts: &self.accounts,
            redo,
            given: Given::default(),
            cancel: Arc::new(AtomicBool::new(false)),
            progress,
        })
    }

    fn read_inputs(&self) -> Result<Draft, BatchError> {
        let paths: Vec<PathBuf> = INPUTS.iter().map(|name| testdata(name)).collect();
        let rule = self.workflows.sort_rule("default").unwrap().clone();
        self.read(&paths, &rule, None)
    }

    fn try_save(&mut self, draft: &Draft, save_anyway: bool) -> Result<SaveOutcome, BatchError> {
        save(
            &SaveRequest {
                worker: &self.worker,
                folder: &self.folder,
                draft,
                save_anyway,
                app: APP,
                progress: &|_| {},
            },
            &mut self.files,
        )
    }

    fn save(&mut self, draft: &Draft, save_anyway: bool) -> SaveOutcome {
        self.try_save(draft, save_anyway).unwrap()
    }

    fn output(&self, file: &str) -> PathBuf {
        self.folder.dir().join(file)
    }
}

fn saved(outcome: SaveOutcome) -> Saved {
    match outcome {
        SaveOutcome::Saved(saved) => *saved,
        SaveOutcome::Findings(findings) => panic!("the verifier found {findings:?}"),
    }
}

fn skipped() {
    eprintln!("skipped: pdfium.dll not downloaded (tools/get-pdfium.sh)");
}

#[test]
fn a_batch_is_saved_into_the_dates_files_and_opens_again() {
    let Some(mut day) = day("batch-save") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let saved = saved(day.save(&draft, false));
    assert!(saved.after_commit.is_empty(), "{:?}", saved.after_commit);
    let record = saved.record;
    assert_eq!(record.batch, BatchId::new(1));
    assert_eq!((record.orders.len(), record.left_out.len()), (4, 2));
    let files: Vec<&str> = record.outputs.iter().map(|o| o.file.as_str()).collect();
    assert_eq!(
        files,
        [GROUP_FILE],
        "no summary PDF: the summary is made from the records"
    );
    assert!(!day.output("1 Summary.pdf").exists());
    for output in &record.outputs {
        assert!(
            day.output(&output.file).is_file(),
            "{} moved in",
            output.file
        );
    }
    assert!(no_change_left(&day.folder));
    for input in &record.inputs {
        assert!(input_path(&day.folder, record.batch, input.pdf, &input.sha256).is_file());
    }

    let opened = open_date(&day.folder, false).unwrap();
    assert_eq!(opened.files.day().live[&BatchId::new(1)].saved, record);
    assert!(opened.inputs.is_empty() && opened.outputs.is_empty());
}

#[test]
fn saved_orders_are_left_out_until_the_batch_is_reverted() {
    let Some(mut day) = day("batch-revert") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let first = saved(day.save(&draft, false)).record;
    let again = day.read_inputs().unwrap();
    assert!(
        again.orders.kept.is_empty() && again.orders.repeats.is_empty(),
        "a second read of the same files keeps nothing"
    );
    let earlier: std::collections::BTreeSet<&OrderId> = again
        .orders
        .left_out
        .iter()
        .filter(|left| matches!(left.because, LeftOutBecause::SavedEarlier { .. }))
        .map(|left| &again.copies[left.copy].order_id)
        .collect();
    assert_eq!(earlier.len(), 4, "every order, each copy of it left out");

    let reverted = revert(&mut day.files, RevertedPdfs::Discard).unwrap();
    assert_eq!((reverted.batch, reverted.saved_to), (BatchId::new(1), None));
    assert!(day.files.day().live.is_empty());
    assert!(!day.output(GROUP_FILE).exists());
    assert!(no_change_left(&day.folder));
    assert!(matches!(
        revert(&mut day.files, RevertedPdfs::Discard),
        Err(BatchError::NoBatch)
    ));

    let draft = day.read_inputs().unwrap();
    let again = saved(day.save(&draft, false)).record;
    assert_eq!(again.batch, BatchId::new(1), "the number is free again");

    let redo = amend(&day.folder, day.files.day(), &day.workflows).unwrap();
    let paths: Vec<PathBuf> = redo.files.iter().map(|f| f.path.clone()).collect();
    let stale = day.read(&paths, &redo.rule, Some(redo.batch)).unwrap();
    let picked = day.folder.dir().parent().unwrap().join("kept");
    let newest = day.files.day().newest_live().unwrap();
    let inputs: Vec<PathBuf> = day.files.day().live[&newest]
        .saved
        .inputs
        .iter()
        .map(|input| input_path(&day.folder, newest, input.pdf, &input.sha256))
        .collect();
    let kept = revert(&mut day.files, RevertedPdfs::Save(picked.clone()))
        .unwrap()
        .saved_to
        .unwrap();
    let name = kept.file_name().unwrap().to_string_lossy().to_string();
    assert_eq!(kept.parent(), Some(picked.as_path()));
    assert!(
        name.starts_with(&format!("{} batch 1 reverted ", day.folder.date())),
        "{name}"
    );
    assert_eq!(
        fs::read_dir(&kept).unwrap().count(),
        inputs.len(),
        "the copies are the label PDFs and nothing else"
    );
    for input in &inputs {
        let file = input.file_name().unwrap();
        assert!(
            kept.join(file).is_file() && !input.is_file(),
            "{}: copied, and gone from the date with its batch",
            file.to_string_lossy()
        );
    }
    assert!(
        day.files.day().inputs.is_empty(),
        "their numbers free again"
    );
    assert!(!kept.join(GROUP_FILE).exists() && !day.output(GROUP_FILE).exists());
    let refused = day.try_save(&stale, false);
    assert!(
        matches!(refused, Err(BatchError::NotNewest)),
        "an amend of a batch reverted meanwhile: {refused:?}"
    );
    let numbers =
        |record: &BatchSaved| -> Vec<_> { record.inputs.iter().map(|input| input.pdf).collect() };
    assert_eq!(
        numbers(&again),
        numbers(&first),
        "an input keeps its number"
    );
}

#[test]
fn a_draft_saves_after_another_copys_batch_unless_that_batch_took_its_orders() {
    let Some(mut day) = day("batch-two-copies") else {
        return skipped();
    };
    let mine = day.read_inputs().unwrap();
    let late = day.read_inputs().unwrap();
    let rule = day.workflows.sort_rule("default").unwrap().clone();
    let mut other = day
        .read(&[testdata("labels-slip.pdf")], &rule, None)
        .unwrap();
    other.answer_accounts(day.accounts.clone());

    assert_eq!(saved(day.save(&other, false)).record.batch, BatchId::new(1));
    let record = saved(day.save(&mine, false)).record;
    assert_eq!(
        record.batch,
        BatchId::new(2),
        "numbered on the date as it is now"
    );
    let refused = day.try_save(&late, false);
    assert!(
        matches!(refused, Err(BatchError::DateChanged)),
        "its orders were saved after it was read: {refused:?}"
    );
    assert_eq!(day.files.day().live.len(), 2);
    assert!(no_change_left(&day.folder));
}

#[test]
fn an_amend_saves_the_newest_batch_again_under_its_number() {
    let Some(mut day) = day("batch-amend") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let first = saved(day.save(&draft, false)).record;
    set_printed(&mut day.files, first.batch, "Z", true).unwrap();
    set_sent(&mut day.files, first.batch, "Z", true).unwrap();
    let live = &day.files.day().live[&first.batch];
    assert!(live.printed.contains("Z"));
    assert!(live.sent.contains_key("Z"));

    let amend = amend(&day.folder, day.files.day(), &day.workflows).unwrap();
    assert_eq!(amend.batch, first.batch);
    let paths: Vec<PathBuf> = amend.files.iter().map(|f| f.path.clone()).collect();
    assert!(paths.iter().all(|path| path.starts_with(day.folder.dir())));
    assert!(amend.files.iter().all(|file| file.used_in.is_none()));

    // The batch's own downloads chosen again: used in batch 1 for a new batch, not for its amend.
    let downloads: Vec<PathBuf> = INPUTS.iter().map(|name| testdata(name)).collect();
    let used_in = |redo| -> Vec<Option<BatchId>> {
        check_files(&day.worker, &downloads, &day.folder, day.files.day(), redo)
            .unwrap()
            .iter()
            .map(|file| file.used_in)
            .collect()
    };
    assert_eq!(used_in(None), [Some(first.batch), Some(first.batch)]);
    assert_eq!(used_in(Some(first.batch)), [None, None]);
    let mut draft = day.read(&paths, &amend.rule, Some(amend.batch)).unwrap();
    draft.keep_as_recorded(&first).unwrap();
    let again = saved(day.save(&draft, false)).record;

    assert_eq!(again.batch, first.batch);
    assert_eq!(again.orders, first.orders, "the same copies kept");
    assert_eq!(again.left_out, first.left_out);
    let names = |record: &BatchSaved| -> Vec<String> {
        record
            .inputs
            .iter()
            .map(|input| input.filename.clone())
            .collect()
    };
    assert_eq!(
        names(&again),
        names(&first),
        "the inputs read again from the date folder keep their download names"
    );
    let live = &day.files.day().live[&first.batch];
    assert!(live.printed.is_empty(), "an amend starts its ticks empty");
    assert!(live.sent.is_empty(), "and its sent marks");
    assert!(day.output(GROUP_FILE).is_file());
}

#[test]
fn a_finding_stops_the_save_until_save_anyway() {
    let Some(mut day) = day("batch-finding") else {
        return skipped();
    };
    let mut draft = day.read_inputs().unwrap();
    // A shop listed under two accounts: the check names it.
    let mut twice = draft.accounts[0].clone();
    twice.name = "Akun Kedua".into();
    draft.accounts.push(twice);

    let findings = match day.save(&draft, false) {
        SaveOutcome::Findings(findings) => findings,
        SaveOutcome::Saved(_) => panic!("a shop under two accounts must be found"),
    };
    assert!(!findings.errors.is_empty(), "{findings:?}");
    assert!(day.files.day().live.is_empty(), "nothing was saved");
    assert!(no_change_left(&day.folder));
    assert!(!day.folder.dir().join(GROUP_FILE).exists());

    let record = saved(day.save(&draft, true)).record;
    let texts: Vec<&str> = record.errors.iter().map(|f| f.text.as_str()).collect();
    assert_eq!(
        texts,
        findings
            .errors
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        day.files.day().live[&record.batch].saved.errors,
        record.errors
    );
}

#[test]
fn a_reprint_writes_the_chosen_orders_pages_into_today_in_printing_order() {
    let Some(mut day) = day("batch-reprint") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    let saved_on = day.folder.date();
    let chosen: Vec<(jiff::civil::Date, OrderId)> = record
        .orders
        .iter()
        .rev()
        .take(2)
        .map(|order| (saved_on, order.order_id.clone()))
        .collect();

    let today = DateFolder::new(day._data.path(), date(2026, 10, 9));
    let mut files = open_date(&today, false).unwrap().files;
    let request = ReprintRequest {
        worker: &day.worker,
        data_dir: day._data.path(),
        orders: &chosen,
    };
    let made = match reprint(&request, &mut files).unwrap() {
        ReprintOutcome::Made(made) => made,
        ReprintOutcome::Findings(findings) => panic!("the verifier found {findings:?}"),
    };
    assert_eq!(made.number, 1);
    assert_eq!(made.file, "Reprint 1 x2.pdf");
    let in_order: Vec<&OrderId> = record
        .orders
        .iter()
        .rev()
        .take(2)
        .rev()
        .map(|o| &o.order_id)
        .collect();
    let reprinted: Vec<&OrderId> = made.order_ids.iter().collect();
    assert_eq!(reprinted, in_order, "their original printing order");
    assert!(today.dir().join(&made.file).is_file());
    fs::remove_file(today.dir().join(&made.file)).unwrap();
    let mut files = open_date(&today, false).unwrap().files;
    match restore_reprint(&request, &mut files, made.number).unwrap() {
        ReprintOutcome::Made(again) => assert_eq!(again, made),
        ReprintOutcome::Findings(findings) => panic!("the verifier found {findings:?}"),
    }
    assert!(
        today.dir().join(&made.file).is_file(),
        "written again from the label PDFs"
    );
    let reprints = &open_date(&today, false)
        .unwrap()
        .files
        .day()
        .reprints
        .clone();
    assert_eq!(reprints, &[made]);
    assert_eq!(
        day.files.day().live[&record.batch].saved,
        record,
        "no batch changes"
    );

    let unknown = [(saved_on, OrderId::new("580000000000000999"))];
    let refused = reprint(
        &ReprintRequest {
            orders: &unknown,
            ..request
        },
        &mut files,
    );
    assert!(
        matches!(refused, Err(BatchError::NotSaved { .. })),
        "{refused:?}"
    );
}

#[test]
fn a_missing_output_is_restored() {
    let Some(mut day) = day("batch-restore") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    let file = GROUP_FILE;
    fs::remove_file(day.output(file)).unwrap();
    let request = RestoreRequest {
        worker: &day.worker,
        file,
    };
    let restored = match restore(&request, &mut day.files).unwrap() {
        RestoreOutcome::Restored(restored) => restored,
        RestoreOutcome::Findings(findings) => panic!("{file}: the verifier found {findings:?}"),
    };
    assert_eq!(restored, file);
    assert!(day.output(file).is_file());
    assert_eq!(day.files.day().live[&record.batch].saved, record);
    let opened = open_date(&day.folder, false).unwrap();
    assert!(opened.outputs.is_empty(), "{:?}", opened.outputs);
    let refused = restore(
        &RestoreRequest {
            worker: &day.worker,
            file: "nothing.pdf",
        },
        &mut day.files,
    );
    assert!(matches!(refused, Err(BatchError::NoOutput { .. })));
}

#[test]
fn a_shop_no_account_lists_waits_for_the_shop_prompt_and_no_sender_is_no_account() {
    let Some(mut day) = day("batch-accounts") else {
        return skipped();
    };
    day.accounts.truncate(1);
    let rule = day.workflows.sort_rule("default").unwrap().clone();
    let paths = [testdata(INPUTS[1]), testdata("labels-slip.pdf")];
    let mut draft = day.read(&paths, &rule, None).unwrap();
    let questions = draft.account_questions();
    let shop = ShopQuestion {
        name: "Toko Lain".into(),
        orders: 1,
        inputs: vec![0],
    };
    assert_eq!(
        questions,
        [shop],
        "the label with no sender is not asked about"
    );
    let unanswered = draft.copies.iter().find(|copy| copy.account.is_none());
    assert_eq!(
        unanswered.and_then(|copy| copy.saved_shop()),
        Some("Toko Lain"),
        "an order not answered yet keeps the shop as read"
    );

    let mut accounts = draft.accounts.clone();
    add_shop(
        &mut accounts,
        "Toko Lain",
        &ShopAccount::New("Toko Lain".into()),
    )
    .unwrap();
    draft.answer_accounts(accounts.clone());
    assert!(draft.account_questions().is_empty());
    let first = saved(day.save(&draft, false)).record;
    let account = |id: &str| {
        let order = first.orders.iter().find(|o| o.order_id.as_str() == id);
        order.map(|order| {
            let shop = order.shop.as_deref();
            (account_of_shop(shop, &accounts), shop)
        })
    };
    assert_eq!(
        account("580000000000000104"),
        Some(("Toko Lain", Some("Toko Lain")))
    );
    assert_eq!(account("580000000000000022"), Some((NO_ACCOUNT, None)));
    assert_eq!(
        account("580000000000000021"),
        Some(("Toko Contoh", Some("Toko Contoh")))
    );

    // An amend reads the labels again and asks nothing.
    day.accounts = accounts;
    let redo = amend(&day.folder, day.files.day(), &day.workflows).unwrap();
    let paths: Vec<PathBuf> = redo.files.iter().map(|f| f.path.clone()).collect();
    let mut draft = day.read(&paths, &redo.rule, Some(redo.batch)).unwrap();
    draft.keep_as_recorded(&first).unwrap();
    assert!(draft.account_questions().is_empty());
    assert_eq!(saved(day.save(&draft, false)).record.orders, first.orders);
}

#[test]
fn a_summary_is_saved_where_chosen_and_old_account_summaries_go_with_an_amend_or_a_revert() {
    let Some(mut day) = day("batch-account-summary") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let first = saved(day.save(&draft, false)).record;
    let account = account_of_shop(first.orders[0].shop.as_deref(), &day.accounts).to_string();
    let chosen = TempDir::new("batch-summary-chosen");
    let save_to = |day: &Day, batch: Option<BatchId>, account: Option<&str>, file: &str| {
        let request = SummaryRequest {
            day: day.files.day(),
            batch,
            account,
            couriers: &day.workflows.couriers,
            accounts: &day.accounts,
            app: APP,
            order: SummaryOrder::default(),
        };
        let target = chosen.path().join(file);
        save_summary(&day.worker, day.folder.dir(), &request, &target)
            .map(|outcome| (outcome, target))
    };
    let before: Vec<_> = fs::read_dir(day.folder.dir())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    for (batch, of, file) in [
        (Some(first.batch), Some(account.as_str()), "mine.pdf"),
        (Some(first.batch), None, "batch.pdf"),
        (None, Some(account.as_str()), "day mine.pdf"),
        (None, None, "day.pdf"),
    ] {
        match save_to(&day, batch, of, file).unwrap() {
            (SummaryOutcome::Written, target) => assert!(target.is_file(), "{file}"),
            (SummaryOutcome::Findings(findings), _) => panic!("the verifier found {findings:?}"),
        }
    }
    let after: Vec<_> = fs::read_dir(day.folder.dir())
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(before, after, "nothing is written into the date folder");
    assert!(matches!(
        save_to(
            &day,
            Some(first.batch),
            Some("Toko Tanpa Pesanan"),
            "none.pdf"
        ),
        Err(BatchError::NoBatch)
    ));

    // A summary of one account that an older build saved into the date folder.
    let path = day
        .folder
        .dir()
        .join(format!("{} Summary - {account}.pdf", first.batch));
    fs::copy(chosen.path().join("mine.pdf"), &path).unwrap();
    let redo = amend(&day.folder, day.files.day(), &day.workflows).unwrap();
    let paths: Vec<PathBuf> = redo.files.iter().map(|f| f.path.clone()).collect();
    let mut draft = day.read(&paths, &redo.rule, Some(redo.batch)).unwrap();
    draft.keep_as_recorded(&first).unwrap();
    saved(day.save(&draft, false));
    assert!(
        !path.exists(),
        "an amend drops the batch's account summaries"
    );

    fs::copy(chosen.path().join("mine.pdf"), &path).unwrap();
    let picked = day.folder.dir().join("kept");
    let kept = revert(&mut day.files, RevertedPdfs::Save(picked))
        .unwrap()
        .saved_to
        .unwrap();
    assert!(!path.exists(), "and so does a revert");
    assert!(
        !kept.join(path.file_name().unwrap()).exists(),
        "which is not among the label PDFs a revert saves"
    );
}

/// No change of the date is left in `working/`: it was committed or given up whole.
pub(crate) fn no_change_left(folder: &DateFolder) -> bool {
    working_of(folder.data_dir(), folder.date())
        .unwrap()
        .is_empty()
}
