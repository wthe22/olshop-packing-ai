//! Pages → copies (02-read.md step 5, duplicates.md): the label-part rule, a copy's values and
//! the clue that named its courier, the pages left out and the values the owner gives.

use packing_engine::copies::{
    DisabledFit, Given, LeftOutPage, PageAt, PageLeftOut, courier_doubt, disabled_fits,
    page_fingerprint, page_list, read_copies,
};
use packing_engine::ids::{CourierCode, OrderId, TrackingId};
use packing_engine::record::CourierClueKind;
use packing_engine::text::PageText;
use packing_engine::workflows::{BUNDLED_CONFIG, BUNDLED_PARSER, Workflows, load_bundled};
use testkit::pages::{continuation, label, packing_list, page, pages, run, slip};

const JNT_LOGO: &str = "39b9b7b9f61d0e7f";
const SICEPAT_LOGO: &str = "cf33ed60daa291b1";
const CARGO_SHAPE: &str = "753ccbd14749befa";
const ANTERAJA_LOGO: &str = "556e376839c5805d";
const JNE_LOGO: &str = "84bbaa262c855a7e";
/// The `REGULAR SERVICE` badge of the regular SPX layout.
const SPX_REGULAR_BADGE: &str = "c622a9c866f1abf4";
const SPX_THIRD_WORDMARK: &str = "bcd088663588a246";
/// The `Shopee` wordmark: not a courier.
const SHOPEE_WORDMARK: &str = "07fea99cbec66ae7";
/// The `tokopedia | Shop` strip: not a courier.
const TOKOPEDIA_STRIP: &str = "6c1340227db55be4";
/// The `TikTok Shop` strip an instant label carries: not a courier.
const TIKTOK_STRIP: &str = "f2cf7019646c955b";

fn workflows() -> Workflows {
    load_bundled()
}

#[test]
fn a_label_page_starts_a_copy_and_a_page_without_a_label_part_continues_it() {
    let input = vec![
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, None)),
            &[(JNT_LOGO, None)],
        ),
        page(continuation("1", "Spion", 2, Some(3)), &[]),
        page(
            label("2", Some("000000000002"), &[], slip("Jok", 1, Some(1))),
            &[(SICEPAT_LOGO, None)],
        ),
    ];
    let read = read_copies(pages(vec![input]), &workflows(), &Given::default());
    assert_eq!(read.pages, 3);
    let copies = &read.copies;
    assert_eq!(copies.len(), 2);
    assert_eq!(copies[0].order_id, OrderId::new("580000000000000001"));
    assert_eq!((copies[0].page_start, copies[0].page_end), (1, 2));
    let names: Vec<&str> = copies[0].lines.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(
        names,
        ["Sepatu", "Spion"],
        "the lines of every page, in page order"
    );
    assert_eq!(
        copies[0].total_quantity,
        Some(3),
        "the total of its last slip that prints one"
    );
    assert_eq!(copies[0].total_differs(), None);
    assert_eq!(copies[0].fingerprints.len(), 2);
    assert_eq!(copies[0].ship_by_date.unwrap().to_string(), "2026-10-07");
    assert_eq!(copies[0].courier.as_ref().unwrap().as_str(), "jnt-express");
    assert_eq!(copies[1].courier.as_ref().unwrap().as_str(), "sicepat");
    assert_eq!((copies[1].page_start, copies[1].page_end), (3, 3));
    assert!(read.unseen_logos.is_empty());
}

