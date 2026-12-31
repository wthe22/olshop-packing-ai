//! The lists of `parser.toml` written whole by the Parse rules page: the Order ID and ship-by rules
//! in the order the owner leaves them, an unchanged entry keeping its spelling, comments and the
//! keys a newer copy wrote, the packing list one entry a line as it was, the images that are not
//! couriers by their hash, and a refused list leaving the file as it was.

use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, IdRuleEdit, ListEdit, ListError, LogoEdit, LogoFault,
    ShipByEdit, Workflows, load_bundled, write_list,
};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

fn id_rule(origin: Option<usize>, caption: &str, pattern: &str, description: &str) -> IdRuleEdit {
    IdRuleEdit {
        origin,
        caption: caption.into(),
        pattern: pattern.into(),
        description: description.into(),
    }
}

fn ship_by(origin: Option<usize>, caption: &str, format: &str) -> ShipByEdit {
    ShipByEdit {
        origin,
        caption: caption.into(),
        format: format.into(),
        description: String::new(),
    }
}

/// The bundled Order ID rules as the page shows them.
fn bundled_order_ids() -> Vec<IdRuleEdit> {
    vec![
        id_rule(
            Some(0),
            "",
            r"5\d{17}",
            "TikTok Shop and Tokopedia: 18 digits from 5",
        ),
        id_rule(
            Some(1),
            "Order ID",
            r"\d{18}",
            "TikTok Shop and Tokopedia, where the page is spaced out",
        ),
        id_rule(
            Some(2),
            "No. Pesanan",
            r"\d{6}[0-9A-Z]{8}",
            "the Shopee style",
        ),
    ]
}

fn order_ids(rules: &Workflows) -> Vec<(Option<&str>, &str)> {
    (rules.order_ids.iter())
        .map(|rule| {
            let caption = rule.caption.as_ref().map(|caption| caption.words.as_str());
            (caption, rule.form.source.as_str())
        })
        .collect()
}

#[test]
fn the_order_id_rules_are_written_in_the_owners_order() {
    let same = ListEdit::OrderId(bundled_order_ids());
    let (text, _) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &same).unwrap();
    assert_eq!(text, BUNDLED_PARSER, "nothing changed, nothing written");

    let mut rules = bundled_order_ids();
    rules.swap(1, 2);
    rules.insert(1, id_rule(None, " ", " ", ""));
    rules.insert(1, id_rule(None, "", r" ORD-\d{8} ", " the new shop "));
    let (text, read) =
        write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &ListEdit::OrderId(rules)).unwrap();
    assert_eq!(
        order_ids(&read),
        [
            (None, r"5\d{17}"),
            (None, r"ORD-\d{8}"),
            (Some("No. Pesanan"), r"\d{6}[0-9A-Z]{8}"),
            (Some("Order ID"), r"\d{18}"),
        ]
    );
    assert_eq!(read.order_ids[1].description, "the new shop");
    let written = "# The Order ID, tried in order: without a caption, a token the pattern fits whole, anywhere on the
# label; with one, the ID right after the caption.
[[order_id]]
pattern = '5\\d{17}'
description = \"TikTok Shop and Tokopedia: 18 digits from 5\"

[[order_id]]
pattern = 'ORD-\\d{8}'
description = \"the new shop\"

[[order_id]]
caption = \"No. Pesanan\"
pattern = '\\d{6}[0-9A-Z]{8}'
description = \"the Shopee style\"

[[order_id]]
caption = \"Order ID\"
";
    assert!(text.contains(written), "{text}");
    assert!(
        text.find("[[order_id]]").unwrap() < text.find("[[ship_by]]").unwrap(),
        "the list keeps its place"
    );
}

#[test]
fn a_changed_entry_keeps_the_keys_a_newer_copy_wrote() {
    let parser = BUNDLED_PARSER
        .replace("schema = \"2.0\"", "schema = \"2.3\"")
        .replace(
            "caption = \"Batas Kirim\"\n",
            "caption = \"Batas Kirim\"\ntimezone = \"Asia/Jakarta\"\n",
        );
    let rules = vec![
        ship_by(Some(1), "Batas Kirim", "%d-%m-%y"),
        ship_by(Some(0), "In transit by", "%d/%m/%Y"),
    ];
    let (text, read) = write_list(&parser, BUNDLED_CONFIG, &ListEdit::ShipBy(rules)).unwrap();
    let captions: Vec<_> = (read.ship_by.iter())
        .map(|by| (by.caption.words.as_str(), by.format.source.as_str()))
        .collect();
    assert_eq!(
        captions,
        [("Batas Kirim", "%d-%m-%y"), ("In transit by", "%d/%m/%Y")]
    );
    assert!(
        text.contains(
            "caption = \"Batas Kirim\"\ntimezone = \"Asia/Jakarta\"\nformat = \"%d-%m-%y\""
        ),
        "{text}"
    );
    assert!(
        text.contains("description = \"the Shopee style\""),
        "an untouched description stays"
    );
}

#[test]
fn the_packing_list_is_written_whole() {
    let packing = ListEdit::PackingList(words(&["Packing List", " ", "Daftar Kemas"]));
    let (_, rules) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &packing).unwrap();
    assert_eq!(rules.packing_list_text, ["Packing List", "Daftar Kemas"]);

    let before = &BUNDLED_PARSER[..BUNDLED_PARSER.find("# A page that prints").unwrap()];
    let edit = ListEdit::PackingList(words(&["Packing List"]));
    let (text, rules) = write_list(before, BUNDLED_CONFIG, &edit).unwrap();
    assert!(
        text.trim_end()
            .ends_with("[packing_list]\ntext = [\"Packing List\"]"),
        "a file without the table gets it: {text}"
    );
    assert_eq!(rules.packing_list_text, ["Packing List"]);
}

