//! The orders of a date as Search finds them, by their fields, with their pages in their group PDF
//! and their trace; and each date's summary from its `day.toml`, read when asked for:
//! its orders, a reverted batch gone, a damaged date named.

use std::fs;

use jiff::civil::date;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::{BatchSaved, OtherOrderIds};
use packing_engine::rules::parse_filter;
use packing_store::{DAY_TOML, DateFolder, DateRead, Day, Summaries, date_seal, find, matching};
use testkit::TempDir;

use crate::common::{batch, commit_batch, commit_revert, outputs, read, second};

fn october(data: &TempDir, day: i8) -> DateFolder {
    DateFolder::new(data.path(), date(2026, 10, day))
}

/// The date as read from its files after `saved` is committed to it.
fn day(folder: &DateFolder, saved: BatchSaved) -> Day {
    commit_batch(folder, saved, false, "saved");
    read(folder).day().clone()
}

/// The IDs of the orders of `day` the filter matches.
fn ids(day: &Day, filter: &str) -> Vec<String> {
    matching(
        day,
        &parse_filter(filter).unwrap(),
        testkit::names(&[]),
        &[],
    )
    .iter()
    .map(|order| order.order.order_id.to_string())
    .collect()
}

#[test]
fn a_dates_live_orders_are_found_by_their_fields() {
    let data = TempDir::new("found");
    let seventh = day(&october(&data, 7), batch(1, outputs(1)));
    let cases = [
        (
            "order_id == \"580000000000000002\"",
            vec!["580000000000000002"],
        ),
        (
            "tracking_id.starts_with(\"jy0000000003\")",
            vec!["580000000000000003"],
        ),
        (
            "items.any( name.contains(\"spion\") and quantity == 2 )",
            vec!["580000000000000002"],
        ),
        (
            "items.all( sku == \"SELL-SEP-01\" and variant == \"honda\" )",
            vec!["580000000000000001", "580000000000000003"],
        ),
        (
            "courier == \"jnt-express\" and ship_by == \"2026-10-08\" and total_quantity == 1",
            vec!["580000000000000001", "580000000000000003"],
        ),
        (
            "items.any( display_name == \"Sepatu Standar Samping Motor — honda\" )",
            vec!["580000000000000001", "580000000000000003"],
        ),
    ];
    for (filter, want) in cases {
        assert_eq!(ids(&seventh, filter), want, "{filter}");
    }

    let found = find(&seventh, &OrderId::new("580000000000000002")).unwrap();
    assert_eq!(
        (
            found.file.as_str(),
            found.input.as_str(),
            found.group_name.as_str()
        ),
        ("1-Z Lainnya x1.pdf", "labels_1.pdf", "Lainnya")
    );
    assert_eq!(found.items[0].name, "Spion Beat");
    assert!(find(&seventh, &OrderId::new("580000000000000009")).is_none());
    let pages: Vec<_> = matching(
        &seventh,
        &parse_filter("distinct_items >= 1").unwrap(),
        testkit::names(&[]),
        &[],
    )
    .iter()
    .map(|order| (order.order.group.clone(), order.file_pages.clone()))
    .collect();
    assert_eq!(
        pages,
        [
            ("A".to_string(), 1..=1),
            ("A".to_string(), 2..=2),
            ("Z".to_string(), 1..=1)
        ],
        "each order's pages in its group PDF follow the orders of its group before it"
    );
}

#[test]
fn a_label_for_two_orders_is_found_by_either_id_as_saved() {
    let data = TempDir::new("found-two-orders");
    let mut saved = batch(1, outputs(1));
    let (first, other) = ("580000000000000001", OrderId::new("580000000000000008"));
    let order = &mut saved.orders[0];
    order.page_end = 2;
    order.other_ids = OtherOrderIds {
        ids: vec![other.clone(), OrderId::new("580000000000000009")],
        pages: [(2, other.clone())].into(),
    };
    saved.orders[2].page_start = 5;
    saved.orders[2].page_end = 5;
    saved.inputs[0].page_count = 5;
    let left = &mut saved.left_out[0];
    left.read.other_ids.ids = vec![other.clone()];
    saved.warnings.clear();
    let seventh = day(&october(&data, 7), saved.clone());
    let read = &seventh.live[&BatchId::FIRST].saved;
    assert_eq!(read.orders[0].other_ids, saved.orders[0].other_ids);
    assert_eq!(
        read.left_out[0].read.other_ids.ids,
        std::slice::from_ref(&other)
    );
    for filter in [
        format!("order_id == \"{other}\""),
        format!("order_id.contains(\"{other}\")"),
        format!("order_id.starts_with(\"{other}\")"),
    ] {
        assert_eq!(ids(&seventh, &filter), [first], "{filter}");
    }
    let found = find(&seventh, &other).unwrap();
    assert_eq!(found.order.order_id.as_str(), first);
    assert_eq!(found.file_pages, 1..=2);
}

