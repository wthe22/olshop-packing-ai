use std::collections::BTreeMap;

use jiff::civil::date;
use packing_engine::accounts::Account;
use packing_engine::ids::{CourierCode, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::names::NameSeparators;
use packing_engine::record::{
    BatchSaved, FindingKind, LeftOutPages, OutputFile, PageReason, SavedFinding, of_account,
};
use packing_engine::workflows::Courier;
use pdfium_render::prelude::*;
use testkit::{TempDir, batch, vendor_dir};

use super::content::{ContentRow, Counts, GroupSection, ItemLine, counts, group_sections, picks};
use super::{SummaryFacts, summary_view, write_view};
use crate::section::{Row, Section};
use crate::summary_view::{Part, Pick, RuleGroup, SummaryView};

/// The test batch's rule has no label order, as one saved before v0.10: the legacy order, in words.
const LEGACY: &str = "Orders of the same content High to low, then by Order content A to Z";

/// Toko Alfa and Toko Beta, each listing its own shop.
/// The shops of no input: the summary names none.
static NO_SHOPS: BTreeMap<PdfId, Vec<String>> = BTreeMap::new();

fn accounts() -> Vec<Account> {
    ["Toko Alfa", "Toko Beta"]
        .map(|name| Account {
            name: name.into(),
            shops: vec![name.into()],
        })
        .into()
}

/// The facts pages of `record`, a part of `whole`, with [`accounts`].
fn facts(record: &BatchSaved, whole: &BatchSaved, app: &str, couriers: &[Courier]) -> Vec<Section> {
    let accounts = accounts();
    let of = SummaryFacts {
        date: date(2026, 10, 7),
        record: whole,
        account: None,
        app,
        names: testkit::names(couriers),
        accounts: &accounts,
        input_shops: &NO_SHOPS,
    };
    super::content::facts(record, whole, &of)
        .iter()
        .map(printed)
        .collect()
}

/// A facts part as the PDF prints it.
pub(crate) fn printed(part: &Part) -> Section {
    match part {
        Part::Facts(section) | Part::Counts(section) => section.clone(),
        Part::Rule {
            heading, groups, ..
        } => Section {
            heading: heading.clone(),
            right: None,
            rows: super::content::rule_rows(groups),
        },
        Part::Days { heading, rows } => crate::range_summary::days_section(heading, rows),
        Part::Inputs { heading, batches } => Section {
            heading: heading.clone(),
            right: None,
            rows: batches
                .iter()
                .flat_map(|inputs| {
                    super::content::input_head(inputs)
                        .into_iter()
                        .chain(super::content::input_rows(inputs))
                })
                .collect(),
        },
        Part::Contents { .. } | Part::Picks { .. } => panic!("not a facts part"),
    }
}

fn output(file: &str, group: Option<&str>) -> OutputFile {
    OutputFile {
        file: file.to_string(),
        group: group.map(str::to_string),
    }
}

/// The made-up batch: two orders of one content in group A, one in group Z, a repeat left out.
fn record() -> BatchSaved {
    batch(
        1,
        vec![
            output("1-A Sepatu x2.pdf", Some("A")),
            output("1-Z Lainnya x1.pdf", Some("Z")),
        ],
    )
}

fn couriers() -> Vec<Courier> {
    vec![Courier {
        code: CourierCode::new("jnt-express"),
        name: "J&T Express".into(),
    }]
}

#[test]
fn the_counts_and_the_picks_come_from_the_record() {
    let record = record();
    assert_eq!(
        counts(&record),
        Counts {
            orders: 3,
            labels: 3,
            units: 4,
            groups: 2
        }
    );
    assert_eq!(
        picks([&record], &NameSeparators::default()),
        vec![
            Pick {
                units: 2,
                name: "Sepatu Standar Samping Motor".into(),
                variant: "honda".into(),
                sku: Some("SELL-SEP-01".into()),
            },
            Pick {
                units: 2,
                name: "Spion Beat".into(),
                variant: "".into(),
                sku: None,
            },
        ]
    );
}

#[test]
fn each_group_lists_its_order_contents_in_printing_order() {
    assert_eq!(
        group_sections(&record(), &NameSeparators::default()),
        vec![
            GroupSection {
                code: "A".to_string(),
                name: "Sepatu".to_string(),
                labels: 2,
                units: 2,
                label_order: LEGACY.to_string(),
                contents: vec![ContentRow {
                    number: "A-1".to_string(),
                    items: vec![ItemLine::new(
                        "Sepatu Standar Samping Motor",
                        "honda",
                        Some("SELL-SEP-01"),
                        1
                    )],
                    labels: 2,
                }],
            },
            GroupSection {
                code: "Z".to_string(),
                name: "Lainnya".to_string(),
                labels: 1,
                units: 2,
                label_order: LEGACY.to_string(),
                contents: vec![ContentRow {
                    number: "Z-1".to_string(),
                    items: vec![ItemLine::new("Spion Beat", "", None, 2)],
                    labels: 1,
                }],
            },
        ]
    );
}

/// A group's own label order, else the rule's; the rest group and a group the rule no longer names
/// take the rule's.
#[test]
fn each_group_says_its_own_label_order_or_the_rules() {
    let mut record = record();
    let rule = &mut record.sort_rule;
    rule.label_order = Some(LabelOrder::parse(&["ship_by asc"]).unwrap());
    rule.label_groups[0].label_order =
        Some(LabelOrder::parse(&["total_quantity desc", "name asc"]).unwrap());
    record
        .outputs
        .push(output("1-? Uncategorised x0.pdf", Some("?")));
    let said: Vec<(String, String)> = group_sections(&record, &NameSeparators::default())
        .into_iter()
        .map(|group| (group.code, group.label_order))
        .collect();
    assert_eq!(
        said,
        [
            (
                "A".to_string(),
                "Total quantity High to low, then by Product name A to Z".to_string()
            ),
            ("Z".to_string(), "Ship by Earliest first".to_string()),
            ("?".to_string(), "Ship by Earliest first".to_string()),
        ]
    );
}

#[test]
fn a_content_the_label_order_split_is_a_row_for_each_run() {
    let mut record = record();
    for order in &mut record.orders {
        order.group = "A".to_string();
    }
    record.orders.swap(1, 2);
    let numbered: Vec<(String, usize)> = group_sections(&record, &NameSeparators::default())[0]
        .contents
        .iter()
        .map(|row| (row.number.clone(), row.labels))
        .collect();
    assert_eq!(
        numbered,
        [
            ("A-1".to_string(), 1),
            ("A-2".to_string(), 1),
            ("A-3".to_string(), 1)
        ]
    );
}

#[test]
fn the_facts_page_says_what_the_batch_is() {
    let section = |heading: &str, rows: Vec<Row>| Section {
        heading: heading.to_string(),
        right: None,
        rows,
    };
    let mut record = record();
    record.orders[2].courier = None;
    record.orders[2].shop = Some("Toko Beta".into());
    assert_eq!(
        facts(&record, &record, "0.3.3", &couriers()),
        vec![
            section(
                "Accounts",
                vec![
                    Row::new("Toko Alfa")
                        .count(0, 2, "order", "orders")
                        .count(1, 2, "unit", "units"),
                    Row::new("Toko Beta")
                        .count(0, 1, "order", "orders")
                        .count(1, 2, "unit", "units"),
                ]
            ),
            section(
                "Couriers",
                vec![
                    Row::new("J&T Express").count(0, 2, "label", "labels"),
                    Row::new("Unknown").count(0, 1, "label", "labels"),
                ]
            ),
            section("Warnings", vec![Row::new("1 warning under Inputs")]),
            section(
                "Inputs",
                vec![
                    Row::new("labels_1.pdf")
                        .count(0, 4, "page", "pages")
                        .tail("aaaaaaaaaaaa")
                        .note("3 orders · 0 combined · 1 page left out · 1 warning")
                        .note("Warning: Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that order's slip when packing."),
                    Row::new("4 pages read = 3 written + 1 left out (1 repeat)")
                        .bold(),
                ]
            ),
            section(
                "Sort rule · default",
                vec![
                    Row::new("Sepatu · items.any(name.contains(\"sepatu\"))").key("A"),
                    Row::new("Lainnya · every order left").key("Z"),
                ]
            ),
            section(
                "Versions",
                vec![Row::new(
                    "schema 1.0 · Packing v0.3.3 · PDFium chromium/7881"
                )]
            ),
        ]
    );
}

#[test]
fn an_input_names_the_shops_of_its_orders_beside_its_file() {
    // Each shop's spaces do not break, so a name never splits over two lines.
    let record = record();
    let (accounts, couriers) = (accounts(), couriers());
    let shops = BTreeMap::from([(
        record.inputs[0].pdf,
        vec!["Toko Alfa".to_string(), "Toko Beta".to_string()],
    )]);
    let view = super::summary_view(&SummaryFacts {
        date: date(2026, 10, 7),
        record: &record,
        account: None,
        app: "0.3.3",
        names: testkit::names(&couriers),
        accounts: &accounts,
        input_shops: &shops,
    });
    let Some(Part::Inputs { batches, .. }) = view
        .parts
        .iter()
        .find(|part| matches!(part, Part::Inputs { .. }))
    else {
        panic!("the summary has its inputs");
    };
    assert_eq!(batches[0].files[0].shops, ["Toko Alfa", "Toko Beta"]);
    let rows = super::content::input_rows(&batches[0]);
    assert_eq!(
        rows[0],
        Row::new("labels_1.pdf · Toko\u{a0}Alfa, Toko\u{a0}Beta")
            .count(0, 4, "page", "pages")
            .tail("aaaaaaaaaaaa")
            .note("3 orders · 0 combined · 1 page left out · 1 warning")
            .note("Warning: Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that order's slip when packing.")
    );
}

#[test]
fn an_input_counts_its_orders_and_pages_left_out_and_lists_what_names_it() {
    let mut record = record();
    record.left_out_pages.push(LeftOutPages {
        pdf: PdfId::new(1),
        page_start: 5,
        page_end: 6,
        reason: PageReason::NotALabel,
    });
    let finding = |kind: &str, pdf: Option<PdfId>, text: &str| SavedFinding {
        kind: FindingKind::new(kind),
        pdf,
        page: None,
        order_id: None,
        group: None,
        answer: None,
        text: text.into(),
    };
    record.warnings.push(finding(
        "unknown_courier",
        None,
        "Courier unknown for JY0000000009.",
    ));
    record.errors.push(finding(
        "doubled",
        Some(PdfId::new(1)),
        "A page is in two copies.",
    ));
    record.errors.push(finding(
        "missing",
        None,
        "Order JY0000000008 is in no group PDF.",
    ));
    let inputs = super::content::batch_inputs(&record, None, &NO_SHOPS);
    let file = &inputs.files[0];
    assert_eq!(
        (file.orders, file.left_out),
        (3, 3),
        "the repeat's page and the two not read"
    );
    assert_eq!(
        file.warnings,
        [
            "Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that order's slip when packing."
        ]
    );
    assert_eq!(file.errors, ["A page is in two copies."]);
    assert_eq!(
        super::content::input_rows(&inputs)[0].notes,
        [
            "3 orders · 0 combined · 3 pages left out · 1 error · 1 warning",
            "Error: A page is in two copies.",
            "Warning: Slip total differs for JY0000000002: printed 1, lines add up to 2. Check that order's slip when packing.",
        ]
    );
    let warnings = facts(&record, &record, "0.3.3", &couriers())
        .into_iter()
        .find(|section| section.heading == "Warnings")
        .expect("the batch's warnings");
    assert_eq!(
        warnings.rows,
        [
            Row::new("Error: Order JY0000000008 is in no group PDF."),
            Row::new("Courier unknown for JY0000000009."),
            Row::new("1 error under Inputs"),
            Row::new("1 warning under Inputs"),
        ],
        "an error or a warning naming no input stays here; one naming an input stands under it"
    );
}

#[test]
fn a_file_with_many_findings_goes_on_over_the_page_under_its_name_again() {
    let mut record = record();
    for n in 100..160 {
        record.warnings.push(SavedFinding {
            kind: FindingKind::new("qty_total_differs"),
            pdf: Some(PdfId::new(1)),
            page: Some(1),
            order_id: None,
            group: None,
            answer: None,
            text: format!("Slip total differs for JY0000000{n}: printed 3, lines add up to 2."),
        });
    }
    let name = record.inputs[0].filename.clone();
    written("summary-long-file", &record, |pdfium, path| {
        let doc = pdfium.load_pdf_from_file(path, None).expect("open it");
        let texts: Vec<String> = doc
            .pages()
            .iter()
            .map(|page| page.text().expect("the page's text").all())
            .collect();
        assert!(
            texts[0].contains(&name) && texts[0].contains("JY0000000100"),
            "the file starts on the facts' page: {}",
            texts[0]
        );
        let last = texts
            .iter()
            .position(|text| text.contains("JY0000000159"))
            .expect("the last warning");
        assert!(
            last > 0
                && texts[last].contains("Inputs (continued)")
                && texts[last].contains(&format!("{name} (continued)")),
            "it goes on under the file's name: {}",
            texts[last]
        );
    });
}

#[test]
fn an_accounts_summary_has_its_own_couriers_and_the_batchs_inputs_but_no_accounts() {
    let mut record = record();
    record.orders[2].shop = Some("Toko Beta".into());
    let mine = of_account(&record, "Toko Beta", &accounts());
    let sections = facts(&mine, &record, "0.3.3", &couriers());
    let headings: Vec<&str> = sections.iter().map(|s| s.heading.as_str()).collect();
    assert_eq!(
        headings,
        [
            "Couriers",
            "Warnings",
            "Inputs",
            "Sort rule · default",
            "Versions"
        ]
    );
    assert_eq!(
        sections[0].rows,
        [Row::new("J&T Express").count(0, 1, "label", "labels")]
    );
    assert_eq!(
        sections[2].rows,
        facts(&record, &record, "0.3.3", &[])[3].rows
    );
}

#[test]
fn a_courier_the_rules_no_longer_name_shows_its_code() {
    let record = record();
    let rows = &facts(&record, &record, "0.3.3", &[])[1].rows;
    assert_eq!(
        rows,
        &[Row::new("jnt-express").count(0, 3, "label", "labels")]
    );
}

/// The summary of `record`, written with the vendored PDFium; `None` (the test skips) without it.
#[test]
fn the_sort_rule_says_its_label_order_and_each_groups_own() {
    let mut record = record();
    let rule = &mut record.sort_rule;
    rule.label_order = Some(LabelOrder::parse(&["ship_by asc"]).unwrap());
    rule.label_groups[0].label_order =
        Some(LabelOrder::parse(&["total_quantity desc", "name asc"]).unwrap());
    let of = SummaryFacts {
        date: date(2026, 10, 7),
        record: &record,
        account: None,
        app: "0.3.3",
        names: testkit::names(&[]),
        accounts: &[],
        input_shops: &NO_SHOPS,
    };
    let parts = super::content::facts(&record, &record, &of);
    let Some(Part::Rule {
        heading,
        label_order,
        groups,
    }) = parts.iter().find(|part| matches!(part, Part::Rule { .. }))
    else {
        panic!("the facts have the sort rule");
    };
    assert_eq!(heading, "Sort rule · default");
    assert_eq!(label_order, "Labels: Ship by Earliest first");
    assert_eq!(
        groups[0],
        RuleGroup {
            code: "A".to_string(),
            name: "Sepatu".to_string(),
            filter: Some("items.any(name.contains(\"sepatu\"))".to_string()),
            label_order: Some(
                "Total quantity High to low, then by Product name A to Z".to_string()
            ),
        }
    );
    assert_eq!(
        (
            groups[1].filter.as_deref(),
            groups[1].label_order.as_deref()
        ),
        (None, None)
    );
    assert_eq!(
        printed(&parts[parts.len() - 2]).rows,
        [
            Row::new(
                "Sepatu · items.any(name.contains(\"sepatu\")) · Labels: Total quantity High to low, then by Product name A to Z"
            )
            .key("A"),
            Row::new("Lainnya · every order left").key("Z"),
        ]
    );
}

fn written(tag: &str, record: &BatchSaved, check: impl FnOnce(&Pdfium, &std::path::Path)) {
    let vendor = vendor_dir();
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new(tag);
    let path = dir.path().join("1 Summary.pdf");
    let couriers = couriers();
    let view = summary_view(&SummaryFacts {
        date: date(2026, 10, 7),
        record,
        account: None,
        app: "0.3.3",
        names: testkit::names(&couriers),
        accounts: &accounts(),
        input_shops: &NO_SHOPS,
    });
    write_view(&pdfium, &path, &view, "09:12").expect("write the summary");
    check(&pdfium, &path);
}

#[test]
fn the_facts_then_the_groups_then_the_picks_each_from_a_new_page() {
    written("summary-pages", &record(), |pdfium, path| {
        let doc = pdfium.load_pdf_from_file(path, None).expect("open it");
        let texts: Vec<String> = doc
            .pages()
            .iter()
            .map(|page| page.text().expect("the page's text").all())
            .collect();
        assert_eq!(texts.len(), 3);
        assert!(
            texts[0].contains("pages read") && texts[0].contains("J&T Express"),
            "{}",
            texts[0]
        );
        assert!(
            texts[0].contains(&format!("Labels: {LEGACY}")),
            "the rule's order under its bar: {}",
            texts[0]
        );
        assert!(
            texts[1].contains("Z-1") && !texts[1].contains("pages read"),
            "{}",
            texts[1]
        );
        assert_eq!(
            texts[1].matches(&format!("Labels: {LEGACY}")).count(),
            2,
            "a line under each group's bar: {}",
            texts[1]
        );
        assert!(texts[2].contains("Pick summary"), "{}", texts[2]);
    });
}

/// The same item text drawn twice keeps the space before its `×`: measuring a text a second time
/// once read the origins of PDFium's merged copy and drew the `×` over the space.
#[test]
fn the_same_item_drawn_twice_is_drawn_alike() {
    let mut record = record();
    record.orders[2].content = 0;
    written("summary-same-item", &record, |pdfium, path| {
        let doc = pdfium.load_pdf_from_file(path, None).expect("open it");
        let page = doc.pages().get(1).expect("the group page");
        let times: Vec<f32> = page
            .objects()
            .iter()
            .filter(|object| {
                object
                    .as_text_object()
                    .is_some_and(|text| text.text() == "×")
            })
            .map(|object| object.bounds().expect("its box").left().value)
            .collect();
        assert_eq!(times.len(), 2, "one × per group");
        assert!(
            (times[0] - times[1]).abs() < 0.01,
            "the × of A-1 at {} pt, of Z-1 at {} pt",
            times[0],
            times[1]
        );
    });
}

#[test]
fn the_parts_are_the_facts_then_each_group_then_the_picks() {
    let record = record();
    let accounts = accounts();
    let couriers = couriers();
    let view = super::summary_view(&SummaryFacts {
        date: date(2026, 10, 7),
        record: &record,
        account: None,
        app: "0.3.3",
        names: testkit::names(&couriers),
        accounts: &accounts,
        input_shops: &NO_SHOPS,
    });
    assert_eq!(view.title, "Summary · All accounts · 2026-10-07 · batch 1");
    assert_eq!(view.counts, "3 orders · 4 units · 2 groups");
    let heads: Vec<&str> = view
        .parts
        .iter()
        .map(|part| match part {
            Part::Facts(section) | Part::Counts(section) => section.heading.as_str(),
            Part::Rule { heading, .. }
            | Part::Days { heading, .. }
            | Part::Inputs { heading, .. }
            | Part::Contents { heading, .. }
            | Part::Picks { heading, .. } => heading.as_str(),
        })
        .collect();
    assert_eq!(
        heads[heads.len() - 3..],
        [
            "A  Sepatu",
            "Z  Lainnya",
            "Pick summary (units to take from stock)"
        ]
    );
    assert!(matches!(&view.parts[0], Part::Counts(section) if section.heading == "Accounts"));
    let Part::Contents { label_order, .. } = &view.parts[heads.len() - 3] else {
        panic!("a group");
    };
    assert_eq!(label_order.clone(), Some(format!("Labels: {LEGACY}")));
    let Some(Part::Picks { rows, .. }) = view.parts.last() else {
        panic!("the picks come last");
    };
    assert_eq!(
        rows[1],
        Pick {
            units: 2,
            name: "Spion Beat".to_string(),
            variant: String::new(),
            sku: None,
        }
    );
}

/// A long group code keeps its distance from its text: a section's keys take the room of its
/// widest, its texts in line right of them, and a group's content numbers likewise.
#[test]
fn a_long_group_code_does_not_run_into_its_text() {
    let vendor = vendor_dir();
    let _guard = testkit::pdfium_lock();
    let pdfium = crate::bind(&vendor).expect("bind pdfium");
    let dir = TempDir::new("summary-long-code");
    let path = dir.path().join("1 Summary.pdf");
    let group = |code: &str, name: &str| RuleGroup {
        code: code.to_string(),
        name: name.to_string(),
        filter: None,
        label_order: None,
    };
    let view = SummaryView {
        title: "Summary".to_string(),
        counts: "3 orders".to_string(),
        totals: Default::default(),
        parts: vec![
            Part::Rule {
                heading: "Sort rule · harian".to_string(),
                label_order: "Labels: Read order".to_string(),
                groups: vec![group("A", "Sepatu"), group("PAGI-SEKALI", "Pagi")],
            },
            Part::Contents {
                heading: "PAGI-SEKALI  Pagi".to_string(),
                right: "3 labels".to_string(),
                label_order: None,
                rows: vec![ContentRow {
                    number: "PAGI-SEKALI-12".to_string(),
                    items: vec![ItemLine::new("Spion Beat", "", None, 1)],
                    labels: 3,
                }],
            },
        ],
        shares: false,
    };
    super::write_view(&pdfium, &path, &view, "09:12").expect("write the summary");
    let doc = pdfium.load_pdf_from_file(&path, None).expect("open it");
    // Each text of a page with its left and right ends, in points.
    let boxes = |page: i32| -> Vec<(String, f32, f32)> {
        let page = doc.pages().get(page).expect("the page");
        page.objects()
            .iter()
            .filter_map(|object| {
                let text = object.as_text_object()?.text().trim().to_string();
                let bounds = object.bounds().expect("its box");
                Some((text, bounds.left().value, bounds.right().value))
            })
            .collect()
    };
    let at = |boxes: &[(String, f32, f32)], start: &str| {
        boxes
            .iter()
            .find(|(text, ..)| text.starts_with(start))
            .cloned()
            .unwrap_or_else(|| panic!("{start}: {boxes:?}"))
    };
    let facts = boxes(0);
    let code = at(&facts, "PAGI-SEKALI");
    let name = at(&facts, "Pagi ·");
    assert!(name.1 - code.2 > 5.0, "{code:?} then {name:?}");
    let other = at(&facts, "Sepatu ·");
    // In line within a letter's side bearing.
    assert!(
        (other.1 - name.1).abs() < 1.0,
        "{other:?} and {name:?} in line"
    );
    let contents = boxes(1);
    let number = at(&contents, "PAGI-SEKALI-12");
    let item = at(&contents, "Spion Beat");
    assert!(item.1 - number.2 > 5.0, "{number:?} then {item:?}");
}

/// A batch of the day summary stays whole on its page only when it is short; one made long by its
/// findings keeps only its line and what its first file keeps, so it breaks rather than leaving a
/// page half empty.
#[test]
fn a_short_batch_keeps_whole_a_long_one_its_line_and_first_file() {
    let short = super::batch_keep(&[2, 2, 2]);
    assert_eq!(short, super::row_keep(1) + 3.0 * super::row_keep(2));
    let long = super::batch_keep(&[33, 2]);
    assert_eq!(long, super::row_keep(1) + super::row_keep(2));
}