#[test]
fn a_split_label_takes_its_slip_and_deadline_from_the_next_page() {
    let label_half = || {
        page(
            vec![
                run(5.8, 400.0, "580000000000000001"),
                run(5.8, 380.0, "JY0000000001"),
            ],
            &[(JNT_LOGO, None)],
        )
    };
    let slip_half = |tracking: &str| {
        let mut runs = vec![
            run(5.8, 410.0, "In transit by: 08/10/2026 23:59"),
            run(150.0, 410.0, &format!("Tracking number: {tracking}")),
        ];
        runs.extend(continuation("1", "Sepatu", 2, Some(2)));
        page(runs, &[])
    };
    let read = read_copies(
        pages(vec![vec![label_half(), slip_half("JY0000000001")]]),
        &workflows(),
        &Given::default(),
    );
    assert_eq!(read.copies.len(), 1, "the slip half is no second copy");
    let copy = &read.copies[0];
    assert_eq!((copy.page_start, copy.page_end), (1, 2));
    assert_eq!(copy.tracking_id.as_ref().unwrap().as_str(), "JY0000000001");
    assert_eq!((copy.lines.len(), copy.total_quantity), (1, Some(2)));
    assert_eq!(copy.ship_by_date.unwrap().to_string(), "2026-10-08");
    assert!(copy.split && !copy.slip_missing);

    let other = read_copies(
        pages(vec![vec![label_half(), slip_half("JY0000000009")]]),
        &workflows(),
        &Given::default(),
    );
    assert_eq!(
        other.copies.len(),
        2,
        "a page with another tracking ID starts its own copy"
    );
    assert!(other.copies[0].slip_missing && !other.copies[0].split);
}

#[test]
fn the_same_order_twice_is_two_copies_never_one_longer_order() {
    let one = || {
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, Some(1))),
            &[(JNT_LOGO, None)],
        )
    };
    let read = read_copies(
        pages(vec![vec![one(), one()], vec![one()]]),
        &workflows(),
        &Given::default(),
    );
    let places: Vec<(usize, u16)> = read
        .copies
        .iter()
        .map(|c| (c.input, c.page_start))
        .collect();
    assert_eq!(places, [(0, 1), (0, 2), (1, 1)]);
    assert_eq!(read.copies[0].fingerprints, read.copies[2].fingerprints);
}

/// The pages left out of a read, as (input, page, reason).
/// A page left out: its input, its page and why.
type PageOut = (usize, u16, PageLeftOut);

/// A case of pages left out: what it is, the pages of each input, and the pages left out.
type LeftOutCase = (&'static str, Vec<Vec<PageText>>, Vec<PageOut>);

fn left_out(read: &[LeftOutPage]) -> Vec<PageOut> {
    read.iter()
        .map(|left| (left.at.input, left.at.page, left.reason.clone()))
        .collect()
}

#[test]
fn a_label_for_two_orders_is_one_copy_with_both_ids_and_each_pages_own() {
    let id = |order: &str| OrderId::new(format!("58000000000000000{order}"));
    let both = ["580000000000000002", "580000000000000001"];
    let input = vec![
        page(
            label("1", Some("JY0000000001"), &both, slip("Sepatu", 1, None)),
            &[(JNT_LOGO, None)],
        ),
        page(continuation("2", "Spion", 1, None), &[]),
        page(continuation("1", "Jok", 1, Some(3)), &[]),
        page(continuation("4", "Kaos", 1, None), &[]),
    ];
    let read = read_copies(pages(vec![input]), &workflows(), &Given::default());
    assert_eq!(read.copies.len(), 1);
    let copy = &read.copies[0];
    assert_eq!(
        (&copy.order_id, &copy.other_ids.ids),
        (&id("1"), &vec![id("2")])
    );
    assert_eq!(
        (copy.page_start, copy.page_end, copy.lines.len()),
        (1, 3, 3)
    );
    assert_eq!(Vec::from_iter(copy.other_ids.pages.clone()), [(2, id("2"))]);
    assert_eq!(copy.tracking_id.as_ref().unwrap().as_str(), "JY0000000001");
    let other = PageLeftOut::OtherOrder {
        order_id: id("4"),
        after: id("1"),
    };
    assert_eq!(
        left_out(&read.left_out),
        [(0, 4, other)],
        "an order not on it"
    );

    // A later page may be the first to print another ID, beside one the label printed.
    let mut later = continuation("1", "Spion", 1, None);
    later.push(run(150.0, 90.0, "Order ID: 580000000000000003"));
    let input = vec![
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, None)),
            &[(JNT_LOGO, None)],
        ),
        page(later, &[]),
    ];
    let read = read_copies(pages(vec![input]), &workflows(), &Given::default());
    let copy = &read.copies[0];
    assert_eq!((copy.page_end, &copy.other_ids.ids), (2, &vec![id("3")]));
    assert!(copy.other_ids.pages.is_empty() && read.left_out.is_empty());
}

