//! A label profile added, changed, switched off or deleted by the owner written into
//! `parser.toml`: what the owner typed written as typed, what did not change kept as it was spelled
//! with the keys a newer copy wrote, and every refusal leaving the file as it was.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, Logo, LogoEdit, LogoFault, ProfileEdit, ProfileError,
    TrackingEdit, add_profile, change_profile, delete_profile, enable_profile, load_bundled,
    load_workflows, set_tracking_form, tracking_form_profile,
};

fn code(courier: &str) -> CourierCode {
    CourierCode::new(courier)
}

/// The profile of the bundled file's courier as its form shows it.
fn shown(courier: &str) -> ProfileEdit {
    as_shown(load_bundled().profile(&code(courier), "Default").unwrap())
}

/// A profile as its form shows it.
fn as_shown(profile: &packing_engine::workflows::Profile) -> ProfileEdit {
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
    let (same, _) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("spx"),
        "Default",
        &shown("spx"),
    )
    .unwrap();
    assert_eq!(same, BUNDLED_PARSER, "nothing changed, nothing written");

    let mut spx = shown("spx");
    spx.name = " SPX (all) ".into();
    spx.logos.remove(3);
    spx.logos[0].description = "the wordmark".into();
    spx.tracking_ids[1].description = String::new();
    spx.tracking_ids.push(rule(" No. Resi ", r" SPX\d{4} "));
    spx.keywords = vec![" Shopee Xpress ".into(), " ".into()];
    let (text, rules) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("spx"),
        "Default",
        &spx,
    )
    .unwrap();
    assert!(rules.profile(&code("spx"), "Default").is_none());
    let profile = rules.profile(&code("spx"), "SPX (all)").unwrap();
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
            "name = \"Default\"\ncourier_code = \"jne\"\n",
            "name = \"Default\"\ncourier_code = \"jne\"\npriority = 2\n",
        );
    let parser = parser.replace(
        "{ hash = \"84bbaa262c855a7e\", description = \"640x358 px\" }",
        "{ hash = \"84bbaa262c855a7e\", description = \"640x358 px\", seen = 4 }",
    );
    let parser = parser.replace(
        "{ pattern = 'TG\\d{10}', description",
        "{ pattern = 'TG\\d{10}', weight = 1, description",
    );
    let mut jne = shown("jne");
    jne.logos[0].description = "the JNE logo".into();
    jne.tracking_ids[0].pattern = r"TG\d{11}".into();
    let (text, _) = change_profile(&parser, BUNDLED_CONFIG, &code("jne"), "Default", &jne).unwrap();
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
    let mut jnt = shown("jnt-express");
    jnt.enabled = false;
    let (text, rules) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("jnt-express"),
        "Default",
        &jnt,
    )
    .unwrap();
    assert!(
        text.contains("keywords = [\"jet.co.id\"]\nenabled = false\n"),
        "{text}"
    );
    assert!(
        !rules
            .profile(&code("jnt-express"), "Default")
            .unwrap()
            .enabled
    );
    assert!(
        rules
            .profiles_on()
            .all(|profile| profile.courier.as_str() != "jnt-express")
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
        ..shown("jnt-express")
    };
    let (text, rules) = add_profile(&text, BUNDLED_CONFIG, &twin).unwrap();
    assert_eq!(
        rules.profile(&code("jne"), "JNE web").unwrap().keywords,
        ["jet.co.id"]
    );
    // Switched on again, the two clash.
    jnt.enabled = true;
    let error =
        change_profile(&text, BUNDLED_CONFIG, &code("jnt-express"), "Default", &jnt).unwrap_err();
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

    let (text, rules) = delete_profile(&text, BUNDLED_CONFIG, &code("idx"), "Default").unwrap();
    assert!(rules.profile(&code("idx"), "Default").is_none());
    assert!(
        rules.courier(&CourierCode::new("idx")).is_some(),
        "its courier stays"
    );
    assert!(!text.contains("TKP"));
    assert_eq!(
        delete_profile(&text, BUNDLED_CONFIG, &code("idx"), "Default").unwrap_err(),
        ProfileError::NoProfile("Default".into())
    );
}

