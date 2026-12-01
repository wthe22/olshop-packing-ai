//! The search index: every live order of every date of the data folder, found by a filter on a range
//! of dates or all, a reverted batch gone, a damaged date left out and named, an order's reprints.

use std::fs;

use jiff::civil::{Date, date};
use packing_engine::accounts::Account;
use packing_engine::ids::OrderId;
use packing_engine::rules::parse_filter;
use packing_store::{DAY_TOML, DateFolder, ReprintMark, SearchIndex};
use testkit::TempDir;

use crate::common::{batch, commit_batch, commit_reprint, commit_revert, outputs, second};

/// Toko Alfa, which lists the shop of every order of `batch`.
fn accounts() -> Vec<Account> {
    vec![Account {
        name: "Toko Alfa".into(),
        shops: vec!["Toko Alfa".into()],
    }]
}

fn october(data: &TempDir, day: i8) -> DateFolder {
    DateFolder::new(data.path(), date(2026, 10, day))
}

/// The orders found on the October dates `days` (both ends included), or on every date.
fn ids(index: &SearchIndex, filter: &str, days: Option<(i8, i8)>) -> Vec<String> {
    let filter = parse_filter(filter).unwrap();
    let dates = days.map_or(Date::MIN..=Date::MAX, |(from, to)| {
        date(2026, 10, from)..=date(2026, 10, to)
    });
    index
        .search(&filter, dates, &[], &[])
        .iter()
        .map(|order| format!("{} {}", order.date.day(), order.order.order_id))
        .collect()
}

#[test]
fn every_live_order_of_the_data_folder_is_found_by_its_fields() {
    let data = TempDir::new("index");
    commit_batch(&october(&data, 7), batch(1, outputs(1)), false, "seventh");
    commit_batch(&october(&data, 8), batch(1, outputs(1)), false, "eighth");
    commit_batch(&october(&data, 8), second(), false, "second");
    let mut read = Vec::new();
    let mut index = SearchIndex::build(data.path(), |done, all| read.push((done, all))).unwrap();
    assert_eq!(read, [(1, 2), (2, 2)], "each date read is told");

    let cases = [
        (
            "order_id equals \"580000000000000002\"",
            None,
            vec!["7 580000000000000002", "8 580000000000000002"],
        ),
        (
            "order_id equals \"580000000000000002\"",
            Some((8, 9)),
            vec!["8 580000000000000002"],
        ),
        (
            "order_id equals \"580000000000000002\"",
            Some((6, 7)),
            vec!["7 580000000000000002"],
        ),
        (
            "tracking_id starts_with \"jy0000000003\"",
            Some((7, 7)),
            vec!["7 580000000000000003"],
        ),
        (
            "name contains \"spion\" and line_quantity = 2",
            Some((7, 7)),
            vec!["7 580000000000000002"],
        ),
        (
            "seller_sku equals \"SELL-SEP-01\" and variation equals \"honda\"",
            Some((7, 7)),
            vec!["7 580000000000000001", "7 580000000000000003"],
        ),
        (
            "courier equals \"jnt-express\" and ship_by = \"2026-10-08\" and total_quantity = 1",
            Some((9, 9)),
            vec![],
        ),
        (
            "display_name equals \"Sepatu Standar Samping Motor — honda\"",
            Some((7, 7)),
            vec!["7 580000000000000001", "7 580000000000000003"],
        ),
    ];
    for (filter, day, want) in cases {
        assert_eq!(ids(&index, filter, day), want, "{filter}");
    }
    assert_eq!(ids(&index, "distinct_items >= 1", None).len(), 9);
    assert_eq!(index.counts().get(&date(2026, 10, 7)), Some(&3));
    assert_eq!(index.counts().get(&date(2026, 10, 8)), Some(&6));
    let mine: Vec<(i8, usize, usize)> = index
        .account_dates("Toko Alfa", &accounts())
        .iter()
        .map(|day| (day.date.day(), day.orders, day.batches))
        .collect();
    assert_eq!(mine, [(8, 6, 2), (7, 3, 1)], "newest first");
    assert!(index.account_dates("Toko Beta", &accounts()).is_empty());
    let mut renamed = accounts();
    renamed[0].name = "Alfa Baru".into();
    assert_eq!(
        index.account_dates("Alfa Baru", &renamed).len(),
        2,
        "a renamed account has its shop's saved orders"
    );

    let seventh = |filter: &str| {
        index.search(
            &parse_filter(filter).unwrap(),
            date(2026, 10, 7)..=date(2026, 10, 7),
            &[],
            &[],
        )
    };
    let found = seventh("order_id equals \"580000000000000002\"")[0];
    assert_eq!(
        (
            found.file.as_str(),
            found.input.as_str(),
            found.group_name.as_str()
        ),
        ("1-Z Lainnya x1.pdf", "labels_1.pdf", "Lainnya")
    );
    assert_eq!(found.items[0].name, "Spion Beat");
    let pages: Vec<_> = seventh("distinct_items >= 1")
        .iter()
        .map(|order| (order.order.group.as_str(), order.file_pages.clone()))
        .collect();
    assert_eq!(
        pages,
        [("A", 1..=1), ("A", 2..=2), ("Z", 1..=1)],
        "each order's pages in its group PDF follow the orders of its group before it"
    );

    let eighth = commit_revert(&october(&data, 8), 2);
    index.refresh(eighth.day());
    assert_eq!(
        index.counts().get(&date(2026, 10, 8)),
        Some(&3),
        "batch 2 reverted"
    );
}