fn logo(hash: &str, description: &str) -> LogoEdit {
    LogoEdit {
        hash: hash.into(),
        description: description.into(),
    }
}

#[test]
fn the_images_that_are_not_couriers_are_written_by_their_hash() {
    let bundled: Vec<LogoEdit> = (load_bundled().not_courier_logos.iter())
        .map(|known| logo(&known.hash, &known.description))
        .collect();
    let (same, _) = write_list(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &ListEdit::NotCourier(bundled.clone()),
    )
    .unwrap();
    assert_eq!(same, BUNDLED_PARSER, "as it was, nothing changes");

    // One forgotten, one described anew, one added as typed.
    let mut edit = bundled.clone();
    let forgotten = edit.remove(1);
    edit[0].description = "tokopedia strip".into();
    edit.push(logo(" 0123456789ABCDEF ", " a new strip "));
    let (text, rules) =
        write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &ListEdit::NotCourier(edit)).unwrap();
    let held: Vec<(&str, &str)> = (rules.not_courier_logos.iter())
        .map(|known| (known.hash.as_str(), known.description.as_str()))
        .collect();
    assert_eq!(held.len(), 5);
    assert_eq!(held[0], (bundled[0].hash.as_str(), "tokopedia strip"));
    assert_eq!(held[4], ("0123456789abcdef", "a new strip"));
    assert!(!rules.knows_logo(&forgotten.hash), "asked about again");
    assert!(
        text.contains("\n  { hash = \"0123456789abcdef\", description = \"a new strip\" },\n"),
        "one a line, as it was: {text}"
    );

    let (_, rules) = write_list(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &ListEdit::NotCourier(vec![]),
    )
    .unwrap();
    assert!(rules.not_courier_logos.is_empty(), "every one forgotten");

    // A courier's logo cannot also be a strip.
    let jnt = load_bundled().profiles[0].logos[0].hash.clone();
    let clash = ListEdit::NotCourier(vec![logo(&jnt, "")]);
    let error = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &clash).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "The logo {jnt:?} is listed under both J&T Express · Default and Not couriers. Remove it from one of them."
        ),
        "with no line of a file never written"
    );
}

#[test]
fn a_refused_list_says_why() {
    let cases = [
        (
            ListEdit::ShipBy(vec![ship_by(None, " ", " ")]),
            ListError::Empty,
        ),
        (
            ListEdit::ShipBy(vec![ship_by(None, "Batas Kirim", "%d-%m")]),
            ListError::NotDateForm("%d-%m".into()),
        ),
        (
            ListEdit::ShipBy(vec![ship_by(None, "Batas Kirim", "%q")]),
            ListError::NotDateForm("%q".into()),
        ),
        (
            ListEdit::ShipBy(vec![ship_by(None, "", "%d-%m-%Y")]),
            ListError::NoCaption("%d-%m-%Y".into()),
        ),
        (
            ListEdit::ShipBy(vec![ship_by(None, "Batas Kirim", "")]),
            ListError::NoFormat("Batas Kirim".into()),
        ),
        (ListEdit::PackingList(vec![]), ListError::Empty),
        (
            ListEdit::OrderId(vec![id_rule(None, "", " ", "")]),
            ListError::Empty,
        ),
        (
            ListEdit::OrderId(vec![id_rule(None, "", r"5\d{17", "")]),
            ListError::BadForm(
                r"5\d{17".into(),
                "is not a valid regex: unclosed counted repetition".into(),
            ),
        ),
        (
            ListEdit::OrderId(vec![id_rule(None, "", r"(?=5)\d{18}", "")]),
            ListError::BadForm(
                r"(?=5)\d{18}".into(),
                "cannot be used: look-ahead and look-behind are not supported".into(),
            ),
        ),
        (
            ListEdit::OrderId(vec![id_rule(None, "Order ID", r"\d*", "")]),
            ListError::BadForm(
                r"\d*".into(),
                "also matches empty text, so it would match every word".into(),
            ),
        ),
        (
            ListEdit::OrderId(vec![id_rule(None, "Order ID", " ", "")]),
            ListError::NoPattern("Order ID".into()),
        ),
        (
            ListEdit::NotCourier(vec![logo("not a hash", "")]),
            ListError::Logo(LogoFault::NotHash("not a hash".into())),
        ),
    ];
    for (asked, refused) in cases {
        assert_eq!(
            write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &asked).unwrap_err(),
            refused,
            "{asked:?}"
        );
    }

    let said = [
        (ListError::Empty, "Keep at least one row."),
        (
            ListError::NoCaption("F".into()),
            "Fill in Text before in the row with F.",
        ),
        (
            ListError::NoPattern("C".into()),
            "Fill in Pattern for \"C\".",
        ),
        (ListError::NoFormat("C".into()), "Fill in Format for \"C\"."),
        (
            ListError::BadForm("F".into(), "is not a valid regex".into()),
            "The pattern F is not a valid regex.",
        ),
        (
            ListError::NotDateForm("%d".into()),
            "The format %d does not give a whole date. Use day, month and year, like %d-%m-%Y.",
        ),
        (
            ListError::Logo(LogoFault::NotHash("x1".into())),
            "x1 is not a hash: 16 characters, 0 to 9 and a to f.",
        ),
        (
            ListError::Logo(LogoFault::NoHash("red".into())),
            "Fill in Hash for \"red\".",
        ),
        (
            ListError::Logo(LogoFault::Twice("0123456789abcdef".into())),
            "The logo 0123456789abcdef is listed twice.",
        ),
    ];
    for (error, words) in said {
        assert_eq!(error.to_string(), words);
    }
}
