//! A courier made, renamed or deleted by the owner written into `parser.toml`: its code made from
//! its name, a label profile named Default made with it, the owner's comments kept, and every refusal
//! leaving the file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, CourierError, LogoIs, NewCourier, add_courier, delete_courier,
    load_bundled, load_workflows, remember_logo, rename_courier, rule_picking,
};

const HASH: &str = "0123456789abcdef";

fn new(name: &str, form: Option<&str>) -> NewCourier {
    NewCourier {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    }
}

#[test]
fn a_new_courier_comes_with_a_profile_named_default_that_then_takes_its_logo() {
    let (text, rules, code) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &new("  Kurir Contoh  ", Some(r"KC\d{10}")),
    )
    .unwrap();
    assert_eq!(code.as_str(), "kurir-contoh");
    assert_eq!(rules.couriers.last().unwrap().name, "Kurir Contoh");
    let profile = rules.profile(&code, "Default").unwrap();
    assert_eq!(profile.courier, code);
    assert_eq!(profile.name, "Default");
    assert!(profile.enabled && profile.logos.is_empty() && profile.keywords.is_empty());
    assert!(profile.fitting("KC0000001234", None).is_some());
    assert!(
        text.contains(r"tracking_id = [{ pattern = 'KC\d{10}' }]"),
        "a literal string"
    );
    assert!(text.contains("# The buying channels' strips, never asked about."));
    let courier_at = text.find("code = \"kurir-contoh\"").unwrap();
    assert!(
        courier_at < text.find("[[label_profile]]").unwrap(),
        "with the other couriers"
    );
    assert!(
        text.find("name = \"Default\"\ncourier_code = \"instant\"")
            .unwrap()
            < text.find("courier_code = \"kurir-contoh\"").unwrap(),
        "its profile after the others"
    );

    let logo = LogoIs::Profile {
        courier: code.clone(),
        name: "Default".into(),
    };
    let (text, rules) = remember_logo(&text, BUNDLED_CONFIG, HASH, &logo).unwrap();
    let hashes: Vec<&str> = (rules.profile(&code, "Default").unwrap().logos.iter())
        .map(|logo| logo.hash.as_str())
        .collect();
    assert_eq!(hashes, [HASH]);
    assert!(text.contains(&format!("logos = [{{ hash = \"{HASH}\" }}]")));
}

#[test]
fn a_code_already_used_gets_a_number_and_a_courier_without_a_form_a_bare_profile() {
    let (_, rules, code) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &new("J&T: Express!", Some("")),
    )
    .unwrap();
    assert_eq!(code.as_str(), "j-t-express");
    assert!(
        rules
            .profile(&code, "Default")
            .unwrap()
            .tracking_ids
            .is_empty()
    );

    let (_, _, code) = add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &new("SPX!", None)).unwrap();
    assert_eq!(code.as_str(), "spx-2");
    let (_, _, code) = add_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &new("—", None)).unwrap();
    assert_eq!(code.as_str(), "courier");
}

#[test]
fn a_refused_courier_says_why_and_writes_nothing() {
    let cases = [
        (new("   ", None), CourierError::NoName),
        (
            new("sicepat", None),
            CourierError::NameTaken("sicepat".into()),
        ),
        // No courier is named so, but a profile is.
        (
            new("Kurir Contoh", Some(r"KC\d{10")),
            CourierError::Profile(
                r"The tracking ID KC\d{10 is not a regex: unclosed counted repetition.".into(),
            ),
        ),
        (
            new("Kurir Contoh", Some(r"KC\d*|")),
            CourierError::Profile(
                r"The tracking ID KC\d*| fits an empty text, so it would fit every word.".into(),
            ),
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
        rename_courier(
            BUNDLED_PARSER,
            BUNDLED_CONFIG,
            &CourierCode::new("nobody"),
            "Nobody"
        )
        .unwrap_err(),
        CourierError::NoCourier("nobody".into())
    );
}

#[test]
fn a_rename_keeps_the_code_and_everything_else() {
    let sicepat = CourierCode::new("sicepat");
    let (same, _) = rename_courier(BUNDLED_PARSER, BUNDLED_CONFIG, &sicepat, "SiCepat").unwrap();
    assert_eq!(same, BUNDLED_PARSER, "nothing changed, nothing written");

    let (text, rules) = rename_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &sicepat,
        " SiCepat Ekspres ",
    )
    .unwrap();
    assert_eq!(rules.courier(&sicepat).unwrap().name, "SiCepat Ekspres");
    assert_eq!(
        rules.profile(&sicepat, "Default").unwrap().courier,
        sicepat,
        "its profile stays"
    );
    assert_eq!(text.lines().count(), BUNDLED_PARSER.lines().count());
    // Its own name is free to keep, in other letters; another courier's is not.
    assert!(rename_courier(&text, BUNDLED_CONFIG, &sicepat, "SICEPAT EKSPRES").is_ok());
    assert_eq!(
        rename_courier(&text, BUNDLED_CONFIG, &sicepat, "JNE").unwrap_err(),
        CourierError::NameTaken("JNE".into())
    );
}

#[test]
fn a_courier_is_deleted_with_its_profiles_unless_a_sort_rule_picks_it() {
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
    let rules = load_workflows(BUNDLED_PARSER, &config).unwrap();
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
    assert!(rules.profile(&CourierCode::new("idx"), "Default").is_none());
    assert!(!text.contains("TKP"));
    assert_eq!(rules.couriers.len() + 1, load_bundled().couriers.len());
    assert_eq!(rules.profiles.len() + 1, load_bundled().profiles.len());
    assert_eq!(
        delete_courier(&text, &config, &CourierCode::new("idx")).unwrap_err(),
        CourierError::NoCourier("idx".into())
    );
    assert_eq!(
        CourierError::Picked("harian".into()).to_string(),
        "Sort rule harian picks it."
    );
}
