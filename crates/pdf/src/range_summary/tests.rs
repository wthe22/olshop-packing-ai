use jiff::civil::date;
use packing_engine::ids::CourierCode;
use packing_engine::workflows::Courier;
use testkit::{TempDir, batch, vendor_dir};

use super::{RangeFacts, RangeTally, ShopOrders};
use crate::facts::{Row, share};
use crate::summary_pdf::content::{ContentRow, ItemLine};
use crate::summary_pdf::tests::printed;
use crate::summary_pdf::write_view;
use crate::summary_view::{DayRow, Part, Pick, SummaryView, Totals};

const JNT: &str = "jnt-express";

fn couriers() -> Vec<Courier> {
    vec![Courier {
        code: CourierCode::new(JNT),
        name: "J&T Express".into(),
    }]
}

/// A batch of testkit's three orders of Toko Alfa (two of one content, one of another), `unknown`
/// of them with no courier.
fn shops(unknown: usize) -> Vec<ShopOrders> {
    let contents = batch(1, Vec::new()).contents;
    let couriers = [(Some(CourierCode::new(JNT)), 3 - unknown), (None, unknown)];
    vec![ShopOrders {
        account: "Toko Alfa".into(),
        orders: 3,
        couriers: couriers.into_iter().filter(|(_, n)| *n > 0).collect(),
        contents: vec![(contents[0].clone(), 2), (contents[1].clone(), 1)],
    }]
}

/// Wed, 7 Oct with two batches and Fri, 9 Oct with one, one of its orders with no courier; Thu,
/// 8 Oct has a batch whose one shop has no order (only a copy left out).
fn view(account: Option<&str>) -> SummaryView {
    let no_order = ShopOrders {
        orders: 0,
        couriers: Vec::new(),
        contents: Vec::new(),
        ..shops(0).remove(0)
    };
    let mut tally = RangeTally::default();
    tally.add_date(date(2026, 10, 7), vec![shops(0), shops(0)]);
    tally.add_date(date(2026, 10, 8), vec![vec![no_order]]);
    tally.add_date(date(2026, 10, 9), vec![shops(1)]);
    tally.view(&RangeFacts {
        from: date(2026, 10, 1),
        to: date(2026, 10, 9),
        account,
        names: testkit::names(&couriers()),
    })
}

#[test]
fn the_dates_are_counted_one_by_one_and_summed_over_the_range() {
    let view = view(None);
    assert_eq!(
        view.title,
        "Stats · All accounts · 2026-10-01 to 2026-10-09"
    );
    assert_eq!(view.counts, "9 orders · 12 units · 3 batches");
    assert_eq!(
        view.totals,
        Totals {
            orders: 9,
            units: 12,
            batches: 3,
            groups: 0
        }
    );
    let Part::Days { heading, rows } = &view.parts[0] else {
        panic!("the dates come first");
    };
    assert_eq!(heading, "Orders per day");
    let day = |d: i8, orders, units, batches| DayRow {
        date: date(2026, 10, d),
        orders,
        units,
        batches,
    };
    assert_eq!(
        *rows,
        [day(7, 6, 8, 2), day(9, 3, 4, 1)],
        "no date without an order"
    );
    assert_eq!(
        printed(&view.parts[1]).rows,
        [Row::new("Toko Alfa")
            .count(0, 9, "order", "orders")
            .count(1, 12, "unit", "units")]
    );
    assert_eq!(
        printed(&view.parts[2]).rows,
        [
            Row::new("J&T Express").count(0, 8, "order", "orders"),
            Row::new("Unknown").count(0, 1, "order", "orders"),
        ]
    );
    let Part::Picks { heading, rows } = &view.parts[3] else {
        panic!("then the items");
    };
    assert_eq!(heading, "Items (units packed)");
    assert_eq!(
        rows[1],
        Pick {
            units: 6,
            name: "Spion Beat".into(),
            variant: String::new(),
            sku: None,
        }
    );
    let Part::Contents { right, rows, .. } = &view.parts[4] else {
        panic!("the order contents come last");
    };
    assert_eq!(right, "2 contents · 9 orders");
    assert_eq!(
        rows[0],
        ContentRow {
            number: "1".into(),
            items: vec![ItemLine::new(
                "Sepatu Standar Samping Motor",
                "honda",
                Some("SELL-SEP-01"),
                1
            )],
            orders: 6,
        }
    );
}

#[test]
fn an_accounts_summary_has_no_accounts_part_and_no_date_has_none() {
    let mine = view(Some("Toko Alfa"));
    assert_eq!(mine.title, "Stats · Toko Alfa · 2026-10-01 to 2026-10-09");
    assert!(
        !mine
            .parts
            .iter()
            .any(|part| matches!(part, Part::Counts(section) if section.heading == "Accounts"))
    );
    let none = RangeTally::default().view(&RangeFacts {
        from: date(2026, 10, 1),
        to: date(2026, 10, 9),
        account: None,
        names: testkit::names(&couriers()),
    });
    assert_eq!(none.counts, "0 orders · 0 units · 0 batches");
    assert!(none.parts.is_empty());
}

#[test]
fn the_pdf_lists_the_dates_then_the_items_then_the_order_contents_from_new_pages() {
    let Some(vendor) = vendor_dir() else {
        eprintln!("skipped: run tools/get-pdfium.sh");
        return;
    };
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new("range-summary");
    let path = dir.path().join("Summary.pdf");
    let pages = write_view(&pdfium, &path, &view(None), "17:05").expect("write the summary");
    assert_eq!(pages, 3);
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    let texts: Vec<String> = doc
        .pages()
        .iter()
        .map(|page| page.text().expect("the page's text").all())
        .collect();
    for shown in [
        "Stats · All accounts · 2026-10-01 to 2026-10-09",
        "Orders per day",
        "Wed, 7 Oct 2026 · 2 batches",
        "Fri, 9 Oct 2026 · 1 batch",
        "Couriers",
    ] {
        assert!(texts[0].contains(shown), "{shown}: {}", texts[0]);
    }
    assert!(texts[1].contains("Items (units packed)"), "{}", texts[1]);
    assert!(texts[2].contains("Order contents"), "{}", texts[2]);
    // Each item's share of the 12 units, each content's of the 9 orders, beside its count.
    assert_eq!(texts[1].matches("50.0%").count(), 2, "{}", texts[1]);
    for shown in ["66.7%", "33.3%"] {
        assert!(texts[2].contains(shown), "{shown}: {}", texts[2]);
    }
}

#[test]
fn a_share_is_said_to_a_tenth_of_a_percent_a_half_rounded_up() {
    for (n, total, said) in [
        (2, 3, "66.7%"),
        (1, 8, "12.5%"),
        (1, 16, "6.3%"),
        (1, 2000, "0.1%"),
        (1, 2001, "<0.1%"),
        (0, 5, "0.0%"),
        (5, 5, "100.0%"),
        (0, 0, "0.0%"),
    ] {
        assert_eq!(share(n, total), said, "{n} of {total}");
    }
    assert!(
        view(None).shares,
        "the summary of several dates shows its shares"
    );
}
