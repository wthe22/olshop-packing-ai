//! A `parser.toml` of format 1.x converted to 2.0: the two files the program bundled in 1.0 and
//! files an owner changed. The fixtures are the bundled files themselves, never an owner's.

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{
    BUNDLED_CONFIG, Profile, Workflows, load_bundled, load_workflows, migrate_parser, older_parser,
};
use regex::Regex;

/// The last 1.0 file the program bundled.
const ALPHA_15: &str = include_str!("parser_1_0/alpha15.toml");
/// The first 1.0 file: instant tags, and no Order ID, ship-by or packing-list tables.
const V0_9_0: &str = include_str!("parser_1_0/v0_9_0.toml");

/// A made-up 1.0 file: two couriers and what the test adds.
fn made_up(rest: &str) -> String {
    format!(
        "schema = \"1.0\"\n[[couriers]]\ncode = \"kurir\"\nname = \"Kurir\"\n\
         [[couriers]]\ncode = \"gojek\"\nname = \"Gojek\"\n{rest}"
    )
}

fn converted(text: &str) -> (String, Workflows) {
    let written = migrate_parser(text).unwrap_or_else(|error| panic!("{error}\n{text}"));
    let rules = load_workflows(&written, BUNDLED_CONFIG).unwrap();
    (written, rules)
}

fn profile<'a>(rules: &'a Workflows, courier: &str, name: &str) -> &'a Profile {
    rules
        .profile(&CourierCode::new(courier), name)
        .unwrap_or_else(|| panic!("no profile {name} of {courier}"))
}

fn patterns(profile: &Profile) -> Vec<(Option<&str>, &str)> {
    (profile.tracking_ids.iter())
        .map(|rule| {
            let caption = rule.caption.as_ref().map(|c| c.words.as_str());
            (caption, rule.form.source.as_str())
        })
        .collect()
}

