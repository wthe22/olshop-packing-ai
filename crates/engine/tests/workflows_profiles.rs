//! A label profile added, changed, switched off or deleted by the owner written into
//! `parser.toml`: what the owner typed written as typed, what did not change kept as it was spelled
//! with the keys a newer copy wrote, and every refusal leaving the file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, LogoEdit, ProfileEdit, ProfileError, TrackingEdit, add_profile,
    change_profile, delete_profile, forget_not_couriers, load_bundled, set_tracking_form,
};

/// The profile `name` of the bundled file as its form shows it.
fn shown(name: &str) -> ProfileEdit {
    let workflows = load_bundled();
    let profile = workflows.profile(name).unwrap();
    ProfileEdit {
        name: profile.name.clone(),
        courier: profile.courier.clone(),
        logos: (profile.logos.iter())
            .map(|logo| LogoEdit {
                hash: logo.hash.clone(),
                description: logo.description.clone(),
            })
            .collect(),
        tracking_ids: (profile.tracking_ids.iter().enumerate())
            .map(|(at, rule)| TrackingEdit {
                origin: Some(at),
                caption: (rule.caption.as_ref()).map_or_else(String::new, |c| c.words.clone()),
                pattern: rule.form.source.clone(),
                description: rule.description.clone(),
            })
            .collect(),
        keywords: profile.keywords.clone(),
        enabled: profile.enabled,
    }
}

fn rule(caption: &str, pattern: &str) -> TrackingEdit {
    TrackingEdit {
        caption: caption.into(),
        pattern: pattern.into(),
        ..TrackingEdit::default()
    }
}

#[test]
fn a_profile_as_it_was_writes_nothing_and_a_change_only_what_changed() {
    let (same, _) = change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SPX", &shown("SPX")).unwrap();
    assert_eq!(same, BUNDLED_PARSER, "nothing changed, nothing written");

    let mut spx = shown("SPX");
    spx.name = " SPX (all) ".into();
    spx.logos.remove(3);
    spx.logos[0].description = "the wordmark".into();
    spx.tracking_ids[1].description = String::new();
    spx.tracking_ids.push(rule(" No. Resi ", r" SPX\d{4} "));
    spx.keywords = vec![" Shopee Xpress ".into(), " ".into()];
    let (text, rules) = change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SPX", &spx).unwrap();
    assert!(rules.profile("SPX").is_none());
    let profile = rules.profile("SPX (all)").unwrap();
    assert_eq!(profile.logos.len(), 3, "a logo left out is forgotten");
    assert_eq!(profile.logos[0].description, "the wordmark");
    assert_eq!(profile.keywords, ["Shopee Xpress"]);
    let captioned = profile.tracking_ids[2].caption.as_ref().unwrap();
    assert_eq!(
        (
            captioned.words.as_str(),
            profile.tracking_ids[2].form.source.as_str()
        ),
        ("No. Resi", r"SPX\d{4}")
    );
    let written = r#"logos = [
  { hash = "4583097ef370a670", description = "the wordmark" },
  { hash = "7f0d33c143e2ab14", description = "small red SPX wordmark, another export" },
  { hash = "bcd088663588a246", description = "small red SPX wordmark, another export" },
]
tracking_id = [
  { pattern = 'SPXID\d{11}[A-Z]', description = "the letter after the digits is part of the ID" },
  { pattern = 'CM\d{11}' },
  { caption = "No. Resi", pattern = 'SPX\d{4}' },
]
keywords = ["Shopee Xpress"]
"#;
    assert!(text.contains(written), "{text}");
}

