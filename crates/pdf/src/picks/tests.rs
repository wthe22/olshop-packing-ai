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

/// One table: the heads over their columns, an item's name once over its variations, every
/// variation in one column, an item's pick of no variation beside its others saying so, and none
/// said for an item of one pick.
#[test]
fn an_items_name_heads_its_variations_in_one_column() {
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
    assert_eq!(count(page, "Sepatu Standar Samping Motor"), 1);
    assert_eq!(
        count(page, "No variant"),
        1,
        "only beside the item's others"
    );
    let lefts: Vec<f32> = ["Variant", "No variant", "suzuki", "yamaha", "hitam"]
        .iter()
        .map(|text| {
            page.iter()
                .find(|drawn| drawn.text == *text)
                .expect(text)
                .left
        })
        .collect();
    for left in &lefts {
        assert!((left - lefts[0]).abs() < 1.0, "one column: {lefts:?}");
    }
}

/// An item that does not fit at the foot of a page starts the next page whole, under the bar
/// again and the heads.
#[test]
fn an_item_that_does_not_fit_starts_on_the_next_page() {
    let mut picks: Vec<Pick> = (1..=35)
        .map(|n| pick(n, &format!("Barang {n:02}"), "hitam"))
        .collect();
    picks.extend(["biru", "merah", "putih"].map(|variant| pick(2, "Spion Beat", variant)));
    let Some(pages) = written("picks-next-page", picks) else {
        return;
    };
    assert_eq!(pages.len(), 2);
    assert_eq!(count(&pages[0], "Barang 35"), 1);
    for text in ["Spion Beat", "biru", "merah", "putih"] {
        assert_eq!(count(&pages[0], text), 0, "{text} on page 1");
        assert_eq!(count(&pages[1], text), 1, "{text} on page 2");
    }
    let heading = format!("{PICKS_HEADING} (continued)");
    assert_eq!(count(&pages[1], &heading), 1);
    assert_eq!(count(&pages[1], "Variant"), 1);
}

/// An item taller than a page breaks between its variations, its name again over the rest.
#[test]
fn an_item_taller_than_a_page_breaks_between_its_variations() {
    let picks: Vec<Pick> = (1..=60)
        .map(|n| pick(n, "Spion Beat", &format!("varian {n:02}")))
        .collect();
    let Some(pages) = written("picks-tall-item", picks) else {
        return;
    };
    assert_eq!(pages.len(), 2);
    let variants: Vec<usize> = pages
        .iter()
        .map(|page| {
            page.iter()
                .filter(|drawn| drawn.text.starts_with("varian"))
                .count()
        })
        .collect();
    assert_eq!(variants.iter().sum::<usize>(), 60, "{variants:?}");
    assert!(variants[0] > 40, "the first page full: {variants:?}");
    for page in &pages {
        assert_eq!(count(page, "Spion Beat"), 1);
    }
}

#[test]
fn units_are_grouped_by_thousands() {
    assert_eq!(grouped(7), "7");
    assert_eq!(grouped(1234), "1,234");
    assert_eq!(grouped(-1_234_567), "-1,234,567");
}