#[test]
fn a_damaged_date_is_left_out_and_named() {
    let data = TempDir::new("index-damaged");
    let folder = october(&data, 7);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    let day_toml = folder.dir().join(DAY_TOML);
    let text = fs::read_to_string(&day_toml).unwrap();
    fs::write(&day_toml, format!("# a note\n{text}")).unwrap();
    let index = SearchIndex::build(data.path(), |_, _| {}).unwrap();
    assert!(index.counts().is_empty());
    assert_eq!(
        index.damaged.keys().copied().collect::<Vec<_>>(),
        [date(2026, 10, 7)]
    );
    assert_eq!(index.damaged[&date(2026, 10, 7)].file, DAY_TOML);
}

#[test]
fn an_order_printed_again_carries_each_reprint_and_is_found_by_its_date() {
    let data = TempDir::new("index-reprints");
    commit_batch(&october(&data, 7), batch(1, outputs(1)), false, "one");
    commit_reprint(&october(&data, 7), &["580000000000000001"]);
    let mut index = SearchIndex::build(data.path(), |_, _| {}).unwrap();
    let marks = |index: &SearchIndex, id: &str| {
        let order = index
            .find(date(2026, 10, 7), &OrderId::new(id))
            .expect("saved on the 7th");
        index.reprints_of(order)
    };
    assert_eq!(
        marks(&index, "580000000000000001"),
        [ReprintMark {
            date: date(2026, 10, 7),
            number: 1
        }]
    );
    assert!(marks(&index, "580000000000000002").is_empty());
    assert!(
        index
            .find(date(2026, 10, 8), &OrderId::new("580000000000000001"))
            .is_none(),
        "not saved on the 8th"
    );

    let eighth = commit_reprint(
        &october(&data, 8),
        &["580000000000000001", "580000000000000002"],
    );
    index.refresh(eighth.day());
    assert_eq!(
        marks(&index, "580000000000000001"),
        [
            ReprintMark {
                date: date(2026, 10, 7),
                number: 1
            },
            ReprintMark {
                date: date(2026, 10, 8),
                number: 1
            }
        ],
        "a reprint of another date marks the order too"
    );
    assert_eq!(marks(&index, "580000000000000002").len(), 1);
}
