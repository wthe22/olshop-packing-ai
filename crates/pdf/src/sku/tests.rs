use pdfium_render::prelude::*;
use testkit::{TempDir, vendor_dir};

use crate::summary_pdf::content::{ContentRow, ItemLine};
use crate::summary_pdf::write_view;
use crate::summary_view::{PICKS_HEADING, Part, Pick, SummaryView, Totals};

/// A text the page draws, with the box around it in points: `left`, `right`, `bottom`.
#[derive(Debug)]
struct Drawn {
    text: String,
    left: f32,
    right: f32,
    bottom: f32,
}

/// The texts of the one page `part` is written on, with or without shares; none without PDFium.
fn written(tag: &str, part: Part, shares: bool) -> Option<Vec<Drawn>> {
    let Some(vendor) = vendor_dir() else {
        eprintln!("skipped: run tools/get-pdfium.sh");
        return None;
    };
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new(tag);
    let path = dir.path().join("sku.pdf");
    let view = SummaryView {
        title: "Summary".into(),
        counts: "3 orders".into(),
        totals: Totals::default(),
        parts: vec![part],
        shares,
    };
    write_view(&pdfium, &path, &view, "09:12").expect("write the summary");
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    assert_eq!(doc.pages().len(), 1);
    let page = doc.pages().get(0).expect("its page");
    Some(texts(&page))
}

fn texts(page: &PdfPage<'_>) -> Vec<Drawn> {
    page.objects()
        .iter()
        .filter_map(|object| {
            let text = object.as_text_object()?.text().trim().to_string();
            let bounds = object.bounds().ok()?;
            Some(Drawn {
                text,
                left: bounds.left().value,
                right: bounds.right().value,
                bottom: bounds.bottom().value,
            })
        })
        .collect()
}

fn at<'d>(page: &'d [Drawn], start: &str) -> &'d Drawn {
    page.iter()
        .find(|drawn| drawn.text.starts_with(start))
        .unwrap_or_else(|| panic!("{start}: {page:?}"))
}

fn pick(name: &str, variant: &str, sku: Option<&str>) -> Pick {
    Pick {
        units: 3,
        name: name.into(),
        variant: variant.into(),
        sku: sku.map(str::to_string),
    }
}

fn contents(items: Vec<ItemLine>) -> Part {
    Part::Contents {
        heading: "A  Sepatu".into(),
        right: "7 orders · 7 units".into(),
        label_order: None,
        rows: vec![
            ContentRow {
                number: "A-1".into(),
                items,
                orders: 5,
            },
            ContentRow {
                number: "A-2".into(),
                items: Vec::new(),
                orders: 2,
            },
        ],
    }
}

/// The pick list's SKUs stand under their head, right of the variations; an item without one has
/// nothing there.
#[test]
fn the_pick_list_has_a_column_of_skus() {
    let rows = vec![
        pick(
            "Spion Beat",
            "Polos Pendek, Honda",
            Some("SELL-SPI-0123456789-HH"),
        ),
        pick("Tas Motor", "hitam", Some("SELL-TAS-01")),
        pick("Jok Kulit", "", None),
    ];
    let part = Part::Picks {
        heading: PICKS_HEADING.into(),
        rows,
    };
    let Some(page) = written("sku-picks", part, false) else {
        return;
    };
    let head = at(&page, "SKU");
    for sku in ["SELL-SPI-0123456789-HH", "SELL-TAS-01"] {
        let drawn = at(&page, sku);
        assert_eq!(drawn.text, sku, "on one line");
        assert!(
            (drawn.left - head.left).abs() < 1.0,
            "{drawn:?} under {head:?}"
        );
    }
    assert!(
        at(&page, "Polos").right < head.left,
        "clear of the variation"
    );
    let skus = page.iter().filter(|drawn| drawn.text.starts_with("SELL-"));
    assert_eq!(skus.count(), 2);
}

/// An order content's SKUs stand beside their items' first lines, left of the orders and of their
/// share; one too long for its column goes on under itself, and an order content with no packing
/// list says so.
#[test]
fn an_order_content_has_its_items_skus_beside_them() {
    for shares in [false, true] {
        let long = "SELL-0123456789-0123456789-ABCDEF";
        let items = vec![
            ItemLine::new("Spion Beat", "honda", Some(long), 1),
            ItemLine::new("Tas Motor", "", Some("SELL-TAS-01"), 2),
        ];
        let Some(page) = written("sku-contents", contents(items), shares) else {
            return;
        };
        let (first, second) = (at(&page, &long[..22]), at(&page, &long[22..]));
        assert_eq!(
            (&first.text[..], &second.text[..]),
            (&long[..22], &long[22..])
        );
        assert!(second.bottom < first.bottom, "the rest under it");
        let below = at(&page, "SELL-TAS-01");
        assert!(
            below.bottom < second.bottom,
            "the next item under both lines"
        );
        assert!((below.bottom - at(&page, "Tas Motor").bottom).abs() < 2.0);
        let orders = at(&page, if shares { "71.4%" } else { "5" });
        assert!(first.right < orders.left, "{first:?} left of {orders:?}");
        assert!(at(&page, "No packing list").bottom < below.bottom);
    }
}
