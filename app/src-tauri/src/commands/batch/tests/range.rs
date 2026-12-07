//! The Summary page: the summary of several dates read from the saved date, kept while the page is
//! open, stopped, and saved where the owner chooses without writing into the data folder.

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use packing_pdf::summary_order::SummaryOrder;
use packing_pdf::summary_view::Part;
use testkit::TempDir;

use super::{DAY, read, save, skipped, started};
use crate::AppState;
use crate::commands::range::{
    RangeChoice, cancel, close, read_view, save_pdf, stopped, summary_of,
};
use crate::commands::search::DateRange;

fn choice(range: Option<(&str, &str)>, account: Option<&str>) -> RangeChoice {
    RangeChoice {
        range: range.map(|(from, to)| DateRange {
            from: from.into(),
            to: to.into(),
        }),
        account: account.map(Into::into),
    }
}

#[test]
fn a_summary_of_several_dates_is_read_once_while_the_page_is_open() {
    let Some((program, state, _guard)) = started("app-range") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let mut told = Vec::new();
    let shown = read_view(
        &state,
        &choice(None, None),
        SummaryOrder::default(),
        |progress| told.push((progress.done, progress.all)),
    )
    .unwrap()
    .expect("not stopped");
    assert_eq!(told, [(1, 1)], "each date read is told");
    assert_eq!((shown.from.as_str(), shown.to.as_str()), (DAY, DAY));
    assert!(matches!(shown.view.parts[0], Part::Days { .. }));

    let go = AtomicBool::new(false);
    let reads = Cell::new(0);
    let mut quiet = |_: usize, _: usize| reads.set(reads.get() + 1);
    let all = summary_of(&state, &choice(None, None), &go, &mut quiet)
        .unwrap()
        .expect("the summary kept");
    assert_eq!(all.view.totals.orders, shown.view.totals.orders);
    assert_eq!(reads.get(), 0, "the summary kept is not read again");
    let before = choice(Some(("2026-10-01", "2026-10-07")), None);
    let none = summary_of(&state, &before, &go, &mut quiet)
        .unwrap()
        .unwrap();
    assert_eq!(none.view.totals.orders, 0);
    let backwards = choice(Some(("2026-10-09", "2026-10-01")), None);
    assert!(summary_of(&state, &backwards, &go, &mut quiet).is_err());

    let mine = summary_of(&state, &choice(None, Some("Toko Lain")), &go, &mut quiet)
        .unwrap()
        .unwrap();
    assert!(mine.view.totals.orders < all.view.totals.orders);
    assert_eq!(mine.accounts, all.accounts);

    let stopped = AtomicBool::new(true);
    let one = choice(Some((DAY, DAY)), None);
    assert!(
        summary_of(&state, &one, &stopped, &mut quiet)
            .unwrap()
            .is_none()
    );

    // The page closed: the summary kept is dropped, so the same choice reads its dates again, and a
    // data folder that cannot be listed is named.
    close(&state);
    let data = program.path().join("data");
    fs::remove_dir_all(&data).unwrap();
    fs::write(&data, "not a folder").unwrap();
    assert!(summary_of(&state, &choice(None, None), &go, &mut quiet).is_err());
}

#[test]
fn a_new_reading_stops_the_one_before_and_cancel_stops_the_last() {
    let state = AppState::new(PathBuf::new());
    let first = state.range_stop().start();
    let second = state.range_stop().start();
    assert!(first.load(Ordering::Relaxed));
    assert!(!second.load(Ordering::Relaxed));
    cancel(&state);
    assert!(second.load(Ordering::Relaxed));
    assert_eq!(stopped("cancelled"), "the summary task stopped: cancelled");
}

#[test]
fn a_summary_of_several_dates_is_saved_where_chosen_and_nowhere_else() {
    let Some((program, state, _guard)) = started("app-range-save") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let output = program.path().join("data").join(DAY);
    let before = fs::read_dir(&output).unwrap().count();
    let chosen = TempDir::new("app-range-chosen");
    let target = chosen.path().join("Summary.pdf");
    let all = choice(None, None);
    save_pdf(&state, &all, SummaryOrder::default(), &target).unwrap();
    assert!(target.is_file());
    assert_eq!(fs::read_dir(&output).unwrap().count(), before);

    let nowhere = chosen.path().join("gone").join("Summary.pdf");
    assert!(save_pdf(&state, &all, SummaryOrder::default(), &nowhere).is_err());
}
