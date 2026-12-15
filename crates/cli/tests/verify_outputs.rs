//! The verifier on outputs PDFium wrote: the repeat fixture read, planned and recorded by the v0.2
//! chain, its group PDF and summary PDF written by `packing-pdf`, its files staged by `packing-store`. Written
//! right, the set passes; with a page doubled, a page missing, two pages swapped or a foreign page,
//! the verifier says so. Each case fails when its check is removed.
//!
//! Skipped with a message when `pdfium.dll` has not been downloaded (tools/get-pdfium.sh).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use jiff::civil::date;
use packing_engine::account_questions::assign_accounts;
use packing_engine::batch_record::{BatchFacts, batch_saved};
use packing_engine::copies::{Given, read_copies};
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{BatchSaved, Datetime, InputPdf, OutputFile};
use packing_engine::repeats::{Choices, sort_out};
use packing_engine::sorting::{plan_of, sort_batch};
use packing_engine::workflows::load_bundled;
use packing_pdf::{read, write};
use packing_store::{DateFiles, DateFolder, Operation, OperationKind, input_path, sha256_of};
use packing_verify::{BatchCheck, Findings, verify_batch};
use pdfium_render::prelude::Pdfium;
use testkit::{TempDir, shop_accounts, testdata, vendor_dir};

const INPUTS: [&str; 2] = ["labels-repeat-1.pdf", "labels-repeat-2.pdf"];

/// The repeat fixture as a draft: its inputs stored in a date folder, its record without outputs,
/// and the pages each group PDF must hold, as (input, page index) in printing order.
struct Draft {
    folder: DateFolder,
    record: BatchSaved,
    pages: Vec<(String, Vec<(usize, usize)>)>,
}

fn draft(pdfium: &Pdfium, data: &Path) -> Draft {
    let folder = DateFolder::new(data, date(2026, 10, 8));
    let paths: Vec<PathBuf> = INPUTS.iter().map(|name| testdata(name)).collect();
    let workflows = load_bundled();
    let pages = read::read_all(
        pdfium,
        &paths,
        &AtomicBool::new(false),
        &workflows,
        &mut |_, _| {},
    )
    .unwrap();
    let mut copies = read_copies(pages, &workflows, &Given::default()).copies;
    let accounts = shop_accounts(&["Toko Contoh", "Toko Lain"]);
    assign_accounts(&mut copies, &accounts);
    let orders = sort_out(&copies, &BTreeMap::new(), &Choices::default()).unwrap();
    let rule = workflows.sort_rule("default").unwrap();
    let plan = plan_of(rule);
    let sorted = sort_batch(
        &copies,
        &orders.kept,
        &plan,
        BatchId::new(1),
        &workflows.couriers,
    );
    let time = Datetime::parse("2026-10-08T07:00:00+07:00").unwrap();
    let inputs: Vec<InputPdf> = paths
        .iter()
        .enumerate()
        .map(|(at, path)| {
            let pdf = PdfId::new(at as u8 + 1);
            let sha256 = sha256_of(path).unwrap();
            fs::create_dir_all(folder.dir()).unwrap();
            fs::copy(path, input_path(&folder, BatchId::new(1), pdf, &sha256)).unwrap();
            InputPdf {
                pdf,
                sha256,
                filename: INPUTS[at].to_string(),
                size: fs::metadata(path).unwrap().len(),
                page_count: [6, 2][at],
                create_time: time.clone(),
                modify_time: time.clone(),
            }
        })
        .collect();
    let record = batch_saved(BatchFacts {
        batch: BatchId::new(1),
        inputs: &inputs,
        rule_name: &rule.name,
        plan: &plan,
        copies: &copies,
        left_out_pages: &[],
        orders: &orders,
        sorted: &sorted,
        outputs: Vec::new(),
    });
    let pages = sorted
        .groups
        .iter()
        .map(|group| {
            let pages = group
                .contents
                .iter()
                .flat_map(|block| &block.orders)
                .flat_map(|&at| {
                    let copy = &copies[at];
                    (copy.page_start..=copy.page_end).map(move |p| (copy.input, p as usize - 1))
                })
                .collect();
            (group.file.clone(), pages)
        })
        .collect();
    Draft {
        folder,
        record,
        pages,
    }
}

/// Begin the save of the draft's batch, then write its group PDFs into the working folder, each with
/// `change` applied to its pages, and verify.
fn verify(pdfium: &Pdfium, tag: &str, change: impl Fn(&mut Vec<(usize, usize)>)) -> Findings {
    let data = TempDir::new(tag);
    let Draft {
        folder,
        mut record,
        pages,
    } = draft(pdfium, data.path());
    let files = DateFiles::read(&folder, false).unwrap();
    // A file name with characters beyond ASCII.
    let named = |file: &str| format!("Kaca é × {file}");
    for (file, _) in &pages {
        record.outputs.push(OutputFile {
            file: named(file),
            group: Some("Z".to_string()),
        });
    }
    let mut next = files.day().clone();
    next.save_batch(record.clone(), false, Datetime::now())
        .unwrap();
    let work = files
        .begin(Operation::new(OperationKind::Save, &next))
        .unwrap();
    let mut sources: Vec<PathBuf> = record
        .inputs
        .iter()
        .map(|input| input_path(&folder, record.batch, input.pdf, &input.sha256))
        .collect();
    sources.push(testdata("labels-slip.pdf"));
    let opened = read::open_all(pdfium, &sources).unwrap();
    for (file, mut group_pages) in pages {
        change(&mut group_pages);
        let out = work.dir().join(named(&file));
        write::copy_pages(pdfium, &opened, &group_pages, &out).unwrap();
    }
    verify_batch(&BatchCheck {
        date_dir: folder.dir(),
        work_dir: work.dir(),
        batch: 1,
        accounts: &[],
    })
}

fn bind() -> Option<(Pdfium, testkit::PdfiumGuard)> {
    let vendor = vendor_dir()?;
    let guard = testkit::pdfium_lock();
    Some((packing_pdf::bind(&vendor).expect("bind pdfium"), guard))
}

#[test]
fn outputs_pdfium_wrote_are_checked_page_by_page() {
    let Some((pdfium, _guard)) = bind() else {
        eprintln!("skipped: pdfium.dll not downloaded (tools/get-pdfium.sh)");
        return;
    };
    let right = verify(&pdfium, "verify-right", |_| {});
    assert!(
        right.is_clean(),
        "PDFium's copies have their source pages' digests: {right:?}"
    );

    type Change = fn(&mut Vec<(usize, usize)>);
    let cases: [(&str, Change, &str, bool); 4] = [
        ("doubled", |p| p.insert(1, p[0]), "is written 2 times", true),
        (
            "missing",
            |p| {
                p.pop();
            },
            "is in no output",
            true,
        ),
        (
            "swapped",
            |p| p.swap(0, 1),
            "not in the printing order",
            false,
        ),
        ("foreign", |p| p[0] = (2, 0), "is a page of no input", true),
    ];
    for (what, change, finding, error) in cases {
        let findings = verify(&pdfium, &format!("verify-{what}"), change);
        let list = if error {
            &findings.errors
        } else {
            &findings.warnings
        };
        assert!(
            list.iter().any(|f| f.contains(finding)),
            "{what}: {findings:?}"
        );
        if !error {
            assert!(
                findings.errors.is_empty(),
                "{what}: a warning alone: {findings:?}"
            );
        }
    }
}
