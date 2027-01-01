//! The summary of several dates on the repeat fixture: a range's dates counted, one account's
//! part, a stop, and its PDF saved where chosen, never into the date folder. Then on made-up
//! dates written as a change writes them: every figure as each date's records give it, the same
//! with a date's `summary.toml` gone, nothing written, and a date without its
//! `order-contents.csv` counted as nothing.

use std::collections::BTreeSet;

use packing_batch::{RangeRequest, RangeSummary, range_summary, save_range_summary};
use packing_engine::ids::{CourierCode, PdfId};
use packing_engine::record::{
    CopyRead, ItemPick, LeftOutCopy, LeftOutPages, LeftOutReason, OutputFile, PageReason,
};
use packing_engine::workflows::Courier;
use packing_pdf::summary_view::{Part, SummaryView};
use packing_store::{DAY_TOML, ORDER_CONTENTS_CSV, SUMMARY_TOML, write_migrated};
use testkit::{batch, time};

use super::*;

#[test]
fn a_range_counts_its_dates_and_its_pdf_is_saved_where_chosen() {
    let mut day = day("batch-range");
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    let data_dir = day.folder.dir().parent().unwrap().to_path_buf();
    let request = |dates, account| RangeRequest {
        data_dir: &data_dir,
        dates,
        account,
        names: day.workflows.names(),
        accounts: &day.accounts,
    };
    let go = AtomicBool::new(false);

    let mut read = Vec::new();
    let all = range_summary(&request(None, None), &go, |done, all| {
        read.push((done, all))
    })
    .unwrap()
    .expect("not stopped");
    assert_eq!(read, [(1, 1)], "every date, one at a time");
    assert_eq!((all.from, all.to), (date(2026, 10, 8), date(2026, 10, 8)));
    assert_eq!(all.view.totals.orders, record.orders.len());
    let names: BTreeSet<String> = record
        .orders
        .iter()
        .map(|order| account_of_shop(order.shop.as_deref(), &day.accounts).to_string())
        .collect();
    assert_eq!(all.accounts, names.iter().cloned().collect::<Vec<_>>());

    let before = request(Some(date(2026, 10, 1)..=date(2026, 10, 7)), None);
    let none = range_summary(&before, &go, |_, _| {}).unwrap().unwrap();
    assert_eq!(none.view.totals.orders, 0);
    assert!(none.view.parts.is_empty());

    let account = all.accounts[0].as_str();
    let mine = range_summary(&request(None, Some(account)), &go, |_, _| {})
        .unwrap()
        .unwrap();
    let orders = record
        .orders
        .iter()
        .filter(|order| account_of_shop(order.shop.as_deref(), &day.accounts) == account)
        .count();
    assert_eq!(mine.view.totals.orders, orders);
    assert_eq!(mine.accounts, all.accounts, "every account stays offered");

    let stopped = range_summary(&request(None, None), &AtomicBool::new(true), |_, _| {});
    assert!(stopped.unwrap().is_none());

    let listed = || -> Vec<_> {
        fs::read_dir(day.folder.dir())
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect()
    };
    let in_folder = listed();
    let chosen = TempDir::new("batch-range-chosen");
    let target = chosen.path().join("Summary.pdf");
    save_range_summary(&day.worker, &all.view, &target).unwrap();
    assert!(target.is_file());
    assert_eq!(
        listed(),
        in_folder,
        "nothing is written into the date folder"
    );
}

const ALFA: &str = "Toko Alfa";
const BETA: &str = "Toko Beta";
/// A shop no account lists.
const LIAR: &str = "Toko Liar";
const JNT: &str = "jnt-express";
const SICEPAT: &str = "sicepat";

fn range_accounts() -> Vec<Account> {
    vec![
        Account {
            name: "Alfa".into(),
            shops: vec![ALFA.into()],
        },
        Account {
            name: "Beta".into(),
            shops: vec!["toko beta".into()],
        },
    ]
}

fn range_couriers() -> Vec<Courier> {
    [(JNT, "J&T Express"), (SICEPAT, "SiCepat")]
        .map(|(code, name)| Courier {
            code: CourierCode::new(code),
            name: name.into(),
        })
        .to_vec()
}

