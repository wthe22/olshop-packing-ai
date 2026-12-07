//! The summary of several dates on the repeat fixture: a range's dates counted, one account's
//! part, a stop, and its PDF saved where chosen, never into the date folder.

use std::collections::BTreeSet;

use packing_batch::{RangeRequest, range_summary, save_range_summary};

use super::*;

#[test]
fn a_range_counts_its_dates_and_its_pdf_is_saved_where_chosen() {
    let Some(mut day) = day("batch-range") else {
        return skipped();
    };
    let draft = day.read_inputs().unwrap();
    let record = saved(day.save(&draft, false)).record;
    let data_dir = day.folder.dir().parent().unwrap().to_path_buf();
    let request = |dates, account| RangeRequest {
        data_dir: &data_dir,
        dates,
        account,
        couriers: &day.workflows.couriers,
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
