//! The `batch_saved` record (files.md) from a plan: the read's findings per order, a label's
//! courier problem by its clues, the copies left out as saved earlier, an amend, the distinct
//! contents in printing order.

use std::collections::BTreeMap;

use packing_engine::batch_record::{BatchFacts, batch_saved, read_findings};
use packing_engine::copies::{Given, PageAt, read_copies};
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{InputPdf, LeftOutReason, Sha256};
use packing_engine::repeats::{Choices, SavedCopy, sort_out};
use packing_engine::sorting::{Plan, PlanGroup, sort_batch};
use packing_engine::workflows::load_bundled;
use testkit::pages::{label, page, pages, slip};
use testkit::{copy, slip_line};

fn input(pdf: u8) -> InputPdf {
    InputPdf {
        pdf: PdfId::new(pdf),
        sha256: Sha256::try_from("c".repeat(64)).unwrap(),
        filename: format!("labels_{pdf}.pdf"),
        page_count: 3,
    }
}

#[test]
fn each_kept_order_is_warned_for_what_its_read_lacks() {
    let named = |mut c: packing_engine::copies::Copy| {
        c.courier = Some(CourierCode::new("jnt"));
        c.tracking_id = Some(TrackingId::new("JY0000000001"));
        c.area.city = Some("Kota Contoh".into());
        c.ship_by_date = Some(jiff::civil::date(2026, 12, 18));
        c
    };
    let mut wrong_total = named(copy(
        "580000000000000001",
        0,
        1,
        vec![slip_line("A", "", "", 1)],
    ));
    wrong_total.total_quantity = Some(2);
    let mut no_courier = named(copy(
        "580000000000000002",
        0,
        2,
        vec![slip_line("A", "", "", 1)],
    ));
    no_courier.courier = None;
    let mut no_tracking = named(copy(
        "580000000000000003",
        0,
        3,
        vec![slip_line("A", "", "", 1)],
    ));
    no_tracking.tracking_id = None;
    let mut instant = named(copy(
        "580000000000000004",
        1,
        1,
        vec![slip_line("A", "", "", 1)],
    ));
    // Its pickup code, read after its caption, is its tracking ID.
    instant.tracking_id = Some(packing_engine::ids::TrackingId::new("WX1234"));
    let fine = named(copy(
        "580000000000000005",
        1,
        2,
        vec![slip_line("A", "", "", 1)],
    ));
    let mut no_area = named(copy(
        "580000000000000006",
        1,
        3,
        vec![slip_line("A", "", "", 1)],
    ));
    no_area.area.city = None;
    let mut no_ship_by = named(copy(
        "580000000000000007",
        1,
        4,
        vec![slip_line("A", "", "", 1)],
    ));
    no_ship_by.ship_by_date = None;
    // A shop's packing list whose heading no rule names, kept as the order's second page.
    let mut unknown = named(copy(
        "580000000000000008",
        1,
        5,
        vec![slip_line("A", "", "", 1)],
    ));
    unknown.page_end = 6;
    unknown.unknown_pages = vec![6];
    let copies = [
        wrong_total,
        no_courier,
        no_tracking,
        instant,
        fine,
        no_area,
        no_ship_by,
        unknown,
    ];

    let findings = read_findings(&copies, &[0, 1, 2, 3, 4, 5, 6, 7], &[input(1), input(2)]);
    let found: Vec<(&str, &str, Option<u8>, Option<u16>)> = findings
        .iter()
        .map(|f| {
            (
                f.order_id.as_ref().unwrap().as_str(),
                f.kind.as_str(),
                f.pdf.map(PdfId::get),
                f.page,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("580000000000000001", "qty_total_differs", Some(1), Some(1)),
            ("580000000000000002", "unknown_courier", Some(1), Some(2)),
            ("580000000000000003", "no_tracking_id", Some(1), Some(3)),
            ("580000000000000006", "no_area", Some(2), Some(3)),
            ("580000000000000007", "no_ship_by", Some(2), Some(4)),
            ("580000000000000008", "unknown_page", Some(2), Some(6)),
        ],
        "an instant label's pickup code is its tracking ID: not warned for"
    );
    assert!(
        findings[0]
            .text
            .contains("printed 2, but the items add up to 1")
    );
    assert!(
        findings[1].text.contains("JY0000000001"),
        "named by its tracking ID"
    );
    assert!(findings[4].text.contains("Parse rules, Ship by"));
    assert!(
        findings[5]
            .text
            .starts_with("Page 6 is not a label and is kept with")
    );
}

/// A channel strip the bundled rules know as no courier's.
const TOKOPEDIA_STRIP: &str = "6c1340227db55be4";

#[test]
fn a_labels_courier_problem_is_what_its_clues_give_and_a_courier_picked_is_its_answer() {
    let labels = vec![
        // A header image no list knows, beside a J&T tracking ID.
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, None)),
            &[("0123456789abcdef", None)],
        ),
        // J&T's site printed, and a 12-digit ID that SiCepat's form fits.
        page(
            label(
                "2",
                Some("000000000002"),
                &["www.jet.co.id"],
                slip("Sepatu", 1, None),
            ),
            &[],
        ),
        // A channel strip and no tracking ID: no clue.
        page(
            label("3", None, &[], slip("Sepatu", 1, None)),
            &[(TOKOPEDIA_STRIP, None)],
        ),
    ];
    let picked = |page: u16, courier: &str| (PageAt { input: 0, page }, CourierCode::new(courier));
    let given = Given {
        couriers: [
            picked(1, "jnt-express"),
            picked(2, "sicepat"),
            picked(3, "jne"),
        ]
        .into(),
        ..Given::default()
    };
    let courier_problems = |given: &Given| {
        let read = read_copies(pages(vec![labels.clone()]), &load_bundled(), given);
        let findings = read_findings(&read.copies, &[0, 1, 2], &[input(1)]);
        let kinds = ["unknown_logo", "unknown_courier", "courier_conflict"];
        (findings.into_iter())
            .filter(|f| kinds.contains(&f.kind.as_str()))
            .map(|f| (f.page, f.kind.as_str().to_string(), f.answer))
            .collect::<Vec<_>>()
    };
    let kind = |page: u16, kind: &str, answer: Option<&str>| {
        (Some(page), kind.to_string(), answer.map(str::to_string))
    };
    assert_eq!(
        courier_problems(&Given::default()),
        [
            kind(1, "unknown_logo", None),
            kind(2, "courier_conflict", None),
            kind(3, "unknown_courier", None),
        ],
        "an unknown logo is the logo's problem, not its courier's"
    );
    assert_eq!(
        courier_problems(&given),
        [
            kind(1, "unknown_logo", None),
            kind(2, "courier_conflict", Some("sicepat")),
            kind(3, "unknown_courier", Some("jne")),
        ],
        "the same types as a read with no answers, as a Fix reads"
    );
}

