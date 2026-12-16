//! A courier made, changed or deleted by the owner written into `parser.toml`: its code made from
//! its name, its form, caption and words written as the owner typed them, its logos forgotten, the
//! owner's comments kept, and every refusal leaving the file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, CourierEdit, CourierError, LogoIs, Workflows, add_courier,
    change_courier, delete_courier, forget_logos, forget_not_couriers, remember_logo, rule_picking,
};

const HASH: &str = "0123456789abcdef";

fn edit(name: &str, form: Option<&str>) -> CourierEdit {
    CourierEdit {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
        ..CourierEdit::default()
    }
}

fn classifier<'a>(
    rules: &'a Workflows,
    code: &str,
) -> Option<&'a packing_engine::workflows::Classifier> {
    rules
        .classifiers
        .iter()
        .find(|c| c.courier.as_str() == code)
}

fn form_of(rules: &packing_engine::workflows::Workflows, code: &str) -> Option<String> {
    rules
        .classifiers
        .iter()
        .find(|c| c.courier.as_str() == code)
        .and_then(|c| c.tracking_id.as_ref().map(|form| form.source.clone()))
}

#[test]
fn a_new_courier_is_added_after_the_others_with_its_form_and_then_its_logo() {
    let (text, rules, code) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &edit("  Kurir Contoh  ", Some(r"KC\d{10}")),
    )
    .unwrap();
    assert_eq!(code.as_str(), "kurir-contoh");
    assert_eq!(rules.couriers.last().unwrap().name, "Kurir Contoh");
    assert_eq!(
        form_of(&rules, "kurir-contoh").as_deref(),
        Some(r"KC\d{10}")
    );
    assert!(
        text.contains(r"tracking_id = 'KC\d{10}'"),
        "a literal string"
    );
    assert!(text.contains("# 975x377 px, the same asset in every sample file"));
    let couriers_end = text.find("code = \"kurir-contoh\"").unwrap();
    assert!(
        couriers_end < text.find("[[courier_classifier]]").unwrap(),
        "with the other couriers"
    );

    let (_, rules) = remember_logo(&text, BUNDLED_CONFIG, HASH, &LogoIs::Courier(code)).unwrap();
    let classifier = rules
        .classifiers
        .iter()
        .find(|c| c.courier.as_str() == "kurir-contoh")
        .unwrap();
    assert_eq!(classifier.logos, [HASH]);
}

#[test]
fn a_code_already_used_gets_a_number_and_a_courier_without_a_form_no_classifier() {
    let (_, rules, code) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &edit("J&T: Express!", Some("")),
    )
    .unwrap();
    assert_eq!(code.as_str(), "j-t-express");
    assert_eq!(form_of(&rules, "j-t-express"), None);
    assert!(rules.classifiers.iter().all(|c| c.courier != code));

    let (_, _, code) = add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &edit("SPX!", None)).unwrap();
    assert_eq!(code.as_str(), "spx-2");
    let (_, _, code) = add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &edit("—", None)).unwrap();
    assert_eq!(code.as_str(), "courier");
}

#[test]
fn a_refused_courier_says_why() {
    let cases = [
        (edit("   ", None), CourierError::NoName),
        (
            edit("sicepat", None),
            CourierError::NameTaken("sicepat".into()),
        ),
        (
            edit("Kurir Contoh", Some(r"KC\d{10")),
            CourierError::NotRegex("unclosed counted repetition".into()),
        ),
        (
            CourierEdit {
                tracking_caption: Some("Kode".into()),
                ..edit("Kurir Contoh", None)
            },
            CourierError::CaptionWithoutForm,
        ),
    ];
    for (asked, refused) in cases {
        assert_eq!(
            add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &asked).unwrap_err(),
            refused,
            "{asked:?}"
        );
    }
    assert_eq!(
        change_courier(
            BUNDLED_PARSER,
            BUNDLED_CONFIG,
            &CourierCode::new("nobody"),
            &edit("Nobody", None)
        )
        .unwrap_err(),
        CourierError::NoCourier("nobody".into())
    );
}

#[test]
fn a_change_renames_and_sets_the_form_keeping_what_did_not_change() {
    let sicepat = CourierCode::new("sicepat");
    let (same, _) = change_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &sicepat,
        &edit("SiCepat", Some(r"00\d{10}")),
    )
    .unwrap();
    assert_eq!(same, BUNDLED_PARSER, "nothing changed, nothing written");

    let (text, rules) = change_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &sicepat,
        &edit("SiCepat Ekspres", Some(r"00\d{10}|SC\d{8}")),
    )
    .unwrap();
    assert_eq!(rules.courier(&sicepat).unwrap().name, "SiCepat Ekspres");
    assert_eq!(
        form_of(&rules, "sicepat").as_deref(),
        Some(r"00\d{10}|SC\d{8}")
    );
    assert!(
        text.contains("# 184x60 px"),
        "the comment after the logo stays"
    );
    assert_eq!(text.lines().count(), BUNDLED_PARSER.lines().count());

    let (_, rules) =
        change_courier(&text, BUNDLED_CONFIG, &sicepat, &edit("SiCepat", None)).unwrap();
    assert_eq!(form_of(&rules, "sicepat"), None);
    let classifier = rules
        .classifiers
        .iter()
        .find(|c| c.courier == sicepat)
        .unwrap();
    assert_eq!(classifier.logos, ["cf33ed60daa291b1"], "its logo stays");

    // A courier with no classifier and no form gets none.
    let (text, _, code) =
        add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &edit("Kurir", None)).unwrap();
    let (_, rules) =
        change_courier(&text, BUNDLED_CONFIG, &code, &edit("Kurir Dua", None)).unwrap();
    assert!(rules.classifiers.iter().all(|c| c.courier != code));
    // Its own name is free to keep, in other letters.
    assert!(change_courier(&text, BUNDLED_CONFIG, &code, &edit("KURIR", None)).is_ok());
}

