//! The logo prompt's answers written into `parser.toml`: the hash lands where the rules read it,
//! the owner's comments and descriptions stay, one already there changes nothing.

use packing_engine::workflows::{BUNDLED_CONFIG, BUNDLED_PARSER, LogoIs, Workflows, remember_logo};

const HASH: &str = "0123456789abcdef";

fn hashes(rules: &Workflows, profile: &str) -> Vec<String> {
    let logos = &rules.profile(profile).unwrap().logos;
    logos.iter().map(|logo| logo.hash.clone()).collect()
}

#[test]
fn a_named_logo_goes_into_its_profiles_logos() {
    let jnt = LogoIs::Profile("J&T Express".into());
    let (text, rules) = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &jnt).unwrap();
    assert_eq!(hashes(&rules, "J&T Express"), ["39b9b7b9f61d0e7f", HASH]);
    assert_eq!(
        rules.profile("J&T Express").unwrap().logos[0].description,
        "975x377 px, the same asset in every sample file"
    );
    assert_eq!(
        text.lines().count(),
        BUNDLED_PARSER.lines().count(),
        "only the list changed"
    );

    let (again, _) = remember_logo(&text, BUNDLED_CONFIG, HASH, &jnt).unwrap();
    assert_eq!(again, text, "a hash already remembered changes nothing");

    // A list written one entry a line stays so.
    let spx = LogoIs::Profile("SPX".into());
    let (text, rules) = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &spx).unwrap();
    assert_eq!(hashes(&rules, "SPX").len(), 5);
    assert!(text.contains(&format!("  {{ hash = \"{HASH}\" }},\n]")));
}

#[test]
fn a_profile_without_logos_gets_a_list_and_not_a_courier_its_own() {
    let text = "schema = \"2.0\"

# couriers
[[couriers]]
code = \"jne\"
name = \"JNE\"

[[label_profile]]
name = \"JNE\"
courier_code = \"jne\"
";
    let jne = LogoIs::Profile("JNE".into());
    let (text, rules) = remember_logo(text, BUNDLED_CONFIG, HASH, &jne).unwrap();
    assert_eq!(hashes(&rules, "JNE"), [HASH]);
    assert!(text.contains("# couriers"));

    let (_, rules) = remember_logo(
        &text,
        BUNDLED_CONFIG,
        "fedcba9876543210",
        &LogoIs::NotCourier,
    )
    .unwrap();
    let not_couriers: Vec<&str> = (rules.not_courier_logos.iter())
        .map(|logo| logo.hash.as_str())
        .collect();
    assert_eq!(not_couriers, ["fedcba9876543210"]);
}

#[test]
fn a_file_the_rules_refuse_is_not_written() {
    let refused = remember_logo(
        "schema = \"9.9\"\n",
        BUNDLED_CONFIG,
        HASH,
        &LogoIs::NotCourier,
    );
    assert!(refused.is_err());
    let unknown = LogoIs::Profile("nobody".into());
    let error = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &unknown).unwrap_err();
    assert!(
        error.to_string().contains("no label profile \"nobody\""),
        "{error}"
    );
}