#[test]
fn an_amend_records_the_copies_saved_earlier_and_its_contents_once() {
    let copies = [
        copy(
            "580000000000000001",
            0,
            1,
            vec![slip_line("Sepatu", "", "S-1", 1)],
        ),
        copy(
            "580000000000000002",
            0,
            2,
            vec![slip_line("Sepatu", "", "S-2", 1)],
        ),
        copy(
            "580000000000000003",
            0,
            3,
            vec![slip_line("Jok", "", "", 1)],
        ),
    ];
    let as_saved = SavedCopy {
        batch: BatchId::new(1),
        tracking_id: copies[2].tracking_id.clone(),
        courier: copies[2].courier.clone(),
        pages: 1,
    };
    let saved = BTreeMap::from([(OrderId::new("580000000000000003"), as_saved)]);
    let orders = sort_out(&copies, &saved, &Choices::default()).unwrap();
    let plan = Plan {
        groups: vec![PlanGroup {
            code: "Z".into(),
            name: "Lainnya".into(),
            filter: None,
            file_name: None,
            label_order: None,
        }],
        label_order: LabelOrder::legacy(),
    };
    let sorted = sort_batch(
        &copies,
        &orders.kept,
        &plan,
        BatchId::new(2),
        testkit::names(&[]),
    );
    let inputs = [input(1)];
    let record = batch_saved(BatchFacts {
        batch: BatchId::new(2),
        inputs: &inputs,
        rule_name: "default",
        plan: &plan,
        copies: &copies,
        left_out_pages: &[],
        orders: &orders,
        sorted: &sorted,
        outputs: Vec::new(),
    });
    assert_eq!(
        record.contents.len(),
        2,
        "two orders that differ only in Seller SKU are two contents"
    );
    let skus: Vec<Vec<Option<String>>> = record
        .contents
        .iter()
        .map(|content| content.items.iter().map(|item| item.sku.clone()).collect())
        .collect();
    assert_eq!(
        skus,
        [vec![Some("S-1".to_string())], vec![Some("S-2".to_string())]]
    );
    assert_eq!(record.left_out.len(), 1);
    assert_eq!(
        record.left_out[0].reason,
        LeftOutReason::SavedEarlier {
            batch: BatchId::new(1)
        }
    );
    assert_eq!(record.sort_rule.label_groups[0].filter, None);
}
