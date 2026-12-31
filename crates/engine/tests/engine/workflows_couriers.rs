//! A courier made, renamed or deleted by the owner written into `parser.toml`: the ID it is given, a
//! label profile named Default made with it when a tracking ID comes with it, the owner's comments
//! kept, and every refusal leaving the file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, CourierError, LogoIs, NewCourier, add_courier, delete_courier,
    load_bundled, load_workflows, remember_logo, rename_courier, rule_picking,
};

const HASH: &str = "0123456789abcdef";

fn new(code: &str, name: &str, form: Option<&str>) -> NewCourier {
    NewCourier {
        code: CourierCode::new(code),
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    }
}

#[test]
fn a_new_courier_with_a_tracking_id_comes_with_a_profile_named_default_that_then_takes_its_logo() {
    let (text, rules) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &new(" kc-01 ", "  Kurir Contoh  ", Some(r"KC\d{10}")),
    )
    .unwrap();
    let code = CourierCode::new("kc-01");
    assert_eq!(rules.couriers.last().unwrap().code, code, "the ID as given");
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
    let courier_at = text.find("code = \"kc-01\"").unwrap();
    assert!(
        courier_at < text.find("[[label_profile]]").unwrap(),
        "with the other couriers"
    );
    assert!(
        text.find("name = \"Default\"\ncourier_code = \"instant\"")
            .unwrap()
            < text.find("courier_code = \"kc-01\"").unwrap(),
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
fn a_new_courier_without_a_tracking_id_comes_alone() {
    let (text, rules) = add_courier(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &new("lion", "Lion Parcel", None),
    )
    .unwrap();
    let lion = CourierCode::new("lion");
    assert_eq!(rules.courier(&lion).unwrap().name, "Lion Parcel");
    assert!(rules.profiles.iter().all(|profile| profile.courier != lion));
    assert_eq!(rules.profiles.len(), load_bundled().profiles.len());
    let profiles = |text: &str| text.matches("[[label_profile]]").count();
    assert_eq!(profiles(&text), profiles(BUNDLED_PARSER));
}

#[test]
fn a_refused_courier_says_why_and_writes_nothing() {
    let cases = [
        (new("kc", "   ", None), CourierError::NoName),
        (
            new("kc", "sicepat", None),
            CourierError::NameTaken("sicepat".into()),
        ),
        (new("  ", "Kurir Contoh", None), CourierError::NoCode),
        (
            new("Kurir Contoh", "Kurir Contoh", None),
            CourierError::BadCode("Kurir Contoh".into()),
        ),
        (
            new("j&t", "Kurir Contoh", None),
            CourierError::BadCode("j&t".into()),
        ),
        // Another courier's ID, under another name.
        (
            new("spx", "Kurir Contoh", None),
            CourierError::CodeTaken("spx".into()),
        ),
        // No courier is named so, but a profile is.
        (
            new("kc", "Kurir Contoh", Some(r"KC\d{10")),
            CourierError::Profile(
                r"The pattern KC\d{10 is not a valid regex: unclosed counted repetition.".into(),
            ),
        ),
        (
            new("kc", "Kurir Contoh", Some(r"KC\d*|")),
            CourierError::Profile(
                r"The pattern KC\d*| also matches empty text, so it would match every word.".into(),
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
        CourierError::CodeTaken("spx".into()).to_string(),
        "Another courier has the ID \"spx\"."
    );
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
[[sort_rules]]
name = "harian"
order_by = []

[[sort_rules.groups]]
code = "A"
name = "Instan"
filter = 'not (courier equals "GOJEK" or courier contains "Grab")'

[[sort_rules.groups]]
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
        "The sort rule harian uses this courier. Remove the courier from that rule first."
    );
}
