use std::collections::BTreeMap;
use std::sync::LazyLock;

use jiff::civil::date;
use packing_engine::accounts::Account;
use packing_engine::ids::{CourierCode, OrderId, PdfId};
use packing_engine::record::{BatchSaved, ItemPick, OrderContent, OutputFile};
use packing_engine::workflows::Courier;
use testkit::{TempDir, batch, vendor_dir};

use super::content::{contents_counts, header_counts, order_contents, parts, picks};
use super::{DayBatch, DayFacts, counted_once, day_summary_view};
use crate::section::{Row, Section};
use crate::summary_pdf::content::{ContentRow, ItemLine};
use crate::summary_pdf::tests::printed;
use crate::summary_pdf::write_view;
use crate::summary_view::{Part, Pick};

fn output(file: &str, group: Option<&str>) -> OutputFile {
    OutputFile {
        file: file.to_string(),
        group: group.map(str::to_string),
    }
}

/// Two made-up batches of three orders each; one of its orders with no courier.
fn records() -> (BatchSaved, BatchSaved) {
    let groups = |n: u8| {
        vec![
            output(&format!("{n}-A Sepatu x2.pdf"), Some("A")),
            output(&format!("{n}-Z Lainnya x1.pdf"), Some("Z")),
            output(&format!("{n} summary.pdf"), None),
        ]
    };
    let first = batch(1, groups(1));
    let mut second = batch(2, groups(2));
    second.orders[2].courier = None;
    for (n, order) in second.orders.iter_mut().enumerate() {
        order.order_id = OrderId::new(format!("58000000000000010{n}"));
    }
    (first, second)
}

fn couriers() -> Vec<Courier> {
    vec![Courier {
        code: CourierCode::new("jnt-express"),
        name: "J&T Express".into(),
    }]
}

/// Toko Alfa and Toko Beta, each listing its own shop.
static ACCOUNTS: LazyLock<Vec<Account>> = LazyLock::new(|| {
    ["Toko Alfa", "Toko Beta"]
        .map(|name| Account {
            name: name.into(),
            shops: vec![name.into()],
        })
        .into()
});

/// The shops of no input: the summary names none.
static NO_SHOPS: BTreeMap<PdfId, Vec<String>> = BTreeMap::new();

fn facts<'a>(
    first: &'a BatchSaved,
    second: &'a BatchSaved,
    couriers: &'a [Courier],
) -> DayFacts<'a> {
    DayFacts {
        date: date(2026, 10, 7),
        batches: vec![
            DayBatch {
                record: second,
                time: "09:12".into(),
            },
            DayBatch {
                record: first,
                time: "07:40".into(),
            },
        ],
        names: testkit::names(couriers),
        account: None,
        accounts: &ACCOUNTS,
        input_shops: &NO_SHOPS,
    }
}

