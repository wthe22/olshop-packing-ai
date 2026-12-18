//! The `batch_saved` record (records.md) from a plan: the read's findings per order, the copies
//! left out as saved earlier, an amend, the distinct contents in printing order.

use std::collections::BTreeMap;

use packing_engine::batch_record::{BatchFacts, batch_saved, read_findings};
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{Datetime, InputPdf, LeftOutReason, Sha256};
use packing_engine::repeats::{Choices, SavedCopy, sort_out};
use packing_engine::sorting::{Plan, PlanGroup, sort_batch};
use testkit::{copy, slip_line};

fn input(pdf: u8) -> InputPdf {
    let time = Datetime::parse("2026-10-08T07:00:00+07:00").unwrap();
    InputPdf {
        pdf: PdfId::new(pdf),
        sha256: Sha256::try_from("c".repeat(64)).unwrap(),
        filename: format!("labels_{pdf}.pdf"),
        size: 1,
        page_count: 3,
        create_time: time.clone(),
        modify_time: time,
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
            ("580000000000000001", "slip_total_differs", Some(1), Some(1)),
            ("580000000000000002", "courier_unknown", Some(1), Some(2)),
            (
                "580000000000000003",
                "tracking_id_missing",
                Some(1),
                Some(3)
            ),
            ("580000000000000006", "area_missing", Some(2), Some(3)),
            ("580000000000000007", "ship_by_missing", Some(2), Some(4)),
            ("580000000000000008", "page_unknown", Some(2), Some(5)),
        ],
        "an instant label's pickup code is its tracking ID: not warned for"
    );
    assert!(findings[0].text.contains("printed 2, lines add up to 1"));
    assert!(
        findings[1].text.contains("JY0000000001"),
        "named by its tracking ID"
    );
    assert!(findings[4].text.contains("Parse rules, Ship by"));
    assert!(
        findings[5]
            .text
            .starts_with("Page 6 shows no label and no items")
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
    let sorted = sort_batch(&copies, &orders.kept, &plan, BatchId::new(2), &[]);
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
