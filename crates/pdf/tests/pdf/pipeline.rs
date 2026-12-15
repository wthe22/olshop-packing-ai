//! The v0.2 chain on the repeat fixture, read through PDFium: pages → copies, each with the account
//! of its sender → orders (one copy each, the rest left out) → plan → the saved batch,
//! against `expected-repeat.json`.

use crate::common;

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use packing_engine::account_questions::assign_accounts;

use packing_engine::batch_record::{BatchFacts, batch_saved, saved_orders};
use packing_engine::copies::{Given, read_copies};
use packing_engine::ids::{BatchId, PdfId};
use packing_engine::record::{Datetime, InputPdf, LeftOutReason, Sha256};
use packing_engine::repeats::{Choices, same_inputs, sort_out};
use packing_engine::sorting::{plan_of, sort_batch};
use packing_engine::workflows::load_bundled;
use packing_pdf::read;
use serde_json::Value;
use testkit::{shop_accounts, testdata};

fn input(pdf: u8, filename: &str, pages: u16) -> InputPdf {
    let time = Datetime::parse("2026-10-08T07:00:00+07:00").unwrap();
    InputPdf {
        pdf: PdfId::new(pdf),
        sha256: Sha256::try_from(char::from(b'a' + pdf).to_string().repeat(64)).unwrap(),
        filename: filename.into(),
        size: 1,
        page_count: pages,
        create_time: time.clone(),
        modify_time: time,
    }
}

#[test]
fn the_repeat_fixture_reads_plans_and_records_as_its_answer() {
    let Some(pdfium) = common::bind() else {
        eprintln!("skipped: run tools/get-pdfium.sh");
        return;
    };
    let answer: Value =
        serde_json::from_str(&std::fs::read_to_string(testdata("expected-repeat.json")).unwrap())
            .unwrap();
    let names: Vec<&str> = answer["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    let paths: Vec<_> = names.iter().map(|name| testdata(name)).collect();
    let workflows = load_bundled();
    let pages = read::read_all(
        &pdfium,
        &paths,
        &AtomicBool::new(false),
        &workflows,
        &mut |_, _| {},
    )
    .expect("read the repeat fixture");

    let mut copies = read_copies(pages, &workflows, &Given::default()).copies;
    let accounts = shop_accounts(&["Toko Contoh", "Toko Lain"]);
    assign_accounts(&mut copies, &accounts);
    let got: Vec<Value> = copies
        .iter()
        .map(|copy| {
            serde_json::json!({
                "order_id": copy.order_id.as_str(),
                "input": copy.input,
                "page_start": copy.page_start,
                "page_end": copy.page_end,
                "sender": copy.sender.as_ref().map(|sender| sender.name.as_str()),
                "lines": copy.lines.iter().map(|l| serde_json::json!([l.name, l.variation, l.seller_sku, l.quantity])).collect::<Vec<_>>(),
            })
        })
        .collect();
    assert_eq!(Value::Array(got), answer["copies"], "the copies");

    let orders = sort_out(&copies, &BTreeMap::new(), &Choices::default()).unwrap();
    let kept: Vec<u64> = orders.kept.iter().map(|&at| at as u64).collect();
    let want_kept: Vec<u64> = answer["kept"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect();
    assert_eq!(kept, want_kept, "keep the first copies");
    assert_eq!(
        orders.left_out.len(),
        answer["left_out"].as_array().unwrap().len()
    );
    assert_eq!(
        orders.repeat_counts(&copies),
        (2, 2, 3),
        "2 repeats, 2 extra copies, 3 pages"
    );
    assert!(
        same_inputs(&copies).is_empty(),
        "the two inputs overlap; neither is the other printed again"
    );

    let rule = workflows.sort_rule("default").unwrap();
    let plan = plan_of(rule);
    let sorted = sort_batch(
        &copies,
        &orders.kept,
        &plan,
        BatchId::new(1),
        &workflows.couriers,
    );
    let inputs = [input(1, names[0], 6), input(2, names[1], 2)];
    let saved = batch_saved(BatchFacts {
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

    let order_ids: Vec<&str> = saved.orders.iter().map(|o| o.order_id.as_str()).collect();
    assert_eq!(order_ids.len(), 4);
    for order in &saved.orders {
        let copy = answer["copies"]
            .as_array()
            .unwrap()
            .iter()
            .find(|copy| copy["order_id"] == order.order_id.as_str())
            .unwrap();
        assert_eq!(order.shop.as_deref(), copy["sender"].as_str());
    }
    assert!(saved.orders.iter().all(|order| order.group == "Z"));
    assert_eq!(saved.contents.len(), 4, "four distinct contents");
    assert_eq!(saved.sort_rule.name, "default");
    let repeat = saved
        .orders
        .iter()
        .find(|order| order.order_id.as_str() == "580000000000000102")
        .unwrap();
    assert_eq!(
        (repeat.pdf, repeat.page_start, repeat.page_end),
        (PdfId::new(1), 2, 3)
    );
    let left: Vec<(&str, u8, u16, LeftOutReason)> = saved
        .left_out
        .iter()
        .map(|copy| {
            (
                copy.order_id.as_str(),
                copy.pdf.get(),
                copy.page_start,
                copy.reason.clone(),
            )
        })
        .collect();
    assert_eq!(
        left,
        [
            (
                "580000000000000102",
                1,
                4,
                LeftOutReason::Repeat {
                    pdf: PdfId::new(1),
                    page_start: 2
                }
            ),
            (
                "580000000000000103",
                2,
                1,
                LeftOutReason::Repeat {
                    pdf: PdfId::new(1),
                    page_start: 6
                }
            ),
        ]
    );
    let warned: Vec<(Option<u8>, bool)> = saved
        .warnings
        .iter()
        .map(|f| (f.pdf.map(PdfId::get), f.text.starts_with("Courier unknown")))
        .collect();
    assert_eq!(
        warned,
        [(Some(1), true)],
        "SiCepat's form alone names nothing"
    );

    // Its orders are the already-saved set of a next batch.
    let guard = saved_orders([&saved]);
    assert_eq!(guard.len(), 4);
    let again = sort_out(&copies, &guard, &Choices::default()).unwrap();
    assert!(
        again.kept.is_empty(),
        "a second save of the same files finds every order saved"
    );
    assert_eq!(again.left_out.len(), copies.len());
}