#[test]
fn a_change_sets_the_caption_and_words_and_an_empty_one_takes_them_out() {
    let gojek = CourierCode::new("gojek");
    let asked = CourierEdit {
        name: "Gojek".into(),
        tracking_id: Some(r"[A-Z]{2}\d{4}|\d{2}[A-Z]{2}".into()),
        tracking_caption: Some(" Kode Ambil ".into()),
        text: vec!["GKS".into(), " ".into(), "GoSend".into()],
    };
    let (text, rules) = change_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &gojek, &asked).unwrap();
    let clues = classifier(&rules, "gojek").unwrap();
    assert_eq!(clues.tracking_caption.as_ref().unwrap().words, "Kode Ambil");
    assert_eq!(clues.text, ["GKS", "GoSend"]);
    assert!(text.contains(r#"text = ["GKS", "GoSend"]"#));

    let bare = edit("Gojek", Some(r"[A-Z]{2}\d{4}|\d{2}[A-Z]{2}"));
    let (_, rules) = change_courier(&text, BUNDLED_CONFIG, &gojek, &bare).unwrap();
    let clues = classifier(&rules, "gojek").unwrap();
    assert!(clues.tracking_caption.is_none() && clues.text.is_empty());

    // A new courier read after a caption gets a classifier with both.
    let new = CourierEdit {
        tracking_caption: Some("Kode Pengambilan".into()),
        text: vec!["LALA".into()],
        ..edit("Kurir Kilat", Some(r"\d{4}"))
    };
    let (_, rules, code) = add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &new).unwrap();
    let clues = classifier(&rules, code.as_str()).unwrap();
    assert_eq!(clues.text, ["LALA"]);
}

#[test]
fn forgetting_takes_the_logos_out_and_keeps_the_rest() {
    let spx = CourierCode::new("spx");
    let (text, rules) = forget_logos(BUNDLED_PARSER, BUNDLED_CONFIG, &spx).unwrap();
    let clues = classifier(&rules, "spx").unwrap();
    assert!(clues.logos.is_empty());
    assert!(clues.tracking_id.is_some(), "its form stays");
    let (_, rules) = forget_logos(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &CourierCode::new("jnt-cargo"),
    )
    .unwrap();
    assert!(
        classifier(&rules, "jnt-cargo").unwrap().shapes.is_empty(),
        "shapes too"
    );
    assert!(text.contains("# 975x377 px"), "other comments stay");

    let (_, rules) = forget_not_couriers(BUNDLED_PARSER, BUNDLED_CONFIG).unwrap();
    assert!(rules.not_courier_logos.is_empty());
    assert!(!rules.knows_logo("6c1340227db55be4"));
}

#[test]
fn a_courier_is_deleted_with_its_rules_unless_a_sort_rule_picks_it() {
    let config = format!(
        "{BUNDLED_CONFIG}{}",
        r#"
[[label_sort_rules]]
name = "harian"

[[label_sort_rules.label_groups]]
code = "A"
name = "Instan"
filter = 'not (courier equals "GOJEK" or courier contains "Grab")'

[[label_sort_rules.label_groups]]
code = "Z"
name = "Lainnya"
"#
    );
    let rules = packing_engine::workflows::load_workflows(BUNDLED_PARSER, &config).unwrap();
    let gojek = CourierCode::new("gojek");
    assert_eq!(rule_picking(&rules, &gojek), Some("harian"));
    assert_eq!(
        rule_picking(&rules, &CourierCode::new("grab")),
        None,
        "contains names no code"
    );
    assert_eq!(
        delete_courier(BUNDLED_PARSER, &config, &gojek).unwrap_err(),
        CourierError::Picked("harian".into())
    );

    let (text, rules) = delete_courier(BUNDLED_PARSER, &config, &CourierCode::new("idx")).unwrap();
    assert!(rules.courier(&CourierCode::new("idx")).is_none());
    assert!(classifier(&rules, "idx").is_none());
    assert!(!text.contains("TKP"));
    assert_eq!(
        rules.couriers.len() + 1,
        packing_engine::workflows::load_bundled().couriers.len()
    );
    assert_eq!(
        delete_courier(&text, &config, &CourierCode::new("idx")).unwrap_err(),
        CourierError::NoCourier("idx".into())
    );
}

#[test]
fn forgetting_a_courier_without_logos_changes_nothing_and_each_refusal_reads_plainly() {
    let (text, _) =
        forget_logos(BUNDLED_PARSER, BUNDLED_CONFIG, &CourierCode::new("grab")).unwrap();
    assert_eq!(text, BUNDLED_PARSER);
    assert_eq!(
        forget_logos(BUNDLED_PARSER, BUNDLED_CONFIG, &CourierCode::new("nobody")).unwrap_err(),
        CourierError::NoCourier("nobody".into())
    );
    assert_eq!(
        CourierError::CaptionWithoutForm.to_string(),
        "Read after needs a tracking ID."
    );
    assert_eq!(
        CourierError::Picked("harian".into()).to_string(),
        "Sort rule harian picks it."
    );
}