#[test]
fn a_change_keeps_the_keys_a_newer_copy_wrote() {
    let parser = BUNDLED_PARSER
        .replace("schema = \"2.0\"", "schema = \"2.4\"")
        .replace(
            "name = \"JNE\"\ncourier_code = \"jne\"\n",
            "name = \"JNE\"\ncourier_code = \"jne\"\npriority = 2\n",
        );
    let parser = parser.replace(
        "{ hash = \"84bbaa262c855a7e\", description = \"640x358 px\" }",
        "{ hash = \"84bbaa262c855a7e\", description = \"640x358 px\", seen = 4 }",
    );
    let parser = parser.replace(
        "{ pattern = 'TG\\d{10}', description",
        "{ pattern = 'TG\\d{10}', weight = 1, description",
    );
    let mut jne = shown("JNE");
    jne.logos[0].description = "the JNE logo".into();
    jne.tracking_ids[0].pattern = r"TG\d{11}".into();
    let (text, _) = change_profile(&parser, BUNDLED_CONFIG, "JNE", &jne).unwrap();
    assert!(text.contains("priority = 2"), "{text}");
    assert!(
        text.contains(r#"{ hash = "84bbaa262c855a7e", description = "the JNE logo", seen = 4 }"#),
        "{text}"
    );
    assert!(
        text.contains(r"{ pattern = 'TG\d{11}', weight = 1, description"),
        "{text}"
    );
}

#[test]
fn a_profile_switched_off_is_read_as_if_not_written() {
    let mut jnt = shown("J&T Express");
    jnt.enabled = false;
    let (text, rules) =
        change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "J&T Express", &jnt).unwrap();
    assert!(
        text.contains("keywords = [\"jet.co.id\"]\nenabled = false\n"),
        "{text}"
    );
    assert!(!rules.profile("J&T Express").unwrap().enabled);
    assert!(
        rules
            .profiles_on()
            .all(|profile| profile.name != "J&T Express")
    );
    assert!(
        !rules.knows_logo("39b9b7b9f61d0e7f"),
        "its logo is asked about again"
    );

    // Its keywords may be another courier's meanwhile.
    let twin = ProfileEdit {
        name: "JNE web".into(),
        courier: CourierCode::new("jne"),
        logos: vec![],
        ..shown("J&T Express")
    };
    let (text, rules) = add_profile(&text, BUNDLED_CONFIG, &twin).unwrap();
    assert_eq!(rules.profile("JNE web").unwrap().keywords, ["jet.co.id"]);
    // Switched on again, the two clash.
    jnt.enabled = true;
    let error = change_profile(&text, BUNDLED_CONFIG, "J&T Express", &jnt).unwrap_err();
    assert!(error.to_string().contains("jet.co.id"), "{error}");
}

#[test]
fn a_new_profile_comes_after_the_others_and_a_deleted_one_goes_whole() {
    let edit = ProfileEdit {
        name: "J&T Express pickup".into(),
        courier: CourierCode::new("jnt-express"),
        logos: vec![],
        tracking_ids: vec![rule("Kode Pickup", r"JP\d{6}")],
        keywords: vec![],
        enabled: true,
    };
    let (text, rules) = add_profile(BUNDLED_PARSER, BUNDLED_CONFIG, &edit).unwrap();
    assert_eq!(rules.profiles.last().unwrap().name, "J&T Express pickup");
    assert!(
        text.find("name = \"J&T Express pickup\"").unwrap() < text.find("[not_courier]").unwrap(),
        "with the other profiles: {text}"
    );

    let (text, rules) = delete_profile(&text, BUNDLED_CONFIG, "IDX").unwrap();
    assert!(rules.profile("IDX").is_none());
    assert!(
        rules.courier(&CourierCode::new("idx")).is_some(),
        "its courier stays"
    );
    assert!(!text.contains("TKP"));
    assert_eq!(
        delete_profile(&text, BUNDLED_CONFIG, "IDX").unwrap_err(),
        ProfileError::NoProfile("IDX".into())
    );
}

