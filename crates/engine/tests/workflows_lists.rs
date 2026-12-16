//! The lists of `parser.toml` written whole by the Parse rules page: an unchanged list or entry
//! keeps its spelling and comment, a list written one entry a line stays so, and a refused list
//! leaves the file as it was.

use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, CaptionedEdit, ListEdit, ListError, write_list,
};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|word| word.to_string()).collect()
}

fn pair(caption: &str, form: &str) -> CaptionedEdit {
    CaptionedEdit {
        caption: caption.into(),
        form: form.into(),
    }
}

#[test]
fn a_list_is_written_whole_keeping_what_did_not_change() {
    let same = ListEdit::OrderIdForms(words(&[r"5\d{17}"]));
    let (text, _) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &same).unwrap();
    assert_eq!(text, BUNDLED_PARSER, "nothing changed, nothing written");

    let forms = ListEdit::OrderIdForms(words(&[r"5\d{17}", " ", r" ORD-\d{8} "]));
    let (text, rules) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &forms).unwrap();
    let sources: Vec<_> = rules
        .order_id_forms
        .iter()
        .map(|f| f.source.as_str())
        .collect();
    assert_eq!(sources, [r"5\d{17}", r"ORD-\d{8}"]);
    assert!(text.contains(r"forms = ['5\d{17}', 'ORD-\d{8}']   # TikTok Shop and Tokopedia"));

    let ship_by = ListEdit::ShipBy(words(&["Batas Kirim", "Kirim sebelum"]));
    let (_, rules) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &ship_by).unwrap();
    let captions: Vec<_> = rules
        .ship_by_captions
        .iter()
        .map(|c| c.words.as_str())
        .collect();
    assert_eq!(captions, ["Batas Kirim", "Kirim sebelum"]);

    let packing = ListEdit::PackingList(words(&["Packing List", "Daftar Kemas"]));
    let (_, rules) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &packing).unwrap();
    assert_eq!(rules.packing_list_text, ["Packing List", "Daftar Kemas"]);
}

#[test]
fn the_captioned_forms_stay_one_a_line() {
    let pairs = ListEdit::OrderIdCaptioned(vec![
        pair("No. Pesanan", r"\d{6}[0-9A-Z]{8}"),
        pair("Nomor Pesanan", r"\d{12}"),
        pair("Order ID", r"\d{18}"),
        pair(" ", ""),
    ]);
    let (text, rules) = write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &pairs).unwrap();
    assert_eq!(rules.order_id_captioned.len(), 3);
    let written = r#"captioned = [
  { caption = "No. Pesanan", form = '\d{6}[0-9A-Z]{8}' },  # the Shopee style
  { caption = "Nomor Pesanan", form = '\d{12}' },
  { caption = "Order ID", form = '\d{18}' },              # where the page is spaced out
]
"#;
    assert!(
        text.contains(written),
        "each note stays with its entry:\n{text}"
    );
}

#[test]
fn a_refused_list_says_why() {
    let no_captioned = write_list(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &ListEdit::OrderIdCaptioned(vec![]),
    )
    .unwrap()
    .0;
    let cases = [
        (
            BUNDLED_PARSER,
            ListEdit::ShipBy(words(&[" "])),
            ListError::Empty,
        ),
        (
            BUNDLED_PARSER,
            ListEdit::PackingList(vec![]),
            ListError::Empty,
        ),
        (
            no_captioned.as_str(),
            ListEdit::OrderIdForms(words(&[""])),
            ListError::Empty,
        ),
        (
            BUNDLED_PARSER,
            ListEdit::OrderIdForms(words(&[r"5\d{17"])),
            ListError::NotRegex(r"5\d{17".into(), "unclosed counted repetition".into()),
        ),
        (
            BUNDLED_PARSER,
            ListEdit::OrderIdCaptioned(vec![pair("", r"\d{4}")]),
            ListError::NoCaption(r"\d{4}".into()),
        ),
        (
            BUNDLED_PARSER,
            ListEdit::OrderIdCaptioned(vec![pair("Order ID", " ")]),
            ListError::NoForm("Order ID".into()),
        ),
    ];
    for (parser, asked, refused) in cases {
        assert_eq!(
            write_list(parser, BUNDLED_CONFIG, &asked).unwrap_err(),
            refused,
            "{asked:?}"
        );
    }
    // The forms anywhere may go while the captioned ones read the Order ID.
    assert!(
        write_list(
            BUNDLED_PARSER,
            BUNDLED_CONFIG,
            &ListEdit::OrderIdForms(vec![])
        )
        .is_ok()
    );
}

#[test]
fn a_file_without_the_table_gets_it_and_each_refusal_reads_plainly() {
    let before = &BUNDLED_PARSER[..BUNDLED_PARSER.find("# The Order ID:").unwrap()];
    let edit = ListEdit::PackingList(words(&["Packing List"]));
    let (text, rules) = write_list(before, BUNDLED_CONFIG, &edit).unwrap();
    assert!(
        text.trim_end()
            .ends_with("[packing_list]\ntext = [\"Packing List\"]"),
        "{text}"
    );
    assert_eq!(rules.packing_list_text, ["Packing List"]);
    let pairs = ListEdit::OrderIdCaptioned(vec![]);
    assert_eq!(
        write_list(before, BUNDLED_CONFIG, &pairs).unwrap_err(),
        ListError::Empty
    );
    let bad = ListEdit::OrderIdCaptioned(vec![pair("Order ID", r"\d{18")]);
    assert!(matches!(
        write_list(BUNDLED_PARSER, BUNDLED_CONFIG, &bad).unwrap_err(),
        ListError::NotRegex(..)
    ));

    let said = [
        (ListError::Empty, "Keep at least one."),
        (
            ListError::NoCaption("F".into()),
            "Type the caption before F.",
        ),
        (ListError::NoForm("C".into()), "Type the form after C."),
        (
            ListError::NotRegex("F".into(), "why".into()),
            "F is not a regex: why.",
        ),
    ];
    for (error, words) in said {
        assert_eq!(error.to_string(), words);
    }
}