#[test]
fn the_day_reads_its_batches_as_their_cards_and_its_couriers() {
    let (first, second) = records();
    let couriers = couriers();
    let day = facts(&first, &second, &couriers);
    assert_eq!(
        header_counts(&day, &counted_once(&day.batches)),
        "6 orders · 8 units · 2 batches · 4 groups"
    );

    let group = |key: &str, name: &str, labels: usize| {
        Row::new(name)
            .key(key)
            .count(0, labels, "label", "labels")
            .count(1, 1, "content", "contents")
    };
    let shown: Vec<Section> = parts(&day, &day, &counted_once(&day.batches))
        .iter()
        .map(printed)
        .collect();
    let bars: Vec<(&str, Option<&str>)> = shown
        .iter()
        .map(|s| (s.heading.as_str(), s.right.as_deref()))
        .collect();
    assert_eq!(
        bars,
        [
            (
                "Batch 2 · saved 09:12 · 1 file",
                Some("3 orders · 0 combined · 4 units")
            ),
            (
                "Batch 1 · saved 07:40 · 1 file",
                Some("3 orders · 0 combined · 4 units")
            ),
            ("Accounts", None),
            ("Couriers", None),
            ("Inputs", None),
        ]
    );
    assert_eq!(
        shown[0].rows,
        [group("2-A", "Sepatu", 2), group("2-Z", "Lainnya", 1)]
    );
    assert_eq!(
        shown[2].rows,
        [Row::new("Toko Alfa")
            .count(0, 6, "order", "orders")
            .count(1, 8, "unit", "units")]
    );
    assert_eq!(
        shown[3].rows,
        [
            Row::new("J&T Express").count(0, 5, "label", "labels"),
            Row::new("Unknown").count(0, 1, "label", "labels"),
        ]
    );
    let inputs = |batch: &str, sha: &str| {
        [
            Row::new(format!("Batch {batch} · 1 file")).bold(),
            Row::new("labels_1.pdf")
                .count(0, 4, "page", "pages")
                .tail(sha)
                .note("3 orders · 0 combined · 1 page left out · 1 warning")
                .note(
                    "Warning: Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that order's slip when packing.",
                ),
            Row::new("4 pages read = 3 written + 1 left out (1 repeat)"),
        ]
    };
    assert_eq!(
        shown[4].rows,
        [inputs("2", "bbbbbbbbbbbb"), inputs("1", "aaaaaaaaaaaa")].concat(),
        "each batch's line, its inputs and its ledger, newest batch first"
    );
    assert_eq!(
        picks(&day, &counted_once(&day.batches)),
        vec![
            Pick {
                units: 4,
                name: "Sepatu Standar Samping Motor".into(),
                variant: "honda".into(),
                sku: Some("SELL-SEP-01".into()),
            },
            Pick {
                units: 4,
                name: "Spion Beat".into(),
                variant: "".into(),
                sku: None,
            },
        ],
        "the units of both batches"
    );
}

#[test]
fn a_content_the_label_order_splits_counts_once_in_its_group() {
    let (mut first, second) = records();
    for order in &mut first.orders {
        order.group = "A".into();
    }
    // The other content stands between the two labels of one content.
    first.orders.swap(1, 2);
    let couriers = couriers();
    let day = facts(&first, &second, &couriers);
    let shown: Vec<Section> = parts(&day, &day, &counted_once(&day.batches))
        .iter()
        .map(printed)
        .collect();
    assert_eq!(
        (shown[1].rows[0]
            .counts
            .iter()
            .map(|count| count.map(|count| count.n)))
        .collect::<Vec<_>>(),
        [Some(3), Some(2)],
        "3 labels of 2 contents"
    );
}

#[test]
fn the_order_contents_are_the_days_most_labels_first_one_line_ones_before_mixed() {
    let (first, mut second) = records();
    let item = |name: &str, quantity| ItemPick {
        name: name.into(),
        variant: String::new(),
        quantity,
        sku: None,
    };
    second.contents.push(OrderContent {
        items: vec![item("Kaca Spion", 1), item("Spion Beat", 1)],
    });
    second.contents.push(OrderContent {
        items: vec![item("Spion Beat", 1)],
    });
    second.orders[0].content = 2;
    second.orders[1].content = 3;
    let couriers = couriers();
    let day = facts(&first, &second, &couriers);

    let row = |number: &str, items: Vec<ItemLine>, labels| ContentRow {
        number: number.into(),
        items,
        labels,
    };
    let sepatu = ItemLine::new(
        "Sepatu Standar Samping Motor",
        "honda",
        Some("SELL-SEP-01"),
        1,
    );
    let line = |name, quantity| ItemLine::new(name, "", None, quantity);
    let contents = order_contents(&day, &counted_once(&day.batches));
    assert_eq!(
        contents,
        [
            row("1", vec![sepatu], 2),
            row("2", vec![line("Spion Beat", 2)], 2),
            row("3", vec![line("Spion Beat", 1)], 1),
            row("4", vec![line("Kaca Spion", 1), line("Spion Beat", 1)], 1),
        ],
        "the same content over both batches is one row; most labels first"
    );
    assert_eq!(contents_counts(&contents), "4 contents · 6 labels");
}