/// Batch `number` (1 or 2) of testkit's three orders (Sepatu, Sepatu, Spion ×2), each with its
/// shop and courier; batch 2's Order IDs its own, and no repeat.
fn record(number: u8, shops: [Option<&str>; 3], couriers: [Option<&str>; 3]) -> BatchSaved {
    let outputs = ["A Sepatu x2", "Z Lainnya x1"].map(|name| OutputFile {
        file: format!("{number}-{name}.pdf"),
        group: Some(name[..1].to_string()),
    });
    let mut saved = batch(number, outputs.to_vec());
    for ((order, shop), courier) in saved.orders.iter_mut().zip(shops).zip(couriers) {
        order.shop = shop.map(str::to_string);
        order.courier = courier.map(CourierCode::new);
        if number == 2 {
            order.order_id = OrderId::new(order.order_id.as_str().replace("5800", "5801"));
        }
    }
    if number == 2 {
        saved.left_out.clear();
    }
    saved
}

/// Batch 2 without an order: a copy of one saved in batch 1, of a listed shop, and pages that are
/// no label.
fn no_order() -> BatchSaved {
    let mut saved = batch(2, Vec::new());
    let pdf = PdfId::new(2);
    saved.orders.clear();
    saved.contents.clear();
    saved.warnings.clear();
    saved.left_out = vec![LeftOutCopy {
        order_id: OrderId::new("580000000000000002"),
        pdf,
        page_start: 1,
        page_end: 1,
        reason: LeftOutReason::SavedEarlier {
            batch: BatchId::new(1),
        },
        read: CopyRead {
            shop: Some(BETA.into()),
            ..CopyRead::default()
        },
    }];
    saved.left_out_pages = vec![LeftOutPages {
        pdf,
        page_start: 2,
        page_end: 4,
        reason: PageReason::NotALabel,
    }];
    saved
}

/// 5 Oct with nothing saved; 6 Oct damaged; 7 Oct two batches of every kind of shop, one order
/// with no courier; 8 Oct one batch, its last label (Spion ×2) of two
/// orders; 9 Oct a batch of the shop no account lists, one order of two items, and a batch without an
/// order.
fn range_dates(data_dir: &std::path::Path) {
    let alfa = Some(ALFA);
    let mut nine = record(1, [Some(LIAR); 3], [Some(JNT); 3]);
    nine.contents[1].items.insert(
        0,
        ItemPick {
            name: "Sarung Jok".into(),
            variant: "hitam".into(),
            quantity: 1,
            sku: None,
        },
    );
    let mut eight = record(1, [alfa, alfa, Some(BETA)], [Some(JNT); 3]);
    eight.orders[2].other_ids.ids = vec![OrderId::new("580000000000000900")];
    let dates = [
        (
            7,
            vec![
                record(
                    1,
                    [alfa, Some(BETA), Some(LIAR)],
                    [Some(JNT), Some(JNT), Some(SICEPAT)],
                ),
                record(2, [None, alfa, alfa], [None, Some(JNT), Some(JNT)]),
            ],
        ),
        (8, vec![eight]),
        (9, vec![nine, no_order()]),
    ];
    for (day, records) in dates {
        let mut dated = packing_store::Day::new(date(2026, 10, day));
        for saved in records {
            dated
                .save_batch(saved, false, time("2026-10-07T09:12:00+07:00"))
                .unwrap();
        }
        write_migrated(data_dir, dated).unwrap();
    }
    fs::create_dir_all(DateFolder::new(data_dir, date(2026, 10, 5)).dir()).unwrap();
    let damaged = DateFolder::new(data_dir, date(2026, 10, 6));
    fs::create_dir_all(damaged.dir()).unwrap();
    fs::write(damaged.dir().join(DAY_TOML), "not a day").unwrap();
}

/// The view as lines: its title and counts, then each part's rows with their numbers.
fn lines(view: &SummaryView) -> Vec<String> {
    let mut lines = vec![view.title.clone(), view.counts.clone()];
    for part in &view.parts {
        match part {
            Part::Days { rows, .. } => {
                lines.extend(rows.iter().map(|day| {
                    format!("{} {} {} {}", day.date, day.orders, day.units, day.batches)
                }))
            }
            Part::Counts(section) => lines.extend(section.rows.iter().map(|row| {
                let counts = row.counts.iter().flatten().map(|count| count.n.to_string());
                format!(
                    "{}: {} {}",
                    section.heading,
                    row.text,
                    counts.collect::<Vec<_>>().join(" ")
                )
            })),
            Part::Picks { rows, .. } => lines.extend(
                rows.iter()
                    .map(|pick| format!("pick {} / {} {}", pick.name, pick.variant, pick.units)),
            ),
            Part::Contents { right, rows, .. } => {
                lines.push(right.clone());
                lines.extend(rows.iter().map(|row| {
                    let items = (row.items.iter())
                        .map(|item| format!("{} / {} ×{}", item.name, item.variant, item.quantity));
                    let items: Vec<String> = items.collect();
                    format!("{}. {} = {}", row.number, items.join(" + "), row.labels)
                }));
            }
            other => panic!("not a part of a summary of several dates: {other:?}"),
        }
    }
    lines
}