#[test]
fn a_page_that_cannot_be_placed_is_left_out_and_the_read_goes_on() {
    let good = || {
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, None)),
            &[],
        )
    };
    let other = PageLeftOut::OtherOrder {
        order_id: OrderId::new("580000000000000002"),
        after: OrderId::new("580000000000000001"),
    };
    let cases: Vec<LeftOutCase> = vec![
        (
            "a first page that continues nothing",
            vec![
                vec![good()],
                vec![page(continuation("1", "Sepatu", 1, None), &[])],
            ],
            vec![(1, 1, PageLeftOut::NotLabel)],
        ),
        (
            "a continuation of another order",
            vec![vec![
                good(),
                page(continuation("2", "Sepatu", 1, None), &[]),
            ]],
            vec![(0, 2, other.clone())],
        ),
        (
            "a page that names no order after one of another order: it is that order's",
            vec![vec![
                good(),
                page(continuation("2", "Sepatu", 1, None), &[]),
                page(slip("Spion", 1, None), &[]),
            ]],
            vec![(0, 2, other.clone()), (0, 3, other)],
        ),
        (
            "a packing list after a label of its own order",
            vec![vec![good(), page(packing_list("1", "Sepatu"), &[])]],
            vec![(0, 2, PageLeftOut::PackingList)],
        ),
        (
            "a label part without an Order ID, and the page that continues it",
            vec![vec![
                page(vec![run(5.8, 380.0, "JY0000000001")], &[]),
                page(slip("Sepatu", 1, None), &[]),
                good(),
            ]],
            vec![
                (0, 1, PageLeftOut::NoOrderId),
                (0, 2, PageLeftOut::NoOrderId),
            ],
        ),
    ];
    for (what, inputs, expected) in cases {
        let read = read_copies(pages(inputs), &workflows(), &Given::default());
        assert_eq!(left_out(&read.left_out), expected, "{what}");
        assert_eq!(read.copies.len(), 1, "{what}: the label is read");
        let copy = &read.copies[0];
        assert_eq!(
            copy.page_start, copy.page_end,
            "{what}: with no page of another"
        );
    }
}

#[test]
fn a_label_without_a_slip_is_read_with_no_lines() {
    let plain = |order: &str| page(label(order, Some("JY0000000001"), &[], Vec::new()), &[]);
    let read = read_copies(
        pages(vec![vec![plain("1"), plain("2")]]),
        &workflows(),
        &Given::default(),
    );
    assert!(read.left_out.is_empty());
    assert!(
        read.copies
            .iter()
            .all(|copy| copy.slip_missing && copy.lines.is_empty())
    );
}

#[test]
fn the_receivers_area_or_the_sender_makes_a_label_of_a_page_with_no_other_clue() {
    let runs = vec![
        run(5.8, 400.0, "580000000000000001"),
        run(5.8, 380.0, "AB0000000001"),
        run(5.8, 360.0, "Pengirim: Toko Alfa"),
    ];
    let read = read_copies(
        pages(vec![vec![page(runs, &[])]]),
        &workflows(),
        &Given::default(),
    );
    assert_eq!(read.copies.len(), 1, "a new courier's label is an order");
    assert!(read.copies[0].tracking_id.is_none() && read.copies[0].courier.is_none());
}