#[test]
fn forgetting_takes_the_logos_out_and_keeps_the_rest() {
    let mut edit = shown("spx");
    let kept = edit.logos.remove(1);
    let (text, rules) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("spx"),
        "Default",
        &edit,
    )
    .unwrap();
    let spx = rules.profile(&code("spx"), "Default").unwrap();
    assert_eq!(spx.logos.len(), 3, "one forgotten");
    assert!(spx.logos.iter().all(|logo| logo.hash != kept.hash));
    assert_eq!(spx.tracking_ids.len(), 2, "its rules stay");
    assert!(
        text.contains("# The buying channels' strips"),
        "comments stay"
    );
    edit.logos.clear();
    let (text, rules) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("spx"),
        "Default",
        &edit,
    )
    .unwrap();
    assert!(
        rules
            .profile(&code("spx"), "Default")
            .unwrap()
            .logos
            .is_empty()
    );
    assert!(!text.contains(&kept.hash), "every one forgotten");
}

#[test]
fn a_logo_moves_to_another_profile_by_its_hash() {
    // SPX's logo goes to a profile of its own, off until it is proven.
    let mut spx = shown("spx");
    let moved = spx.logos.remove(1);
    let (text, _) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("spx"),
        "Default",
        &spx,
    )
    .unwrap();
    let unsure = ProfileEdit {
        name: "Unsure".into(),
        courier: code("spx"),
        logos: vec![LogoEdit {
            hash: format!(" {} ", moved.hash.to_uppercase()),
            description: " the badge ".into(),
        }],
        tracking_ids: vec![rule("", r"CX\d{11}")],
        keywords: Vec::new(),
        enabled: false,
    };
    let (text, rules) = add_profile(&text, BUNDLED_CONFIG, &unsure).unwrap();
    let held = &rules.profile(&code("spx"), "Unsure").unwrap().logos;
    let badge = Logo {
        hash: moved.hash.clone(),
        description: "the badge".into(),
    };
    assert_eq!(held, &[badge]);
    assert!(!rules.knows_logo(&moved.hash), "off: asked about again");

    let (_, rules) = enable_profile(&text, BUNDLED_CONFIG, &code("spx"), "Unsure").unwrap();
    assert!(rules.profile(&code("spx"), "Unsure").unwrap().enabled);
    assert!(rules.knows_logo(&moved.hash));
    assert_eq!(
        enable_profile(&text, BUNDLED_CONFIG, &code("spx"), "Nobody").unwrap_err(),
        ProfileError::NoProfile("Nobody".into())
    );

    // A profile of another courier that is on takes it only once SPX lets it go.
    let mut jne = shown("jne");
    jne.logos.push(LogoEdit {
        hash: spx.logos[0].hash.clone(),
        description: String::new(),
    });
    let error = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("jne"),
        "Default",
        &jne,
    )
    .unwrap_err();
    assert!(matches!(error, ProfileError::Check(_)), "{error:?}");
}

