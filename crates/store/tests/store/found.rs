//! The orders of a date as Search finds them, by their fields, with their pages in their group PDF
//! and their trace; an account's orders of a date; and each date's summary from its `day.toml`:
//! its orders, a reverted batch gone, a damaged date named, an order's reprints.

use std::fs;

use jiff::civil::date;
use packing_engine::accounts::Account;
use packing_engine::ids::OrderId;
use packing_engine::record::BatchSaved;
use packing_engine::rules::parse_filter;
use packing_store::{
    DAY_TOML, DateFolder, DateShops, Day, ReprintMark, Summaries, date_seals, find, matching,
};
use testkit::TempDir;

use crate::common::{batch, commit_batch, commit_reprint, commit_revert, outputs, read, second};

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

/// The date as read from its files after `saved` is committed to it.
fn day(folder: &DateFolder, saved: BatchSaved) -> Day {
    commit_batch(folder, saved, false, "saved");
    read(folder).day().clone()
}

/// The IDs of the orders of `day` the filter matches.
fn ids(day: &Day, filter: &str) -> Vec<String> {
    matching(day, &parse_filter(filter).unwrap(), &[], &[])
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
            "order_id equals \"580000000000000002\"",
            vec!["580000000000000002"],
        ),
        (
            "tracking_id starts_with \"jy0000000003\"",
            vec!["580000000000000003"],
        ),
        (
            "name contains \"spion\" and line_quantity = 2",
            vec!["580000000000000002"],
        ),
        (
            "seller_sku equals \"SELL-SEP-01\" and variation equals \"honda\"",
            vec!["580000000000000001", "580000000000000003"],
        ),
        (
            "courier equals \"jnt-express\" and ship_by = \"2026-10-08\" and total_quantity = 1",
            vec!["580000000000000001", "580000000000000003"],
        ),
        (
            "display_name equals \"Sepatu Standar Samping Motor — honda\"",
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
        &[],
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
fn an_accounts_orders_of_a_date_are_counted_once_and_follow_its_shops_now() {
    let data = TempDir::new("found-account");
    day(&october(&data, 7), batch(1, outputs(1)));
    day(&october(&data, 8), batch(1, outputs(1)));
    day(&october(&data, 8), second());
    let mut summaries = Summaries::build(data.path(), |_, _| {}).unwrap();
    let rows = |summaries: &Summaries, account: &str, accounts: &[Account]| {
        summaries
            .account_dates(account, accounts)
            .iter()
            .map(|row| (row.date.day(), row.orders, row.batches))
            .collect::<Vec<_>>()
    };
    assert!(
        rows(&summaries, "Toko Alfa", &accounts()).is_empty(),
        "not counted yet"
    );
    let uncounted = summaries.uncounted();
    assert_eq!(
        uncounted,
        [date(2026, 10, 8), date(2026, 10, 7)],
        "newest first"
    );
    for date in uncounted {
        summaries.count(date, DateShops::read(data.path(), date).unwrap());
    }
    assert_eq!(
        rows(&summaries, "Toko Alfa", &accounts()),
        [(8, 6, 2), (7, 3, 1)]
    );
    assert!(rows(&summaries, "Toko Beta", &accounts()).is_empty());
    let mut renamed = accounts();
    renamed[0].name = "Alfa Baru".into();
    assert_eq!(
        rows(&summaries, "Alfa Baru", &renamed).len(),
        2,
        "a renamed account has its shop's saved orders"
    );

    let eighth = commit_revert(&october(&data, 8), 2);
    summaries.refresh(eighth.day());
    summaries.count(date(2026, 10, 8), DateShops::default());
    assert_eq!(
        rows(&summaries, "Toko Alfa", &accounts())[0],
        (8, 3, 1),
        "a commit counts its date anew, and a count read before it is not kept"
    );
    summaries.take_in(data.path(), date(2026, 10, 7)).unwrap();
    assert_eq!(
        summaries.uncounted(),
        [date(2026, 10, 7)],
        "read again, to be counted again"
    );
}

#[test]
fn each_dates_summary_counts_its_orders_from_day_toml() {
    let data = TempDir::new("summaries");
    commit_batch(&october(&data, 7), batch(1, outputs(1)), false, "seventh");
    commit_batch(&october(&data, 8), batch(1, outputs(1)), false, "eighth");
    commit_batch(&october(&data, 8), second(), false, "second");
    fs::create_dir_all(october(&data, 9).dir()).unwrap();
    let mut read_dates = Vec::new();
    let mut summaries =
        Summaries::build(data.path(), |done, all| read_dates.push((done, all))).unwrap();
    assert_eq!(
        read_dates,
        [(1, 3), (2, 3), (3, 3)],
        "each date read is told"
    );
    let counts = |summaries: &Summaries| summaries.counts().into_iter().collect::<Vec<_>>();
    assert_eq!(
        counts(&summaries),
        [(date(2026, 10, 7), 3), (date(2026, 10, 8), 6)],
        "a date without a saved batch has no count"
    );

    let eighth = commit_revert(&october(&data, 8), 2);
    summaries.refresh(eighth.day());
    assert_eq!(
        counts(&summaries)[1],
        (date(2026, 10, 8), 3),
        "batch 2 reverted"
    );
    commit_revert(&october(&data, 7), 1);
    summaries.take_in(data.path(), date(2026, 10, 7)).unwrap();
    assert_eq!(counts(&summaries), [(date(2026, 10, 8), 3)], "read again");
}

#[test]
fn a_damaged_day_toml_is_named() {
    let data = TempDir::new("summaries-damaged");
    let folder = october(&data, 7);
    commit_batch(&folder, batch(1, outputs(1)), false, "one");
    let day_toml = folder.dir().join(DAY_TOML);
    let text = fs::read_to_string(&day_toml).unwrap();
    fs::write(&day_toml, format!("# a note\n{text}")).unwrap();
    let mut summaries = Summaries::build(data.path(), |_, _| {}).unwrap();
    assert!(summaries.counts().is_empty());
    assert_eq!(summaries.damaged[&date(2026, 10, 7)].file, DAY_TOML);

    fs::remove_file(&day_toml).unwrap();
    summaries.take_in(data.path(), date(2026, 10, 7)).unwrap();
    assert_eq!(
        summaries.damaged[&date(2026, 10, 7)].reason,
        "it is missing beside orders.csv and order-contents.toml"
    );
    fs::remove_dir_all(folder.dir()).unwrap();
    summaries.take_in(data.path(), date(2026, 10, 7)).unwrap();
    assert!(summaries.damaged.is_empty(), "a date gone is not named");
}

#[test]
fn an_order_printed_again_carries_each_reprint() {
    let data = TempDir::new("summaries-reprints");
    commit_batch(&october(&data, 7), batch(1, outputs(1)), false, "one");
    commit_reprint(&october(&data, 7), &["580000000000000001"]);
    let mut summaries = Summaries::build(data.path(), |_, _| {}).unwrap();
    let marks = |summaries: &Summaries, id: &str| summaries.reprints_of(&OrderId::new(id));
    let on = |day: i8| ReprintMark {
        date: date(2026, 10, day),
        number: 1,
    };
    assert_eq!(marks(&summaries, "580000000000000001"), [on(7)]);
    assert!(marks(&summaries, "580000000000000002").is_empty());

    let eighth = commit_reprint(
        &october(&data, 8),
        &["580000000000000001", "580000000000000002"],
    );
    summaries.refresh(eighth.day());
    assert_eq!(
        marks(&summaries, "580000000000000001"),
        [on(7), on(8)],
        "a reprint of another date marks the order too"
    );
    assert_eq!(marks(&summaries, "580000000000000002").len(), 1);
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
    let seals = date_seals(data.path()).unwrap();
    assert_eq!(seals[&date(2026, 10, 7)].as_deref(), Some(seal));
    assert_eq!(seals[&date(2026, 10, 8)], None, "no day.toml");
}
