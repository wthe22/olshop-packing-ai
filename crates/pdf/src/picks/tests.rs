use pdfium_render::prelude::*;
use testkit::{TempDir, vendor_dir};

use super::grouped;
use crate::summary_pdf::write_view;
use crate::summary_view::{PICKS_HEADING, Part, Pick, SummaryView, Totals};

fn pick(units: i64, name: &str, variant: &str) -> Pick {
    Pick {
        units,
        name: name.into(),
        variant: variant.into(),
        sku: None,
    }
}

/// A text the page draws, and the left of its box in points.
struct Drawn {
    text: String,
    left: f32,
}

/// Each page's texts of `picks` written as a summary's pick pages; none without PDFium.
fn written(tag: &str, picks: Vec<Pick>) -> Option<Vec<Vec<Drawn>>> {
    let Some(vendor) = vendor_dir() else {
        eprintln!("skipped: run tools/get-pdfium.sh");
        return None;
    };
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new(tag);
    let path = dir.path().join("picks.pdf");
    let view = SummaryView {
        title: "Summary · All accounts · 2026-10-07 · batch 1".into(),
        counts: "3 orders · 4 units · 2 groups".into(),
        totals: Totals::default(),
        parts: vec![Part::Picks {
            heading: PICKS_HEADING.into(),
            rows: picks,
        }],
        shares: false,
    };
    write_view(&pdfium, &path, &view, "09:12").expect("write the picks");
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    let pages = doc
        .pages()
        .iter()
        .map(|page| {
            page.objects()
                .iter()
                .filter_map(|object| {
                    let text = object.as_text_object()?.text().trim().to_string();
                    let left = object.bounds().ok()?.left().value;
                    Some(Drawn { text, left })
                })
                .collect()
        })
        .collect();
    Some(pages)
}

fn count(page: &[Drawn], text: &str) -> usize {
    page.iter().filter(|drawn| drawn.text == text).count()
}

/// The left of the first text drawn as `text` on `page`.
fn left_of(page: &[Drawn], text: &str) -> f32 {
    page.iter()
        .find(|drawn| drawn.text == text)
        .unwrap_or_else(|| panic!("{text} drawn"))
        .left
}

/// One table: the heads over their columns, the units after the variations, every row naming its item,
/// every variation in one column, an item's pick of no variation beside its others saying so, and none said for an item
/// of one pick.
#[test]
fn every_row_names_its_item_its_variation_in_a_column() {
    let Some(pages) = written(
        "picks-one-table",
        vec![
            pick(1, "Sepatu Standar Samping Motor", ""),
            pick(96, "Sepatu Standar Samping Motor", "suzuki"),
            pick(1234, "Sepatu Standar Samping Motor", "yamaha"),
            pick(12, "Spion Beat", ""),
            pick(4, "Tas Motor", "hitam"),
        ],
    ) else {
        return;
    };
    assert_eq!(pages.len(), 1);
    let page = &pages[0];
    for head in ["Units", "Item", "Variant", "Spion Beat", "1,234"] {
        assert_eq!(count(page, head), 1, "{head}");
    }
    assert_eq!(
        count(page, "Sepatu Standar Samping Motor"),
        3,
        "a name on every row"
    );
    assert_eq!(
        count(page, "No variant"),
        1,
        "only beside the item's others"
    );
    assert!(left_of(page, "Units") > left_of(page, "SKU"));
    assert!(left_of(page, "1,234") > left_of(page, "SKU"));
    for column in [
        [
            "Item",
            "Sepatu Standar Samping Motor",
            "Spion Beat",
            "Tas Motor",
        ],
        ["Variant", "No variant", "suzuki", "yamaha"],
    ] {
        let lefts: Vec<f32> = column.iter().map(|text| left_of(page, text)).collect();
        for left in &lefts {
            assert!(
                (left - lefts[0]).abs() < 1.0,
                "one column: {column:?} {lefts:?}"
            );
        }
    }
}

/// A row that does not fit at the foot of a page starts the next page whole, its name's lines with
/// its variation, under the bar again and the heads.
#[test]
fn a_row_that_does_not_fit_starts_on_the_next_page() {
    let picks: Vec<Pick> = (1..=40)
        .map(|n| {
            let name = format!("Barang {n:02} {}ujung{n:02}", "panjang ".repeat(14));
            pick(n, &name, &format!("varian {n:02}"))
        })
        .collect();
    let Some(pages) = written("picks-next-page", picks) else {
        return;
    };
    assert!(pages.len() > 1, "{} pages", pages.len());
    for n in 1..=40 {
        let holding: Vec<usize> = pages
            .iter()
            .enumerate()
            .filter(|(_, page)| {
                let has = |part: &str| page.iter().any(|drawn| drawn.text.contains(part));
                has(&format!("Barang {n:02}"))
                    && has(&format!("ujung{n:02}"))
                    && has(&format!("varian {n:02}"))
            })
            .map(|(index, _)| index)
            .collect();
        assert_eq!(holding.len(), 1, "row {n} whole on one page: {holding:?}");
    }
    let heading = format!("{PICKS_HEADING} (continued)");
    for page in &pages[1..] {
        assert_eq!(count(page, &heading), 1);
        assert_eq!(count(page, "Variant"), 1);
    }
}

#[test]
fn units_are_grouped_by_thousands() {
    assert_eq!(grouped(7), "7");
    assert_eq!(grouped(1234), "1,234");
    assert_eq!(grouped(-1_234_567), "-1,234,567");
}