#[test]
fn the_tracking_question_sets_the_couriers_first_rule_read_anywhere() {
    let jne = CourierCode::new("jne");
    let (_, rules) =
        set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &jne, "", r"TG\d{12}").unwrap();
    let profile = rules.profile(&code("jne"), "Default").unwrap();
    assert_eq!(profile.tracking_ids.len(), 1);
    assert_eq!(profile.tracking_ids[0].form.source, r"TG\d{12}");
    assert_eq!(
        profile.tracking_ids[0].description,
        "one sample page: TG and ten digits"
    );

    // A profile read only after a caption gets the rule first; a courier with none, a profile.
    let gojek = CourierCode::new("gojek");
    let (_, rules) =
        set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &gojek, "", r"GK\d{8}").unwrap();
    let profile = rules.profile(&code("gojek"), "Default").unwrap();
    assert!(profile.tracking_ids[0].caption.is_none());
    assert_eq!(profile.tracking_ids.len(), 2);
    let grab = CourierCode::new("grab");
    let (_, rules) =
        set_tracking_form(BUNDLED_PARSER, BUNDLED_CONFIG, &grab, "", r"GR\d{8}").unwrap();
    assert!(
        rules
            .profile(&code("grab"), "Default")
            .unwrap()
            .fitting("GR00001234", None)
            .is_some()
    );

    // Read after words: the rule after the same words changed, else one added last.
    let (_, rules) = set_tracking_form(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &gojek,
        " kode pengambilan ",
        r"GK\d{4}",
    )
    .unwrap();
    let profile = rules.profile(&code("gojek"), "Default").unwrap();
    let captions: Vec<_> = (profile.tracking_ids.iter())
        .map(|rule| {
            (
                rule.caption.as_ref().map(|c| c.words.as_str()),
                rule.form.source.as_str(),
            )
        })
        .collect();
    assert_eq!(captions, [(Some("Kode Pengambilan"), r"GK\d{4}")]);
    let (_, rules) = set_tracking_form(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &jne,
        "No. Resi",
        r"TG\d{10}",
    )
    .unwrap();
    let profile = rules.profile(&code("jne"), "Default").unwrap();
    let last = profile.tracking_ids.last().unwrap();
    assert_eq!(
        last.caption.as_ref().map(|c| c.words.as_str()),
        Some("No. Resi")
    );
    assert_eq!(
        profile.tracking_ids.len(),
        2,
        "the rule read anywhere stays"
    );

    // The question names the profile it writes into before it writes.
    let bundled = load_bundled();
    assert_eq!(
        tracking_form_profile(&bundled, &jne),
        ("Default".to_string(), false)
    );
    assert_eq!(
        tracking_form_profile(&bundled, &grab),
        ("Default".to_string(), true)
    );

    // A courier whose only profiles are off gets a new one past their names.
    let mut parser = BUNDLED_PARSER.to_string();
    for _ in 0..2 {
        let (written, _) =
            set_tracking_form(&parser, BUNDLED_CONFIG, &grab, "", r"GR\d{8}").unwrap();
        let rules = load_workflows(&written, BUNDLED_CONFIG).unwrap();
        let mut off = as_shown(
            rules
                .profiles
                .iter()
                .rev()
                .find(|p| p.courier == grab)
                .unwrap(),
        );
        off.enabled = false;
        let name = off.name.clone();
        (parser, _) = change_profile(&written, BUNDLED_CONFIG, &grab, &name, &off).unwrap();
    }
    let before = load_workflows(&parser, BUNDLED_CONFIG).unwrap();
    assert_eq!(
        tracking_form_profile(&before, &grab),
        ("Default 3".to_string(), true)
    );
    let (_, rules) = set_tracking_form(&parser, BUNDLED_CONFIG, &grab, "", r"GR\d{8}").unwrap();
    let names: Vec<&str> = (rules.profiles.iter())
        .filter(|p| p.courier == grab)
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(names, ["Default", "Default 2", "Default 3"]);
}