fn hashes(text: &str) -> Vec<String> {
    let hash = Regex::new(r#""([0-9a-f]{16})""#).unwrap();
    hash.captures_iter(text).map(|c| c[1].to_string()).collect()
}

#[test]
fn the_last_bundled_1_0_file_keeps_every_courier_and_logo() {
    let (written, rules) = converted(ALPHA_15);
    assert!(written.contains("schema = \"2.0\""));
    for code in [
        "jnt-express",
        "sicepat",
        "jnt-cargo",
        "idx",
        "spx",
        "gojek",
        "grab",
    ] {
        assert!(rules.courier(&CourierCode::new(code)).is_some(), "{code}");
    }
    assert_eq!(rules.couriers.len(), 10);
    let old = hashes(ALPHA_15);
    assert_eq!(old.len(), 10 + 5);
    assert!(old.iter().all(|hash| rules.knows_logo(hash)));
    // The bundled 2.0 file was converted from this one by hand: the same counts.
    let bundled = load_bundled();
    assert_eq!(rules.profiles.len(), bundled.profiles.len());
    assert_eq!(rules.order_ids.len(), bundled.order_ids.len());
    assert_eq!(rules.ship_by.len(), bundled.ship_by.len());
    assert_eq!(rules.packing_list_text, bundled.packing_list_text);
    let jne = profile(&rules, "jne", "Default");
    assert_eq!(jne.logos[0].description, "640x358 px");
    assert_eq!(
        patterns(profile(&rules, "spx", "Default")),
        [(None, r"SPXID\d{11}[A-Z]|CM\d{11}")]
    );
    // The comments a 1.0 file kept in comments are not carried over; the 2.0 layout is.
    assert!(written.starts_with("# How labels are read"));
    assert!(written.contains("# The buying channels' strips"));
}

#[test]
fn the_first_bundled_1_0_file_gets_the_instant_rules() {
    let (_, rules) = converted(V0_9_0);
    let codes: Vec<_> = rules.couriers.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(codes.last(), Some(&"instant"));
    assert!(codes.contains(&"grab"));
    // Grab held only instant tags: no profile.
    assert!(rules.profiles.iter().all(|p| p.courier.as_str() != "grab"));
    let gojek = profile(&rules, "gojek", "Default");
    assert_eq!(gojek.keywords, ["GKS"]);
    assert_eq!(
        patterns(gojek),
        [(Some("Kode Pengambilan"), r"[A-Z]{2}\d{4}|\d{2}[A-Z]{2}")]
    );
    let instant = profile(&rules, "instant", "Default");
    assert_eq!(instant.tracking_ids.len(), 2);
    let bundled = load_bundled();
    assert_eq!(rules.order_ids.len(), bundled.order_ids.len());
    assert_eq!(rules.ship_by.len(), 2);
    assert_eq!(rules.packing_list_text, ["Packing List"]);
    assert!(hashes(V0_9_0).iter().all(|hash| rules.knows_logo(hash)));
}

#[test]
fn an_owners_own_logo_courier_and_classifiers_are_kept() {
    let (_, rules) = converted(&made_up(
        r#"
[[courier_classifier]]
courier_code = "kurir"
logos = ["0123456789abcdef"]
shapes = ["fedcba9876543210", "cf33ed60daa291b1"]
tracking_id = 'KR\d{8}'
text = ["kurir.id"]

[[courier_classifier]]
courier_code = "kurir"
tracking_caption = "Resi"
tracking_id = '\d{9}'

[[courier_classifier]]
courier_code = "kurir"
tracking_caption = "Never read"

[not_courier]
logos = ["aaaaaaaaaaaaaaaa", "6c1340227db55be4"]
"#,
    ));
    let first = profile(&rules, "kurir", "Default");
    let hash = |p: &Profile| p.logos.iter().map(|l| l.hash.clone()).collect::<Vec<_>>();
    assert_eq!(
        hash(first),
        ["0123456789abcdef", "fedcba9876543210", "cf33ed60daa291b1"]
    );
    assert_eq!(first.logos[2].description, "184x60 px");
    assert_eq!(first.logos[0].description, "");
    assert_eq!(first.keywords, ["kurir.id"]);
    assert_eq!(patterns(first), [(None, r"KR\d{8}")]);
    // The second is named after the first; the third names nothing and is dropped.
    let second = profile(&rules, "kurir", "Default 2");
    assert_eq!(patterns(second), [(Some("Resi"), r"\d{9}")]);
    assert_eq!(rules.profiles.len(), 2);
    assert!(rules.knows_logo("aaaaaaaaaaaaaaaa"));
    let known = rules
        .not_courier_logos
        .iter()
        .find(|l| l.hash == "6c1340227db55be4");
    assert_eq!(known.unwrap().description, "tokopedia | Shop, 905x118 px");
    // A file of the newer kind has no instant courier added.
    assert!(rules.courier(&CourierCode::new("instant")).is_none());
}

#[test]
fn an_older_file_with_an_owners_logo_on_gojek_gains_the_bundled_rules() {
    let (_, rules) = converted(&made_up(
        r#"
[[courier_classifier]]
courier_code = "gojek"
logos = ["0123456789abcdef"]
tracking_id = 'GO\d{6}'
instant_tags = ["GKS"]

[[courier_classifier]]
courier_code = "kurir"
instant_tags = ["Sameday"]
"#,
    ));
    let gojek = profile(&rules, "gojek", "Default");
    assert_eq!(gojek.logos[0].hash, "0123456789abcdef");
    assert_eq!(
        patterns(gojek),
        [
            (None, r"GO\d{6}"),
            (Some("Kode Pengambilan"), r"[A-Z]{2}\d{4}|\d{2}[A-Z]{2}")
        ]
    );
    assert_eq!(gojek.keywords, ["GKS"]);
    assert_eq!(
        rules
            .profiles
            .iter()
            .filter(|p| p.courier.as_str() == "gojek")
            .count(),
        1
    );
    // The instant courier is added with its own bundled profile; kurir held only tags.
    let codes: Vec<_> = rules.couriers.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(codes, ["kurir", "gojek", "instant"]);
    assert_eq!(profile(&rules, "instant", "Default").tracking_ids.len(), 2);
    assert!(rules.profiles.iter().all(|p| p.courier.as_str() != "kurir"));
}

#[test]
fn an_order_id_with_forms_alone_goes_after_the_bundled_first_rule() {
    let (_, rules) = converted(&made_up("[order_id]\nforms = ['5\\d{17}', 'ORD-\\d{8}']\n"));
    let bundled = load_bundled();
    let sources: Vec<_> = rules
        .order_ids
        .iter()
        .map(|r| r.form.source.as_str())
        .collect();
    assert_eq!(sources.len(), bundled.order_ids.len() + 1);
    assert_eq!(sources[..2], [r"5\d{17}", r"ORD-\d{8}"]);
    assert_eq!(
        rules.order_ids[2].caption.as_ref().unwrap().words,
        "Order ID"
    );
}

#[test]
fn an_order_id_with_captioned_forms_is_kept_as_it_is() {
    let (_, rules) = converted(&made_up(
        "[order_id]\nforms = ['A\\d{9}']\ncaptioned = [{ caption = \"Nomor\", form = '\\d{10}' }]\n",
    ));
    let rules: Vec<_> = (rules.order_ids.iter())
        .map(|r| {
            (
                r.caption.as_ref().map(|c| c.words.as_str()),
                r.form.source.as_str(),
            )
        })
        .collect();
    assert_eq!(rules, [(None, r"A\d{9}"), (Some("Nomor"), r"\d{10}")]);
}

#[test]
fn a_ship_by_caption_the_bundled_file_does_not_know_reads_both_date_forms() {
    let (_, rules) = converted(&made_up(
        "[ship_by]\ncaptions = [\"Batas Kirim\", \"Kirim sebelum\"]\n",
    ));
    let shown: Vec<_> = (rules.ship_by.iter())
        .map(|r| {
            (
                r.caption.words.as_str(),
                r.format.source.as_str(),
                r.description.as_str(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            ("Batas Kirim", "%d-%m-%Y", "the Shopee style"),
            ("Kirim sebelum", "%d/%m/%Y", ""),
            ("Kirim sebelum", "%d-%m-%Y", ""),
        ]
    );
}

#[test]
fn a_file_with_no_lists_takes_the_bundled_ones() {
    let (_, rules) = converted(&made_up(""));
    let bundled = load_bundled();
    assert_eq!(rules.order_ids.len(), bundled.order_ids.len());
    assert_eq!(rules.ship_by.len(), bundled.ship_by.len());
    assert_eq!(rules.packing_list_text, bundled.packing_list_text);
    assert!(rules.profiles.is_empty());
    assert!(rules.not_courier_logos.is_empty());
}

#[test]
fn the_format_is_told_by_the_schema() {
    assert_eq!(older_parser(ALPHA_15).as_deref(), Some("1.0"));
    assert_eq!(older_parser("schema = \"1.7\"\n").as_deref(), Some("1.7"));
    for text in [
        load_bundled_text(),
        "schema = \"3.0\"".to_string(),
        "schema = \"one\"".to_string(),
        "this is [not toml".to_string(),
        String::new(),
    ] {
        assert_eq!(older_parser(&text), None, "{text}");
    }
}

fn load_bundled_text() -> String {
    packing_engine::workflows::BUNDLED_PARSER.to_string()
}

#[test]
fn a_file_that_cannot_be_converted_names_the_line_of_the_converted_text() {
    let error = migrate_parser(&made_up(
        "[[courier_classifier]]\ncourier_code = \"kurir\"\ntracking_id = '(unclosed'\n",
    ))
    .unwrap_err();
    assert_eq!(error.file, "parser.toml");
    assert!(error.message.contains("is not a valid regex"), "{error}");
    assert!(error.line > 1);
    let not_older = migrate_parser(&load_bundled_text()).unwrap_err();
    assert!(not_older.message.contains("1.x"));
    let broken = migrate_parser("schema = \"1.0\"\n[[couriers]]\ncode = 3\n").unwrap_err();
    assert_eq!(broken.line, 3);
}