#[test]
fn a_value_given_fills_only_what_the_label_does_not_print() {
    let no_id = page(vec![run(5.8, 380.0, "JY0000000001")], &[(JNT_LOGO, None)]);
    let no_tracking = page(
        label("2", None, &[], slip("Sepatu", 1, None)),
        &[(JNT_LOGO, None)],
    );
    let read_both = page(
        label("3", Some("JY0000000003"), &[], slip("Sepatu", 1, None)),
        &[(JNT_LOGO, None)],
    );
    let at = |page: u16| PageAt { input: 0, page };
    let mut given = Given::default();
    given
        .order_ids
        .insert(at(1), OrderId::new("580000000000000099"));
    given
        .order_ids
        .insert(at(3), OrderId::new("580000000000000077"));
    given.tracking_ids.insert(at(2), TrackingId::new("JZ123"));
    given.tracking_ids.insert(at(3), TrackingId::new("JZ777"));
    let read = read_copies(
        pages(vec![vec![no_id, no_tracking, read_both]]),
        &workflows(),
        &given,
    );
    let found: Vec<(&str, Option<&str>, bool, bool)> = read
        .copies
        .iter()
        .map(|copy| {
            (
                copy.order_id.as_str(),
                copy.tracking_id.as_ref().map(|id| id.as_str()),
                copy.given.order_id,
                copy.given.tracking_id,
            )
        })
        .collect();
    assert_eq!(
        found,
        [
            ("580000000000000099", Some("JY0000000001"), true, false),
            ("580000000000000002", Some("JZ123"), false, true),
            ("580000000000000003", Some("JY0000000003"), false, false),
        ]
    );
    assert_eq!(
        read.copies[1].courier.as_ref().map(|c| c.as_str()),
        Some("jnt-express"),
        "a tracking ID typed by hand takes the logo's courier"
    );
}

#[test]
fn a_page_list_writes_a_run_of_three_or_more_as_its_ends() {
    assert_eq!(page_list(&[1, 2, 3, 7, 9, 10]), "1–3, 7, 9, 10");
    assert_eq!(page_list(&[4]), "4");
}

#[test]
fn the_courier_and_the_clue_that_named_it() {
    type Case = (
        &'static str,
        Option<&'static str>,
        Vec<(&'static str, Option<&'static str>)>,
        &'static [&'static str],
        Option<&'static str>,
        CourierClueKind,
        Option<&'static str>,
    );
    let cases: Vec<Case> = vec![
        (
            "logo and form agree",
            Some("JY0000000001"),
            vec![(JNT_LOGO, None)],
            &[],
            Some("jnt-express"),
            CourierClueKind::Logo,
            Some(JNT_LOGO),
        ),
        (
            "a form with a hyphen, beside a channel strip",
            Some("TSA-00000000001"),
            vec![(ANTERAJA_LOGO, None), (TOKOPEDIA_STRIP, None)],
            &[],
            Some("anteraja"),
            CourierClueKind::Logo,
            Some(ANTERAJA_LOGO),
        ),
        (
            "a JNE label, its tracking ID printed once",
            Some("TG0000001234"),
            vec![(JNE_LOGO, None), (TOKOPEDIA_STRIP, None)],
            &[],
            Some("jne"),
            CourierClueKind::Logo,
            Some(JNE_LOGO),
        ),
        (
            "the regular SPX layout's badge, beside the Shopee wordmark",
            Some("CM00000000001"),
            vec![(SPX_REGULAR_BADGE, None), (SHOPEE_WORDMARK, None)],
            &[],
            Some("spx"),
            CourierClueKind::Logo,
            Some(SPX_REGULAR_BADGE),
        ),
        (
            "the third export of the SPX wordmark",
            Some("SPXID00000000001A"),
            vec![(SPX_THIRD_WORDMARK, None)],
            &[],
            Some("spx"),
            CourierClueKind::Logo,
            Some(SPX_THIRD_WORDMARK),
        ),
        (
            "a masked logo by its shape",
            Some("570000000001"),
            vec![("aaaaaaaaaaaaaaaa", Some(CARGO_SHAPE))],
            &[],
            Some("jnt-cargo"),
            CourierClueKind::Shape,
            Some(CARGO_SHAPE),
        ),
        (
            "logo and form disagree",
            Some("JY0000000001"),
            vec![(SICEPAT_LOGO, None)],
            &[],
            None,
            CourierClueKind::None,
            None,
        ),
        (
            "two logos naming two couriers",
            Some("JY0000000001"),
            vec![(JNT_LOGO, None), (SICEPAT_LOGO, None)],
            &[],
            None,
            CourierClueKind::None,
            None,
        ),
        (
            "no image, printed text",
            Some("570000000001"),
            vec![],
            &["FastTrack"],
            Some("jnt-cargo"),
            CourierClueKind::Text,
            Some("FastTrack"),
        ),
        (
            "no image, a lettered form",
            Some("TKP0000000001"),
            vec![],
            &[],
            Some("idx"),
            CourierClueKind::Form,
            None,
        ),
        (
            "no image, a bare-number form",
            Some("000000000001"),
            vec![],
            &[],
            None,
            CourierClueKind::None,
            None,
        ),
        (
            "no tracking ID",
            None,
            vec![(JNT_LOGO, None)],
            &[],
            None,
            CourierClueKind::None,
            None,
        ),
    ];
    for (what, tracking, logos, extra, courier, kind, value) in cases {
        let one = page(label("1", tracking, extra, slip("Sepatu", 1, None)), &logos);
        let read = read_copies(pages(vec![vec![one]]), &workflows(), &Given::default());
        let copy = &read.copies[0];
        assert_eq!(copy.courier.as_ref().map(|c| c.as_str()), courier, "{what}");
        assert_eq!(copy.courier_clue.kind, kind, "{what}");
        assert_eq!(copy.courier_clue.value.as_deref(), value, "{what}");
        if courier.is_some() {
            assert!(
                copy.courier_clue.form.is_some(),
                "{what}: the form that agreed"
            );
        }
    }
}

