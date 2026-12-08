//! The Summary screen's summaries, read from the saved date without writing a file, and saved
//! where the owner chooses without writing into the data folder.

use std::fs;

use packing_engine::ids::BatchId;
use packing_pdf::summary_order::{Direction, PickKey, Sort, SummaryOrder};
use packing_pdf::summary_view::Part;
use testkit::TempDir;

use super::{DAY, read, save, skipped, started};
use crate::commands::day::summary::{save_pdf, summary_of};

#[test]
fn a_summary_is_read_without_writing_a_file() {
    let Some((program, state, _guard)) = started("app-summary") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let output = program.path().join("data").join(DAY);
    fs::remove_file(output.join("1 Summary.pdf")).unwrap();

    let of = |batch, account| summary_of(&state, DAY, (batch, account), SummaryOrder::default());
    let batch = of(Some(BatchId::new(1)), None).unwrap();
    assert!(batch.counts.starts_with("4 orders"), "{}", batch.counts);
    assert!(matches!(batch.parts.last(), Some(Part::Picks { .. })));
    let orders: Vec<Option<&str>> = batch
        .parts
        .iter()
        .filter_map(|part| match part {
            Part::Contents { label_order, .. } => Some(label_order.as_deref()),
            _ => None,
        })
        .collect();
    assert_eq!(
        orders,
        [Some("Labels: Legacy order")],
        "under the group, the order of its labels"
    );
    let mine = of(Some(BatchId::new(1)), Some("Toko Lain")).unwrap();
    assert!(mine.title.contains("Toko Lain"), "{}", mine.title);
    let day = of(None, None).unwrap();
    assert!(day.counts.contains("1 batch"), "{}", day.counts);
    assert!(
        day.parts.iter().all(|part| !matches!(
            part,
            Part::Contents {
                label_order: Some(_),
                ..
            }
        )),
        "a date's contents have no label order"
    );

    assert!(!output.join("1 Summary.pdf").exists());
    assert!(!output.join("Day Summary.pdf").exists());
    assert!(of(Some(BatchId::new(9)), None).is_err());
    assert!(of(None, Some("No such account")).is_err());

    let most_first = SummaryOrder {
        picks: Sort {
            key: PickKey::Units,
            direction: Direction::Descending,
        },
        ..SummaryOrder::default()
    };
    let sorted = summary_of(&state, DAY, (None, None), most_first).unwrap();
    let Some(Part::Picks { rows, .. }) = sorted
        .parts
        .iter()
        .find(|p| matches!(p, Part::Picks { .. }))
    else {
        panic!("the day has picks");
    };
    assert!(
        rows.windows(2).all(|pair| pair[0].units >= pair[1].units),
        "{rows:?}"
    );
}

#[test]
fn a_summary_is_saved_where_chosen_and_nowhere_else() {
    let Some((program, state, _guard)) = started("app-summary-save") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let output = program.path().join("data").join(DAY);
    let before = fs::read_dir(&output).unwrap().count();
    let chosen = TempDir::new("app-summary-chosen");
    for (batch, account, file) in [
        (Some(BatchId::new(1)), None, "batch.pdf"),
        (Some(BatchId::new(1)), Some("Toko Lain"), "batch mine.pdf"),
        (None, None, "day.pdf"),
    ] {
        let target = chosen.path().join(file);
        let found = save_pdf(
            &state,
            DAY,
            (batch, account),
            SummaryOrder::default(),
            &target,
        )
        .unwrap();
        assert!(found.is_empty() && target.is_file(), "{file}: {found:?}");
    }
    assert_eq!(
        fs::read_dir(&output).unwrap().count(),
        before,
        "the date folder is as it was"
    );
    let none = chosen.path().join("none.pdf");
    assert!(
        save_pdf(
            &state,
            DAY,
            (None, Some("No such account")),
            SummaryOrder::default(),
            &none
        )
        .is_err()
    );
    assert!(!none.exists());
}
