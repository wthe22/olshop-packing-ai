//! A courier made or changed by the owner written into `parser.toml`: its code made from its name,
//! its form written as the owner typed it, the owner's comments kept, and every refusal leaving the
//! file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, CourierEdit, CourierError, LogoIs, add_courier, change_courier,
    remember_logo,
};

const HASH: &str = "0123456789abcdef";

fn edit(name: &str, form: Option<&str>) -> CourierEdit {
    CourierEdit {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    }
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