#[test]
fn the_batches_then_the_picks_then_the_order_contents_from_new_pages() {
    let vendor = vendor_dir();
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new("day-summary");
    let path = dir.path().join("Day Summary.pdf");
    let (first, second) = records();
    let couriers = couriers();
    let view = day_summary_view(&facts(&first, &second, &couriers));
    let pages = write_view(&pdfium, &path, &view, "17:05").expect("write the day summary");
    assert_eq!(pages, 3);
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    let texts: Vec<String> = doc
        .pages()
        .iter()
        .map(|page| page.text().expect("the page's text").all())
        .collect();
    assert!(
        texts[0].contains("Day summary")
            && texts[0].contains("Couriers")
            && texts[0].contains("labels_1.pdf"),
        "{}",
        texts[0]
    );
    assert!(texts[1].contains("Pick summary"), "{}", texts[1]);
    assert!(texts[2].contains("Order contents"), "{}", texts[2]);
}

#[test]
fn an_order_a_newer_batch_saved_again_counts_once_from_that_batch() {
    let (first, mut second) = records();
    // Its label changed: another courier and other items, 2 units in place of 1.
    second.orders[2].order_id = first.orders[0].order_id.clone();
    second.orders[2].shop = Some("Toko Beta".into());
    let couriers = couriers();
    let day = facts(&first, &second, &couriers);
    let once = counted_once(&day.batches);
    assert_eq!(
        header_counts(&day, &once),
        "5 orders · 7 units · 2 batches · 4 groups"
    );
    let units: i64 = picks(&day, &once).iter().map(|pick| pick.units).sum();
    assert_eq!(
        units, 7,
        "the older copy's item is not taken from stock too"
    );
    assert_eq!(
        contents_counts(&order_contents(&day, &once)),
        "2 contents · 5 labels"
    );

    let view = day_summary_view(&day);
    let shown: Vec<Section> = parts(&day, &day, &once).iter().map(printed).collect();
    assert_eq!(view.totals.orders, 5);
    assert_eq!(
        shown[1].right.as_deref(),
        Some("3 orders · 0 combined · 4 units"),
        "a batch still says what it printed"
    );
    assert_eq!(
        shown[2].rows,
        [("Toko Alfa", 4, 5), ("Toko Beta", 1, 2)].map(|(account, orders, units)| {
            Row::new(account)
                .count(0, orders, "order", "orders")
                .count(1, units, "unit", "units")
        })
    );
}

#[test]
fn a_label_of_two_orders_counts_as_two_orders_and_one_label() {
    let (mut first, second) = records();
    let other = OrderId::new("580000000000000900");
    first.orders[0].other_ids.ids = vec![other.clone()];
    let couriers = couriers();
    let day = facts(&first, &second, &couriers);
    let once = counted_once(&day.batches);
    assert_eq!(
        header_counts(&day, &once),
        "7 orders · 8 units · 2 batches · 4 groups"
    );
    let shown: Vec<Section> = parts(&day, &day, &once).iter().map(printed).collect();
    assert_eq!(
        [0, 1].map(|at| shown[at].right.as_deref().unwrap()),
        [
            "3 orders · 0 combined · 4 units",
            "4 orders · 1 combined · 4 units"
        ]
    );
    assert_eq!(
        shown[1].rows[0].counts[0].map(|count| (count.n, count.many)),
        Some((2, "labels"))
    );
    assert_eq!(
        shown[2].rows[0].counts[0].map(|count| (count.n, count.many)),
        Some((7, "orders")),
        "an account's orders"
    );
    let notes: Vec<&str> = (shown[4].rows.iter())
        .filter_map(|row| Some(row.notes.first()?.as_str()))
        .collect();
    assert_eq!(
        notes,
        [
            "3 orders · 0 combined · 1 page left out · 1 warning",
            "4 orders · 1 combined · 1 page left out · 1 warning"
        ]
    );

    // A newer batch saved one of the two again: the label still holds the other.
    let mut again = second.clone();
    again.orders[0].order_id = first.orders[0].order_id.clone();
    let day = facts(&first, &again, &couriers);
    let once = counted_once(&day.batches);
    assert_eq!(once[1].orders[0].order_ids(), std::slice::from_ref(&other));
    assert!(header_counts(&day, &once).starts_with("6 orders · "));
    // And both: it is counted there alone.
    again.orders[1].order_id = other;
    let day = facts(&first, &again, &couriers);
    assert_eq!(counted_once(&day.batches)[1].orders.len(), 2);
}