#[test]
fn the_doubt_names_every_courier_the_logos_say_so_a_logo_answered_wrongly_shows() {
    let workflows = workflows();
    let doubt = |logos: &[(&str, Option<&str>)], id: &str| {
        courier_doubt(&workflows, &page(Vec::new(), logos), &TrackingId::new(id))
    };
    let codes = |codes: &[&str]| {
        codes
            .iter()
            .map(|code| CourierCode::new(*code))
            .collect::<Vec<_>>()
    };
    let two = doubt(
        &[
            (JNT_LOGO, None),
            (TOKOPEDIA_STRIP, None),
            (SICEPAT_LOGO, None),
        ],
        "000000000001",
    );
    assert_eq!(
        two.logos,
        codes(&["jnt-express", "sicepat"]),
        "in the order printed"
    );
    assert_eq!(two.forms, codes(&["sicepat"]));
    let one = doubt(
        &[
            (ANTERAJA_LOGO, None),
            (TOKOPEDIA_STRIP, None),
            (ANTERAJA_LOGO, None),
        ],
        "",
    );
    assert_eq!(
        one.logos,
        codes(&["anteraja"]),
        "each courier once, the strip none"
    );
    assert!(one.forms.is_empty());
}

#[test]
fn an_instant_label_is_named_by_its_caption_and_its_pickup_code_is_its_tracking_id() {
    let caption = Some("Kode Pengambilan");
    let cases = [
        (
            "GKS",
            TIKTOK_STRIP,
            Some("gojek"),
            CourierClueKind::Text,
            Some("GKS"),
        ),
        (
            "Sameday",
            TIKTOK_STRIP,
            Some("instant"),
            CourierClueKind::Caption,
            caption,
        ),
        (
            "XYZ",
            TIKTOK_STRIP,
            Some("instant"),
            CourierClueKind::Caption,
            caption,
        ),
        // An image no list knows is never asked about on a captioned label.
        (
            "GKS",
            "bbbbbbbbbbbbbbbb",
            Some("gojek"),
            CourierClueKind::Text,
            Some("GKS"),
        ),
        // A courier's own logo that names no courier with the caption: the courier question.
        ("Sameday", JNT_LOGO, None, CourierClueKind::None, None),
    ];
    for (word, image, courier, kind, value) in cases {
        // The code is printed in large type beside its caption; a Seller SKU of the same form
        // further down is not it.
        let mut runs = label("1", None, &["Kode Pengambilan"], slip("Sepatu", 1, Some(1)));
        runs.push(run(5.8, 115.0, "AB1234"));
        runs.push(run(146.3, 347.0, "WX1234"));
        runs.push(run(250.0, 405.0, word));
        let read = read_copies(
            pages(vec![vec![page(runs, &[(image, None)])]]),
            &workflows(),
            &Given::default(),
        );
        let copy = &read.copies[0];
        let what = format!("{word} {image}");
        assert_eq!(copy.courier.as_ref().map(|c| c.as_str()), courier, "{what}");
        assert_eq!(copy.courier_clue.kind, kind, "{what}");
        assert_eq!(copy.courier_clue.value.as_deref(), value, "{what}");
        assert_eq!(
            copy.tracking_id.as_ref().map(|t| t.as_str()),
            Some("WX1234"),
            "an instant label's pickup code is its tracking ID"
        );
        assert!(read.unseen_logos.is_empty(), "{what}: never asked about");
    }
}

