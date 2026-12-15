//! label.rs: Order ID, tracking ID and ship_by search, on plain text, with the forms and captions
//! of the bundled parser.toml.

use packing_engine::ids::{OrderId, TrackingId};
use packing_engine::label::{
    Captioned, Form, find_order_id, find_ship_by, find_tracking_id, guess_order_id,
    guess_tracking_id,
};
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, FormError, Workflows, add_order_id_form, load_bundled,
};

/// The Order ID on `text` as `workflows` read it.
fn order_id(workflows: &Workflows, text: &str) -> Option<String> {
    let forms: Vec<Form<'_>> = workflows.order_id_forms.iter().map(|f| f.form()).collect();
    let captioned: Vec<Captioned<'_>> = (workflows.order_id_captioned.iter())
        .map(|by| Captioned {
            caption: &by.caption,
            form: by.form.form(),
        })
        .collect();
    find_order_id(text, &forms, &captioned).map(|id| id.as_str().to_string())
}

fn ship_by(text: &str) -> Option<String> {
    find_ship_by(text, &load_bundled().ship_by_captions).map(|date| date.to_string())
}

#[test]
fn an_order_id_is_the_eighteen_digits_between_boundaries() {
    // A spaced page is read by a second search, which accepts the fullwidth colon too.
    let spaced = format!("O r d e r I d : {}", "5 8 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 2");
    let fullwidth = "O r d e r I d ： 5 8 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 2";
    let cases = [
        // Removing whitespace first would glue tracking ID and Order ID into one number.
        (
            "JY0000001234\n580000000000000001",
            Some("580000000000000001"),
        ),
        ("Package ID: 1150000000000000001", None), // 19 digits
        ("900580000000000000012", None),           // preceded by a digit
        ("5800000000000000012", None),             // followed by a digit
        ("Total: 12345", None),
        (&spaced, Some("580000000000000002")),
        (fullwidth, Some("580000000000000002")),
    ];

    let bundled = load_bundled();
    for (text, expected) in cases {
        assert_eq!(order_id(&bundled, text).as_deref(), expected, "{text}");
    }
}

#[test]
fn the_shopee_style_label_is_keyed_by_its_own_order_number() {
    let cases = [
        // The caption's number: six digits then eight letters or digits.
        ("No.Pesanan: 261014ABCD1234", Some("261014ABCD1234")),
        // The instant layout prints a space after the dot.
        (
            "No. Pesanan: 261111ABCD1234 Kode Pengambilan: 12AB",
            Some("261111ABCD1234"),
        ),
        // Whole only in the collapsed text on a spaced-out page.
        (
            "N o . P e s a n a n : 2 6 1 0 1 4 A B C D 1 2 3 4",
            Some("261014ABCD1234"),
        ),
        // A longer token is not cut down to its first fourteen characters.
        ("No.Pesanan: 261014ABCD1234X", None),
        // The caption's case and spacing do not matter.
        ("NO. PESANAN 261014ABCD1234", Some("261014ABCD1234")),
    ];
    let bundled = load_bundled();
    for (text, expected) in cases {
        assert_eq!(order_id(&bundled, text).as_deref(), expected, "{text}");
    }

    // A TikTok-style page is still keyed by its 18-digit Order ID.
    assert_eq!(
        order_id(&bundled, "JY0000001234\n580000000000000001").as_deref(),
        Some("580000000000000001")
    );
}

#[test]
fn a_tracking_id_is_the_most_frequent_token_and_never_the_order_id() {
    // The forms of the bundled parser.toml.
    let workflows = load_bundled();
    let forms: Vec<Form<'_>> = workflows
        .classifiers
        .iter()
        .filter_map(|c| c.tracking_id.as_ref().map(|form| form.form()))
        .collect();
    let order_id = OrderId::new("580000000000000001");
    // The Order ID printed twice is not a tracking ID.
    assert_eq!(
        find_tracking_id(&format!("{order_id} {order_id}"), &order_id, &forms),
        None
    );

    // The most frequent token wins; a spaced page is read from its collapsed text.
    let cases = [
        (
            "JY0000001234 junk JY0000001234 JY0000001234 JY0000009999",
            Some("JY0000001234"),
        ),
        (
            "JX0000001234 junk JX0000001234 JX0000001234",
            Some("JX0000001234"),
        ),
        ("T K P 0 0 0 0 0 0 0 1 0 6 a b c", Some("TKP0000000106")),
    ];
    for (text, expected) in cases {
        assert_eq!(
            find_tracking_id(text, &OrderId::new(""), &forms)
                .as_ref()
                .map(TrackingId::as_str),
            expected,
            "{text}"
        );
    }
}