#[test]
fn an_accounts_day_summary_counts_its_orders_in_the_batches_that_hold_one() {
    let vendor = vendor_dir();
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new("day-summary-account");
    let path = dir.path().join("day summary Toko Beta.pdf");
    let (first, mut second) = records();
    second.orders[2].shop = Some("Toko Beta".into());
    let couriers = couriers();
    let day = DayFacts {
        account: Some("Toko Beta"),
        ..facts(&first, &second, &couriers)
    };
    write_view(&pdfium, &path, &day_summary_view(&day), "17:05").expect("write the day summary");
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    let first_page = doc.pages().get(0).expect("page 1").text().unwrap().all();
    for shown in [
        "Day summary · Toko Beta · 2026-10-07",
        "1 order · 2 units · 1 batch · 1 group",
        "Batch 2",
        "4 pages read = 3 written + 1 left out",
    ] {
        assert!(first_page.contains(shown), "{shown}: {first_page}");
    }
    for hidden in ["Batch 1", "Accounts", "Toko Alfa"] {
        assert!(!first_page.contains(hidden), "{hidden}: {first_page}");
    }
}

#[test]
fn an_accounts_day_summary_has_its_batches_then_the_picks_then_the_contents() {
    let (first, mut second) = records();
    second.orders[2].shop = Some("Toko Beta".into());
    let couriers = couriers();
    let view = super::day_summary_view(&DayFacts {
        account: Some("Toko Beta"),
        ..facts(&first, &second, &couriers)
    });
    assert_eq!(view.title, "Day summary · Toko Beta · 2026-10-07");
    assert_eq!(view.counts, "1 order · 2 units · 1 batch · 1 group");
    let kinds: Vec<&str> = view
        .parts
        .iter()
        .map(|part| match part {
            Part::Facts(_) => "facts",
            Part::Counts(_) => "counts",
            Part::Rule { .. } => "rule",
            Part::Days { .. } => "days",
            Part::Inputs { .. } => "inputs",
            Part::Contents { .. } => "contents",
            Part::Picks { .. } => "picks",
        })
        .collect();
    assert_eq!(kinds, ["facts", "counts", "inputs", "picks", "contents"]);
}

/// A batch whose files go on over a page names itself in the bar there, so the files on that page
/// still say whose they are.
#[test]
fn a_batch_going_on_over_a_page_names_itself_in_the_bar_there() {
    let vendor = vendor_dir();
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new("day-summary-long");
    let path = dir.path().join("Day Summary.pdf");
    let (mut first, second) = records();
    let model = first.inputs[0].clone();
    for n in 2..=40u8 {
        first.inputs.push(packing_engine::record::InputPdf {
            pdf: PdfId::new(n),
            filename: format!("labels-pagi-{n:02}.pdf"),
            ..model.clone()
        });
    }
    let couriers = couriers();
    let view = day_summary_view(&facts(&first, &second, &couriers));
    write_view(&pdfium, &path, &view, "17:05").expect("write the day summary");
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    let texts: Vec<String> = doc
        .pages()
        .iter()
        .map(|page| page.text().expect("the page's text").all())
        .collect();
    let last = texts
        .iter()
        .position(|text| text.contains("labels-pagi-40.pdf"))
        .expect("the last file is printed");
    assert!(
        texts[last].contains("Inputs · Batch 1 · 40 files (continued)"),
        "{}",
        texts[last]
    );
}
