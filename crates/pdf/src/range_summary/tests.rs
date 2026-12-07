use jiff::civil::date;
use packing_engine::accounts::Account;
use packing_engine::ids::CourierCode;
use packing_engine::record::{BatchSaved, OutputFile};
use packing_engine::workflows::Courier;
use testkit::{TempDir, batch, vendor_dir};

use super::{RangeFacts, RangeTally};
use crate::facts::Row;
use crate::summary_pdf::content::{ContentRow, ItemLine};
use crate::summary_pdf::tests::printed;
use crate::summary_pdf::write_view;
use crate::summary_view::{DayRow, Part, Pick, SummaryView, Totals};

fn couriers() -> Vec<Courier> {
    vec![Courier {
        code: CourierCode::new("jnt-express"),
        name: "J&T Express".into(),
    }]
}

fn accounts() -> Vec<Account> {
    vec![Account {
        name: "Toko Alfa".into(),
        shops: vec!["Toko Alfa".into()],
    }]
}

/// Batch `n` of three orders (two of one content, one of another), with a group PDF.
fn record(n: u8) -> BatchSaved {
    batch(
        n,
        vec![OutputFile {
            file: format!("{n}-A Sepatu x2.pdf"),
            group: Some("A".into()),
        }],
    )
}

/// Wed, 7 Oct with two batches and Fri, 9 Oct with one, one of its orders with no courier; Thu,
/// 8 Oct has a batch without an order.
fn view(account: Option<&str>) -> SummaryView {
    let (first, second, mut third) = (record(1), record(2), record(1));
    third.orders[2].courier = None;
    let mut empty = record(1);
    empty.orders.clear();
    let mut tally = RangeTally::default();
    let accounts = accounts();
    tally.add_date(date(2026, 10, 7), &[&first, &second], &accounts);
    tally.add_date(date(2026, 10, 8), &[&empty], &accounts);
    tally.add_date(date(2026, 10, 9), &[&third], &accounts);
    tally.view(&RangeFacts {
        from: date(2026, 10, 1),
        to: date(2026, 10, 9),
        account,
        couriers: &couriers(),
    })
}

#[test]
fn the_dates_are_counted_one_by_one_and_summed_over_the_range() {
    let view = view(None);
    assert_eq!(
        view.title,
        "Summary · All accounts · 2026-10-01 to 2026-10-09"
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
            items: vec![ItemLine::new("Sepatu Standar Samping Motor", "honda", 1)],
            orders: 6,
        }
    );
}

#[test]
fn an_accounts_summary_has_no_accounts_part_and_no_date_has_none() {
    let mine = view(Some("Toko Alfa"));
    assert_eq!(mine.title, "Summary · Toko Alfa · 2026-10-01 to 2026-10-09");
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
        couriers: &couriers(),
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
        "Summary · All accounts · 2026-10-01 to 2026-10-09",
        "Orders per day",
        "Wed, 7 Oct 2026 · 2 batches",
        "Fri, 9 Oct 2026 · 1 batch",
        "Couriers",
    ] {
        assert!(texts[0].contains(shown), "{shown}: {}", texts[0]);
    }
    assert!(texts[1].contains("Items (units packed)"), "{}", texts[1]);
    assert!(texts[2].contains("Order contents"), "{}", texts[2]);
}