#[test]
fn forgetting_takes_the_logos_out_and_keeps_the_rest() {
    let mut edit = shown("SPX");
    let kept = edit.logos.remove(1);
    let (text, rules) = change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SPX", &edit).unwrap();
    let spx = rules.profile("SPX").unwrap();
    assert_eq!(spx.logos.len(), 3, "one forgotten");
    assert!(spx.logos.iter().all(|logo| logo.hash != kept.hash));
    assert_eq!(spx.tracking_ids.len(), 2, "its rules stay");
    assert!(
        text.contains("# The buying channels' strips"),
        "comments stay"
    );
    edit.logos.clear();
    let (text, rules) = change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SPX", &edit).unwrap();
    assert!(rules.profile("SPX").unwrap().logos.is_empty());
    assert!(!text.contains(&kept.hash), "every one forgotten");

    let (_, rules) = forget_not_couriers(BUNDLED_PARSER, BUNDLED_CONFIG).unwrap();
    assert!(rules.not_courier_logos.is_empty());
    assert!(!rules.knows_logo("6c1340227db55be4"));
}

#[test]
fn the_tracking_question_sets_the_couriers_first_rule_read_anywhere() {
    let jne = CourierCode::new("jne");
    let (_, rules) = set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &jne, r"TG\d{12}").unwrap();
    let profile = rules.profile("JNE").unwrap();
    assert_eq!(profile.tracking_ids.len(), 1);
    assert_eq!(profile.tracking_ids[0].form.source, r"TG\d{12}");
    assert_eq!(
        profile.tracking_ids[0].description,
        "one sample page: TG and ten digits"
    );

    // A profile read only after a caption gets the rule first; a courier with none, a profile.
    let gojek = CourierCode::new("gojek");
    let (_, rules) = set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &gojek, r"GK\d{8}").unwrap();
    let profile = rules.profile("Gojek instant").unwrap();
    assert!(profile.tracking_ids[0].caption.is_none());
    assert_eq!(profile.tracking_ids.len(), 2);
    let grab = CourierCode::new("grab");
    let (_, rules) = set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &grab, r"GR\d{8}").unwrap();
    assert!(
        rules
            .profile("Grab")
            .unwrap()
            .fitting("GR00001234", None)
            .is_some()
    );
}

#[test]
fn a_refused_profile_says_why_and_writes_nothing() {
    let base = || shown("SiCepat");
    let cases = [
        (
            ProfileEdit {
                name: " ".into(),
                ..base()
            },
            ProfileError::NoName,
        ),
        (
            ProfileEdit {
                name: "jne".into(),
                ..base()
            },
            ProfileError::NameTaken("jne".into()),
        ),
        (
            ProfileEdit {
                courier: CourierCode::new("nobody"),
                ..base()
            },
            ProfileError::NoCourier("nobody".into()),
        ),
        (
            ProfileEdit {
                tracking_ids: vec![rule("", r"00\d{10")],
                ..base()
            },
            ProfileError::BadForm(
                r"00\d{10".into(),
                "is not a regex: unclosed counted repetition".into(),
            ),
        ),
        (
            ProfileEdit {
                tracking_ids: vec![rule("Resi", " ")],
                ..base()
            },
            ProfileError::NoPattern("Resi".into()),
        ),
        (
            ProfileEdit {
                logos: vec![LogoEdit {
                    hash: "0123456789abcdef".into(),
                    ..LogoEdit::default()
                }],
                ..base()
            },
            ProfileError::NoLogo("0123456789abcdef".into()),
        ),
    ];
    for (asked, refused) in cases {
        assert_eq!(
            change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SiCepat", &asked).unwrap_err(),
            refused,
            "{asked:?}"
        );
    }
    // Its own name is free to keep, in other letters.
    let upper = ProfileEdit {
        name: "SICEPAT".into(),
        ..base()
    };
    assert!(change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SiCepat", &upper).is_ok());
    // A logo of another profile's courier is refused by the file's own check.
    let clash = ProfileEdit {
        keywords: vec!["GKS".into()],
        ..base()
    };
    let error = change_profile(BUNDLED_PARSER, BUNDLED_CONFIG, "SiCepat", &clash).unwrap_err();
    assert!(matches!(error, ProfileError::Check(_)), "{error:?}");
    assert_eq!(
        ProfileError::NoPattern("Resi".into()).to_string(),
        "Type the tracking ID's pattern after Resi."
    );
}