#[test]
fn each_dates_summary_counts_its_orders_from_day_toml() {
    let data = TempDir::new("summaries");
    commit_batch(&october(&data, 7), batch(1, outputs(1)), false, "seventh");
    commit_batch(&october(&data, 8), batch(1, outputs(1)), false, "eighth");
    commit_batch(&october(&data, 8), second(), false, "second");
    fs::create_dir_all(october(&data, 9).dir()).unwrap();
    let mut summaries = Summaries::default();
    let counts = |summaries: &Summaries| [7, 8, 9].map(|day| summaries.labels(date(2026, 10, day)));
    assert_eq!(
        counts(&summaries),
        [None; 3],
        "no date is read before it is asked for"
    );
    summaries.take(DateRead::of(data.path(), date(2026, 10, 7)).unwrap());
    assert_eq!(counts(&summaries), [Some(3), None, None]);
    for day in [8, 9] {
        summaries.take(DateRead::of(data.path(), date(2026, 10, day)).unwrap());
    }
    assert_eq!(
        counts(&summaries),
        [Some(3), Some(6), Some(0)],
        "a date without a saved batch counts none"
    );
    assert_eq!(summaries.read_dates().len(), 3);

    let eighth = commit_revert(&october(&data, 8), 2);
    summaries.refresh(eighth.day());
    assert_eq!(counts(&summaries)[1], Some(3), "batch 2 reverted");
    commit_revert(&october(&data, 7), 1);
    summaries.take(DateRead::of(data.path(), date(2026, 10, 7)).unwrap());
    assert_eq!(counts(&summaries)[0], Some(0), "read again");
}

#[test]
fn a_damaged_day_toml_is_named() {
    let data = TempDir::new("summaries-damaged");
    let folder = october(&data, 7);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    let day_toml = folder.dir().join(DAY_TOML);
    let text = fs::read_to_string(&day_toml).unwrap();
    fs::write(&day_toml, format!("not toml [\n{text}")).unwrap();
    let mut summaries = Summaries::default();
    summaries.take(DateRead::of(data.path(), date(2026, 10, 7)).unwrap());
    assert_eq!(summaries.labels(date(2026, 10, 7)), Some(0));
    assert_eq!(summaries.damaged[&date(2026, 10, 7)].file, DAY_TOML);

    fs::remove_file(&day_toml).unwrap();
    summaries.take(DateRead::of(data.path(), date(2026, 10, 7)).unwrap());
    assert_eq!(
        summaries.damaged[&date(2026, 10, 7)].reason,
        "it is missing"
    );
    fs::remove_dir_all(folder.dir()).unwrap();
    summaries.take(DateRead::of(data.path(), date(2026, 10, 7)).unwrap());
    assert!(summaries.damaged.is_empty(), "a date gone is not named");
}

#[test]
fn a_seal_is_read_from_the_end_of_day_toml() {
    let data = TempDir::new("seals");
    let folder = october(&data, 7);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    fs::create_dir_all(october(&data, 8).dir()).unwrap();
    let text = fs::read_to_string(folder.dir().join(DAY_TOML)).unwrap();
    let seal = text.trim_end().rsplit("# sha256: ").next().unwrap();
    assert!(text.len() > 256, "the tail starts inside a line");
    let seal_of = |day: i8| date_seal(data.path(), date(2026, 10, day)).unwrap();
    assert_eq!(seal_of(7).as_deref(), Some(seal));
    assert_eq!(seal_of(8), None, "no day.toml");
    assert_eq!(seal_of(9), None, "no folder");
}