#[test]
fn the_guessed_tracking_id_is_the_label_number_no_form_names() {
    let cases = [
        // Printed once, beside the Order ID, the date, a masked phone number and a Seller SKU.
        (
            "AWB Number TG0000001234 TT Order Id: 580000000000000001 Ship: 15-12-2026 \
             (+62)88*******13 TBM-HX-WOOL-CY- 580000000000000001",
            Some("TG0000001234"),
        ),
        // The most frequent wins, a hyphen kept.
        (
            "TSA-00000000001 TSA-00000000001 XY000000009",
            Some("TSA-00000000001"),
        ),
        // Seven digits in a row, lower-case letters, a slash: none.
        ("AB1234567 tg00000012345 12/12/20261234", None),
        ("Order ID: 580000000000000001", None),
    ];
    let order_id = OrderId::new("580000000000000001");
    for (text, expected) in cases {
        assert_eq!(
            guess_tracking_id(text, Some(&order_id)).as_deref(),
            expected,
            "{text}"
        );
    }
    assert_eq!(
        guess_tracking_id("Order ID: 580000000000000001", None).as_deref(),
        Some("580000000000000001"),
        "only the Order ID given is passed over"
    );
}

#[test]
fn ship_by_is_read_from_the_label_and_from_a_spaced_page() {
    let spaced = |text: &str| {
        (text.chars())
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let cases = [
        ("In transit by: 07/10/2026 15:30", Some("2026-10-07")),
        (
            &spaced("In transit by: 07/10/2026 15:30"),
            Some("2026-10-07"),
        ),
        ("no deadline here", None),
        // The Shopee-style label's deadline is a bare date, raw and spaced out.
        ("Batas Kirim: 15-10-2026", Some("2026-10-15")),
        (&spaced("Batas Kirim: 15-10-2026"), Some("2026-10-15")),
        // The `No. Resi` layout's text puts the empty box's `-` between the caption and the date.
        (
            "Berat:\nBatas Kirim:\n-\n15-10-2026\n300 gr",
            Some("2026-10-15"),
        ),
        // A date that cannot be is none.
        ("In transit by: 31/02/2026 10:00", None),
    ];
    for (text, expected) in cases {
        assert_eq!(ship_by(text).as_deref(), expected, "{text}");
    }
}

#[test]
fn an_order_id_form_the_owner_adds_finds_what_no_form_before_it_does() {
    let (written, workflows) =
        add_order_id_form(BUNDLED_PARSER, BUNDLED_CONFIG, " ORD-\\d{8} ").expect("a regex");
    assert!(
        written.contains("forms = ['5\\d{17}', 'ORD-\\d{8}']"),
        "{written}"
    );
    let found = |text: &str| order_id(&workflows, text);
    assert_eq!(
        found("Pesanan ORD-00000001 dikirim").as_deref(),
        Some("ORD-00000001")
    );
    assert_eq!(
        found("ORD-00000001\n580000000000000001").as_deref(),
        Some("580000000000000001"),
        "the forms already there come first"
    );
    assert_eq!(
        found("ORD-1234").as_deref(),
        None,
        "matched fully, never in part"
    );

    let refused = |form: &str| add_order_id_form(&written, BUNDLED_CONFIG, form).unwrap_err();
    assert_eq!(refused("ORD-\\d{8}"), FormError::Known);
    assert_eq!(refused("  "), FormError::Empty);
    assert!(matches!(refused("ORD-(\\d"), FormError::NotRegex(_)));
}

#[test]
fn an_order_id_guess_passes_over_the_tracking_id() {
    let text = "JY0000001234 JY0000001234\nNO 12345678 99887766554";
    assert_eq!(
        guess_tracking_id(text, None).as_deref(),
        Some("JY0000001234")
    );
    let tracking = TrackingId::new("JY0000001234");
    assert_eq!(
        guess_order_id(text, Some(&tracking)).as_deref(),
        Some("12345678")
    );
}