#[test]
fn a_range_shows_each_dates_records_with_or_without_its_summary_toml() {
    let data = TempDir::new("batch-range-dates");
    range_dates(data.path());
    let (accounts, couriers) = (range_accounts(), range_couriers());
    let summary = |account| -> RangeSummary {
        let request = RangeRequest {
            data_dir: data.path(),
            dates: None,
            account,
            names: testkit::names(&couriers),
            accounts: &accounts,
        };
        let mut read = Vec::new();
        let summary = range_summary(&request, &AtomicBool::new(false), |done, all| {
            read.push((done, all))
        });
        assert_eq!(
            read.last(),
            Some(&(5, 5)),
            "every date, the empty and the damaged one too"
        );
        summary.unwrap().expect("not stopped")
    };
    let all = summary(None);
    assert_eq!(
        lines(&all.view),
        [
            "Stats · All accounts · 2026-10-05 to 2026-10-09",
            "13 orders · 17 units · 4 batches",
            "2026-10-07 6 8 2",
            "2026-10-08 4 4 1",
            "2026-10-09 3 5 1",
            "Accounts: Alfa 5 6",
            "Accounts: No account 5 8",
            "Accounts: Beta 3 3",
            "Couriers: J&T Express 10",
            "Couriers: SiCepat 1",
            "Couriers: Unknown 1",
            "pick Sarung Jok / hitam 1",
            "pick Sepatu Standar Samping Motor / honda 8",
            "pick Spion Beat /  8",
            "3 contents · 12 labels",
            "1. Sepatu Standar Samping Motor / honda ×1 = 8",
            "2. Spion Beat /  ×2 = 3",
            "3. Sarung Jok / hitam ×1 + Spion Beat /  ×2 = 1",
        ]
    );
    assert_eq!(all.accounts, ["Alfa", "Beta", NO_ACCOUNT]);
    let beta = summary(Some("Beta"));
    assert_eq!(
        lines(&beta.view),
        [
            "Stats · Beta · 2026-10-05 to 2026-10-09",
            "3 orders · 3 units · 2 batches",
            "2026-10-07 1 1 1",
            "2026-10-08 2 2 1",
            "Couriers: J&T Express 2",
            "pick Sepatu Standar Samping Motor / honda 1",
            "pick Spion Beat /  2",
            "2 contents · 2 labels",
            "1. Sepatu Standar Samping Motor / honda ×1 = 1",
            "2. Spion Beat /  ×2 = 1",
        ]
    );
    assert_eq!(beta.accounts, all.accounts, "every account stays offered");
    let none = summary(Some(NO_ACCOUNT));
    assert_eq!(lines(&none.view)[1], "5 orders · 8 units · 3 batches");

    let seventh = DateFolder::new(data.path(), date(2026, 10, 7));
    fs::remove_file(seventh.dir().join(SUMMARY_TOML)).unwrap();
    let listed = || -> Vec<_> {
        let entries = fs::read_dir(seventh.dir()).unwrap().flatten();
        entries.map(|entry| entry.file_name()).collect()
    };
    let before = listed();
    assert_eq!(summary(None), all, "counted from its files the same");
    assert_eq!(summary(Some("Beta")), beta);
    assert_eq!(listed(), before, "nothing is written");

    let eighth = DateFolder::new(data.path(), date(2026, 10, 8));
    fs::remove_file(eighth.dir().join(ORDER_CONTENTS_CSV)).unwrap();
    let without = lines(&summary(None).view);
    assert_eq!(without[1], "9 orders · 13 units · 3 batches");
    assert!(!without.iter().any(|line| line.starts_with("2026-10-08")));
}
