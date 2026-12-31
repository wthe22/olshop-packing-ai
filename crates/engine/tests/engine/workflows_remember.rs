//! The logo prompt's answers written into `parser.toml`: the hash lands where the rules read it,
//! the owner's comments and descriptions stay, one already there changes nothing.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, LogoIs, Workflows, move_logo, remember_logo,
};

const HASH: &str = "0123456789abcdef";

fn is(courier: &str, name: &str) -> LogoIs {
    LogoIs::Profile {
        courier: CourierCode::new(courier),
        name: name.into(),
    }
}

fn hashes(rules: &Workflows, courier: &str) -> Vec<String> {
    let logos = &rules
        .profile(&CourierCode::new(courier), "Default")
        .unwrap()
        .logos;
    logos.iter().map(|logo| logo.hash.clone()).collect()
}

#[test]
fn a_named_logo_goes_into_its_profiles_logos() {
    let jnt = is("jnt-express", "Default");
    let (text, rules) = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &jnt).unwrap();
    assert_eq!(hashes(&rules, "jnt-express"), ["39b9b7b9f61d0e7f", HASH]);
    assert_eq!(
        rules
            .profile(&CourierCode::new("jnt-express"), "Default")
            .unwrap()
            .logos[0]
            .description,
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
    let spx = is("spx", "Default");
    let (text, rules) = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &spx).unwrap();
    assert_eq!(hashes(&rules, "spx").len(), 5);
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
name = \"Default\"
courier_code = \"jne\"
";
    let jne = is("jne", "Default");
    let (text, rules) = remember_logo(text, BUNDLED_CONFIG, HASH, &jne).unwrap();
    assert_eq!(hashes(&rules, "jne"), [HASH]);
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
    let unknown = is("jne", "nobody");
    let error = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &unknown).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("\"nobody\" is no longer in Parse rules"),
        "{error}"
    );
}

#[test]
fn a_logo_goes_into_the_profile_of_the_courier_named_when_two_share_the_name() {
    let (text, rules) =
        remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &is("jne", "Default")).unwrap();
    assert!(hashes(&rules, "jne").contains(&HASH.to_string()));
    assert!(!hashes(&rules, "spx").contains(&HASH.to_string()));
    assert!(!hashes(&rules, "jnt-express").contains(&HASH.to_string()));
    assert!(text.contains(HASH));
}

#[test]
fn a_logo_moves_whole_to_another_courier_or_to_not_a_courier() {
    // An Anteraja logo answered J&T Express by mistake, moved to Anteraja: out of one, into the other.
    let jnt = is("jnt-express", "Default");
    let (text, _) = remember_logo(BUNDLED_PARSER, BUNDLED_CONFIG, HASH, &jnt).unwrap();
    let (moved, rules) =
        move_logo(&text, BUNDLED_CONFIG, HASH, &is("anteraja", "Default")).unwrap();
    assert_eq!(hashes(&rules, "jnt-express"), ["39b9b7b9f61d0e7f"]);
    assert!(hashes(&rules, "anteraja").contains(&HASH.to_string()));

    // Its note goes with it.
    let note = "975x377 px, the same asset in every sample file";
    let (moved, rules) = move_logo(
        &moved,
        BUNDLED_CONFIG,
        "39b9b7b9f61d0e7f",
        &LogoIs::NotCourier,
    )
    .unwrap();
    assert!(hashes(&rules, "jnt-express").is_empty());
    let strip = (rules.not_courier_logos.iter()).find(|logo| logo.hash == "39b9b7b9f61d0e7f");
    assert_eq!(strip.map(|logo| logo.description.as_str()), Some(note));
    assert!(moved.contains(note));

    // Nothing to move, or nowhere to: an error, nothing written.
    let nowhere = move_logo(BUNDLED_PARSER, BUNDLED_CONFIG, "ffffffffffffffff", &jnt);
    assert!(
        nowhere
            .unwrap_err()
            .to_string()
            .contains("is not saved in Parse rules")
    );
    let nobody = move_logo(&text, BUNDLED_CONFIG, HASH, &is("jnt-express", "Nobody"));
    assert!(nobody.is_err());
}