#[test]
fn a_refused_profile_says_why_and_writes_nothing() {
    let base = || shown("sicepat");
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
                name: "default".into(),
                courier: code("jne"),
                ..base()
            },
            ProfileError::NameTaken("default".into()),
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
                "is not a valid regex: unclosed counted repetition".into(),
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
                    hash: "0123".into(),
                    ..LogoEdit::default()
                }],
                ..base()
            },
            ProfileError::Logo(LogoFault::NotHash("0123".into())),
        ),
        (
            ProfileEdit {
                logos: vec![
                    LogoEdit {
                        hash: "0123456789ABCDEF".into(),
                        ..LogoEdit::default()
                    },
                    LogoEdit {
                        hash: "0123456789abcdef".into(),
                        ..LogoEdit::default()
                    },
                ],
                ..base()
            },
            ProfileError::Logo(LogoFault::Twice("0123456789abcdef".into())),
        ),
        (
            ProfileEdit {
                logos: vec![LogoEdit {
                    hash: " ".into(),
                    description: "red".into(),
                }],
                ..base()
            },
            ProfileError::Logo(LogoFault::NoHash("red".into())),
        ),
    ];
    for (asked, refused) in cases {
        assert_eq!(
            change_profile(
                BUNDLED_PARSER,
                BUNDLED_CONFIG,
                &code("sicepat"),
                "Default",
                &asked
            )
            .unwrap_err(),
            refused,
            "{asked:?}"
        );
    }
    // Its own name is free to keep, in other letters.
    let upper = ProfileEdit {
        name: "DEFAULT".into(),
        ..base()
    };
    assert!(
        change_profile(
            BUNDLED_PARSER,
            BUNDLED_CONFIG,
            &code("sicepat"),
            "Default",
            &upper
        )
        .is_ok()
    );
    // A keyword of another courier's profile is refused by the file's own check.
    let clash = ProfileEdit {
        keywords: vec!["GKS".into()],
        ..base()
    };
    let error = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("sicepat"),
        "Default",
        &clash,
    )
    .unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("The keyword \"GKS\" is listed under both "),
        "with no line of a file never written: {error}"
    );
    assert_eq!(
        ProfileError::NoPattern("Resi".into()).to_string(),
        "Fill in Pattern for \"Resi\"."
    );
}

#[test]
fn a_change_and_a_delete_pick_the_profile_of_the_courier_given() {
    let mut edit = shown("jne");
    edit.keywords = vec!["only-jne".into()];
    let (_, rules) = change_profile(
        BUNDLED_PARSER,
        BUNDLED_CONFIG,
        &code("jne"),
        "Default",
        &edit,
    )
    .unwrap();
    assert_eq!(
        rules.profile(&code("jne"), "Default").unwrap().keywords,
        ["only-jne"]
    );
    assert_ne!(
        rules.profile(&code("spx"), "Default").unwrap().keywords,
        ["only-jne"]
    );

    let (_, rules) =
        delete_profile(BUNDLED_PARSER, BUNDLED_CONFIG, &code("jne"), "Default").unwrap();
    assert!(rules.profile(&code("jne"), "Default").is_none());
    assert!(rules.profile(&code("spx"), "Default").is_some());
    assert_eq!(rules.profiles.len() + 1, load_bundled().profiles.len());
    assert_eq!(
        delete_profile(BUNDLED_PARSER, BUNDLED_CONFIG, &code("jne"), "Other").unwrap_err(),
        ProfileError::NoProfile("Other".into())
    );
}

#[test]
fn a_name_is_taken_only_within_the_courier_the_edit_names() {
    // Another courier already has "Default": a second one there is refused.
    let twin = ProfileEdit {
        name: "default".into(),
        ..shown("spx")
    };
    assert_eq!(
        add_profile(BUNDLED_PARSER, BUNDLED_CONFIG, &twin).unwrap_err(),
        ProfileError::NameTaken("default".into())
    );
    // A profile moved to a courier that already has its name is refused.
    let moved = ProfileEdit {
        courier: code("jne"),
        ..shown("spx")
    };
    assert_eq!(
        change_profile(
            BUNDLED_PARSER,
            BUNDLED_CONFIG,
            &code("spx"),
            "Default",
            &moved
        )
        .unwrap_err(),
        ProfileError::NameTaken("Default".into())
    );
    // The same name is free for a courier that has none.
    let (parser, _) =
        delete_profile(BUNDLED_PARSER, BUNDLED_CONFIG, &code("jne"), "Default").unwrap();
    let (_, rules) =
        change_profile(&parser, BUNDLED_CONFIG, &code("spx"), "Default", &moved).unwrap();
    assert!(rules.profile(&code("jne"), "Default").is_some());
    assert!(rules.profile(&code("spx"), "Default").is_none());
}
