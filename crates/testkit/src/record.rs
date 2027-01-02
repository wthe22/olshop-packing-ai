//! A made-up saved batch and its parts, for the tests of the crates that store, write and
//! check one.

use jiff::civil::date;
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{
    Area, BatchSaved, CopyRead, Datetime, FindingKind, InputPdf, ItemPick, LabelGroupRule,
    LabelSortRule, LeftOutCopy, LeftOutReason, OrderContent, OtherOrderIds, OutputFile,
    SavedFinding, SavedOrder, Sha256, Weight,
};

pub fn time(text: &str) -> Datetime {
    Datetime::parse(text).expect("a test time")
}

pub fn sha(letter: char) -> Sha256 {
    Sha256::try_from(letter.to_string().repeat(64)).expect("hex")
}

fn saved_order(id: &str, content: u16, group: &str, page: u16, pdf: u8) -> SavedOrder {
    SavedOrder {
        order_id: OrderId::new(id),
        other_ids: OtherOrderIds::default(),
        tracking_id: Some(TrackingId::new(format!("JY{}", &id[8..]))),
        courier: Some(CourierCode::new("jnt-express")),
        shop: Some("Toko Alfa".into()),
        content,
        total_quantity: Some(1),
        ship_by_date: Some(date(2026, 10, 8)),
        area: Area {
            province: Some("JAWA BARAT".into()),
            city: Some("KAB. CONTOH".into()),
            district: Some("CONTOH TENGAH".into()),
        },
        weight: Weight::Grams(500),
        pdf: PdfId::new(pdf),
        page_start: page,
        page_end: page,
        group: group.to_string(),
    }
}

/// The SHA-256 of test batch `number`'s input: `sha('a')` for batch 1, `sha('b')` for 2.
pub fn input_sha(number: u8) -> Sha256 {
    sha(char::from(b'a' + number - 1))
}

/// Batch `number` of three orders read from its input `number` ([`input_sha`]): two of one content
/// in group A, one in group B, a repeat left out, a warning; its outputs as given.
pub fn batch(number: u8, outputs: Vec<OutputFile>) -> BatchSaved {
    let pdf = PdfId::new(number);
    BatchSaved {
        batch: BatchId::new(number),
        inputs: vec![InputPdf {
            pdf,
            sha256: input_sha(number),
            filename: "labels_1.pdf".into(),
            page_count: 4,
        }],
        sort_rule: LabelSortRule {
            name: "default".into(),
            label_order: Some(LabelOrder::legacy()),
            label_groups: vec![
                LabelGroupRule {
                    code: "A".into(),
                    name: "Sepatu".into(),
                    filter: Some("items.any(name.contains(\"sepatu\"))".into()),
                    label_order: None,
                },
                LabelGroupRule {
                    code: "Z".into(),
                    name: "Lainnya".into(),
                    filter: None,
                    label_order: None,
                },
            ],
        },
        contents: vec![
            OrderContent {
                items: vec![ItemPick {
                    name: "Sepatu Standar Samping Motor | Pelindung Rantai".into(),
                    variant: "honda".into(),
                    quantity: 1,
                    sku: Some("SELL-SEP-01".into()),
                }],
            },
            OrderContent {
                items: vec![ItemPick {
                    name: "Spion Beat".into(),
                    variant: String::new(),
                    quantity: 2,
                    sku: None,
                }],
            },
        ],
        orders: vec![
            saved_order("580000000000000001", 0, "A", 1, number),
            saved_order("580000000000000003", 0, "A", 3, number),
            saved_order("580000000000000002", 1, "Z", 2, number),
        ],
        left_out_pages: Vec::new(),
        left_out: vec![LeftOutCopy {
            order_id: OrderId::new("580000000000000001"),
            pdf,
            page_start: 4,
            page_end: 4,
            reason: LeftOutReason::Repeat { pdf, page_start: 1 },
            read: CopyRead::default(),
        }],
        outputs,
        warnings: vec![SavedFinding {
            kind: FindingKind::new("qty_total_differs"),
            pdf: Some(pdf),
            page: Some(2),
            order_id: Some(OrderId::new("580000000000000002")),
            group: None,
            answer: None,
            text: "Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that \
                   order's slip when packing."
                .into(),
        }],
        errors: Vec::new(),
    }
}