#[test]
fn a_form_read_after_a_caption_is_never_read_elsewhere_on_the_page() {
    // A token of the pickup code's form on a page without the caption is no tracking ID.
    let runs = label("1", None, &["Ref AB1234"], slip("Sepatu", 1, Some(1)));
    let read = read_copies(
        pages(vec![vec![page(runs, &[])]]),
        &workflows(),
        &Given::default(),
    );
    assert_eq!(read.copies.len(), 0);
    assert_eq!(read.left_out.len(), 1, "no label part: left out");
}

#[test]
fn a_shopee_instant_label_prints_its_pickup_code_in_the_caption_run() {
    let mut runs = label(
        "1",
        None,
        &["Kode Pengambilan: 12AB"],
        slip("Sepatu", 1, Some(1)),
    );
    runs.push(run(120.0, 398.0, "Same-day"));
    let read = read_copies(
        pages(vec![vec![page(runs, &[(TIKTOK_STRIP, None)])]]),
        &workflows(),
        &Given::default(),
    );
    let copy = &read.copies[0];
    assert_eq!(copy.courier.as_ref().map(|c| c.as_str()), Some("instant"));
    assert_eq!(copy.tracking_id.as_ref().map(|t| t.as_str()), Some("12AB"));
}

#[test]
fn the_packing_list_text_comes_from_parser_toml() {
    let list = || page(vec![run(5.8, 400.0, "Daftar Kemas")], &[]);
    let read = read_copies(pages(vec![vec![list()]]), &workflows(), &Given::default());
    assert_eq!(read.left_out[0].reason, PageLeftOut::NotLabel);
    let marked = BUNDLED_PARSER.replace(r#"text = ["Packing List"]"#, r#"text = ["Daftar Kemas"]"#);
    let rules = packing_engine::workflows::load_workflows(&marked, BUNDLED_CONFIG).unwrap();
    let read = read_copies(pages(vec![vec![list()]]), &rules, &Given::default());
    assert_eq!(read.left_out[0].reason, PageLeftOut::PackingList);

    // After a label, its heading unknown, it is kept with the order and named as a page unknown;
    // a slip's next page is not.
    let label_page = || {
        page(
            label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, Some(1))),
            &[],
        )
    };
    let read = read_copies(
        pages(vec![vec![label_page(), list()]]),
        &workflows(),
        &Given::default(),
    );
    assert_eq!(read.copies[0].page_end, 2);
    assert_eq!(read.copies[0].unknown_pages, [2]);
    let read = read_copies(
        pages(vec![vec![label_page(), list()]]),
        &rules,
        &Given::default(),
    );
    assert!(read.copies[0].unknown_pages.is_empty(), "named: left out");
    let slip_next = page(continuation("1", "Sepatu", 2, Some(3)), &[]);
    let read = read_copies(
        pages(vec![vec![label_page(), slip_next]]),
        &workflows(),
        &Given::default(),
    );
    assert!(read.copies[0].unknown_pages.is_empty());
}

#[test]
fn a_printed_total_that_differs_from_the_lines_is_found_per_copy() {
    let one = page(
        label("1", Some("JY0000000001"), &[], slip("Sepatu", 1, Some(3))),
        &[],
    );
    let read = read_copies(pages(vec![vec![one]]), &workflows(), &Given::default());
    assert_eq!(read.copies[0].total_differs(), Some((3, 1)));
}

#[test]
fn the_fingerprint_names_a_page_by_what_it_prints() {
    let base = page(
        vec![run(5.8, 400.0, "580000000000000001")],
        &[(JNT_LOGO, None)],
    );
    let same = base.clone();
    let mut moved = base.clone();
    moved.runs[0].x = 6.0;
    let mut other_logo = base.clone();
    other_logo.logos[0].hash = SICEPAT_LOGO.into();
    let mut hair = base.clone();
    hair.runs[0].x = 5.81;
    assert_eq!(page_fingerprint(&base), page_fingerprint(&same));
    assert_eq!(
        page_fingerprint(&base),
        page_fingerprint(&hair),
        "rounded to 0.1 pt"
    );
    assert_ne!(page_fingerprint(&base), page_fingerprint(&moved));
    assert_ne!(page_fingerprint(&base), page_fingerprint(&other_logo));
}

#[test]
fn a_profile_switched_off_names_nothing_and_its_logo_is_asked_about_again() {
    let label_with = |logos: &[(&str, Option<&str>)], tracking: &str| {
        page(
            label("1", Some(tracking), &[], slip("Sepatu", 1, None)),
            logos,
        )
    };
    let jnt = || label_with(&[(JNT_LOGO, None)], "JY0000000001");
    let off = BUNDLED_PARSER.replace(
        "keywords = [\"jet.co.id\"]\n",
        "keywords = [\"jet.co.id\"]\nenabled = false\n",
    );
    let rules = packing_engine::workflows::load_workflows(&off, BUNDLED_CONFIG).unwrap();
    let read = read_copies(pages(vec![vec![jnt()]]), &rules, &Given::default());
    assert_eq!(read.copies[0].courier, None);
    assert_eq!(read.unseen_logos[0].hash, JNT_LOGO);
    let read = read_copies(pages(vec![vec![jnt()]]), &workflows(), &Given::default());
    assert_eq!(
        read.copies[0].courier.as_ref().unwrap().as_str(),
        "jnt-express"
    );

    // One list of logos: each hash is matched by the image's bytes and by its appearance.
    let cases = [
        (
            label_with(&[("0123456789abcdef", Some(JNT_LOGO))], "JY0000000001"),
            "jnt-express",
            CourierClueKind::Shape,
        ),
        (
            label_with(&[(CARGO_SHAPE, None)], "570000000001"),
            "jnt-cargo",
            CourierClueKind::Logo,
        ),
    ];
    for (one, courier, kind) in cases {
        let read = read_copies(pages(vec![vec![one]]), &workflows(), &Given::default());
        let copy = &read.copies[0];
        assert_eq!(copy.courier.as_ref().unwrap().as_str(), courier);
        assert_eq!(copy.courier_clue.kind, kind, "{courier}");
        assert!(read.unseen_logos.is_empty(), "{courier}");
    }
}

#[test]
fn a_page_no_profile_that_is_on_names_is_tried_with_each_one_that_is_off() {
    let off = BUNDLED_PARSER.replace(
        "keywords = [\"jet.co.id\"]\n",
        "keywords = [\"jet.co.id\"]\nenabled = false\n",
    );
    let rules = packing_engine::workflows::load_workflows(&off, BUNDLED_CONFIG).unwrap();
    let order = [OrderId::new("580000000000000001")];
    let with = |tracking: Option<&str>, logo: &str| {
        page(
            label("1", tracking, &[], slip("Sepatu", 1, None)),
            &[(logo, None)],
        )
    };
    let jnt = with(Some("JY0000000001"), JNT_LOGO);
    let fit = |tracking: &str| DisabledFit {
        courier: CourierCode::new("jnt-express"),
        name: "Default".into(),
        tracking_id: Some(TrackingId::new(tracking)),
    };
    assert_eq!(
        disabled_fits(&rules, &jnt, &order, None),
        [fit("JY0000000001")]
    );
    let sicepat = with(Some("000000000002"), SICEPAT_LOGO);
    assert!(disabled_fits(&rules, &sicepat, &order, None).is_empty());

    // A tracking ID the owner gave stands in where none is read.
    let unread = with(None, JNT_LOGO);
    let given = TrackingId::new("JY0000000009");
    assert_eq!(
        disabled_fits(&rules, &unread, &order, Some(&given)),
        [fit("JY0000000009")]
    );
    assert!(disabled_fits(&rules, &unread, &order, None).is_empty());
    assert!(
        disabled_fits(&workflows(), &jnt, &order, None).is_empty(),
        "every profile on: none to try"
    );
}
