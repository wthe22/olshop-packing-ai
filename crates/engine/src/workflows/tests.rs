use super::*;

#[test]
fn the_bundled_copy_holds_ten_couriers_and_one_rule() {
    let workflows = load_bundled();
    let codes: Vec<&str> = workflows.couriers.iter().map(|c| c.code.as_str()).collect();
    assert_eq!(
        codes,
        [
            "jnt-express",
            "sicepat",
            "jnt-cargo",
            "idx",
            "spx",
            "gojek",
            "grab",
            "instant",
            "anteraja",
            "jne"
        ]
    );
    assert_eq!(workflows.profiles.len(), 9);
    assert!(workflows.profiles.iter().all(|profile| profile.enabled));
    let jnt = &workflows.profiles[0];
    assert!(jnt.fitting("JY0000001234", None).is_some());
    assert!(jnt.fitting("JY0000001234X", None).is_none());
    let captioned: Vec<(&str, &str, &[String])> = (workflows.profiles.iter())
        .flat_map(|p| p.tracking_ids.iter().map(move |rule| (p, rule)))
        .filter_map(|(p, rule)| {
            let caption = rule.caption.as_ref()?;
            Some((
                p.courier.as_str(),
                caption.words.as_str(),
                p.keywords.as_slice(),
            ))
        })
        .collect();
    assert_eq!(
        captioned,
        [
            ("gojek", "Kode Pengambilan", ["GKS".to_string()].as_slice()),
            ("instant", "Kode Pengambilan", [].as_slice()),
            ("instant", "Kode Pengambilan", [].as_slice()),
        ]
    );
    let order_ids: Vec<Option<&str>> = (workflows.order_ids.iter())
        .map(|rule| rule.caption.as_ref().map(|caption| caption.words.as_str()))
        .collect();
    assert_eq!(order_ids, [None, Some("Order ID"), Some("No. Pesanan")]);
    assert_eq!(workflows.ship_by.len(), 2);
    assert_eq!(workflows.packing_list_text, ["Packing List"]);
    assert_eq!(workflows.not_courier_logos.len(), 5);

    let rule = workflows.sort_rule("default").expect("rule default");
    assert_eq!(rule.groups.len(), 1);
    assert!(rule.groups[0].filter.is_none());
    assert_eq!(rule.snapshot().label_groups[0].code, "Z");
    assert_eq!(
        workflows
            .courier(&CourierCode::new("jnt-express"))
            .unwrap()
            .name,
        "J&T Express"
    );
}

/// A parser with one courier, which the config texts below name in their filters.
const PARSER_HEAD: &str = "schema = \"2.0\"
[[couriers]]
code = \"jnt\"
name = \"J&T Express\"
";
const CONFIG_HEAD: &str = "schema = \"3.0\"
sort_rule_syntax = 2
";

fn with_rule(groups: &str) -> String {
    format!(
        "{CONFIG_HEAD}[[sort_rules]]
name = \"r\"
order_by = []
{groups}"
    )
}

fn loaded(parser: &str, config: &str) -> Workflows {
    load_workflows(parser, config).unwrap()
}

#[test]
fn a_rule_file_with_filters_reads_its_groups_in_order() {
    let text = with_rule(
        "[[sort_rules.groups]]\ncode = \"A\"\nname = \"Sepatu\"\nfilter = 'items.any(name.contains(\"sepatu\"))'\n\
         [[sort_rules.groups]]\ncode = \"B\"\nname = \"J&T\"\nfilter = '''\ncourier == \"jnt\"\n'''\n\
         [[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n",
    );
    let workflows = loaded(PARSER_HEAD, &text);
    let rule = &workflows.sort_rules[0];
    let codes: Vec<&str> = rule.groups.iter().map(|g| g.code.as_str()).collect();
    assert_eq!(codes, ["A", "B", "Z"]);
    assert_eq!(
        rule.groups[1].filter.as_ref().unwrap().text,
        "courier == \"jnt\"\n"
    );
}

/// A parser of a newer 2.x: a key or a table at every level this copy does not know.
const NEWER_PARSER: &str = r#"schema = "2.4"
colour = "red"
[[couriers]]
code = "jnt"
name = "J&T Express"
phone = "0000"
[[label_profile]]
name = "J&T"
courier_code = "jnt"
priority = 1
logos = [{ hash = "0123456789abcdef", description = "d", seen = 3 }]
tracking_id = [{ pattern = 'JY\d{10}', weight = 2 }]
[label_profile.extra]
on = true
[not_courier]
logos = [{ hash = "fedcba9876543210", kind = "strip" }]
since = "2.4"
[[order_id]]
pattern = '5\d{17}'
platform = "tiktok"
[[ship_by]]
caption = "Batas Kirim"
format = "%d-%m-%Y"
timezone = "Asia/Jakarta"
[packing_list]
text = ["Packing List"]
size = "A6"
[[stickers]]
name = "fragile"
[future]
mode = "fast"
"#;

#[test]
fn a_newer_minor_reads_and_its_unknown_keys_and_tables_are_passed_over() {
    let config = with_rule(
        "icon = \"star\"\n[[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\nicon = \"box\"\n\
         [[printers]]\nname = \"P\"\n[future]\nmode = 1\n",
    )
    .replace("3.0", "3.4");
    let workflows = loaded(NEWER_PARSER, &config);
    assert_eq!(workflows.couriers[0].name, "J&T Express");
    let profile = workflows.profile(&CourierCode::new("jnt"), "J&T").unwrap();
    assert_eq!(profile.logos[0].description, "d");
    assert!(profile.fitting("JY0000001234", None).is_some());
    assert!(workflows.knows_logo("fedcba9876543210"));
    assert_eq!(workflows.order_ids.len(), 1);
    assert_eq!(workflows.ship_by[0].format.source, "%d-%m-%Y");
    assert_eq!(workflows.packing_list_text, ["Packing List"]);
    assert_eq!(workflows.sort_rules[0].groups[0].code.as_str(), "Z");
    assert_eq!(
        unknown_rules_keys(NEWER_PARSER, &config),
        [],
        "a newer file names none"
    );

    // The same keys in a file of this version are named, each kept and not used.
    let same = NEWER_PARSER.replace("2.4", "2.0");
    let unknown: Vec<String> = (unknown_rules_keys(&same, CONFIG_HEAD).iter())
        .map(|(file, key)| format!("{file} {key}"))
        .collect();
    assert_eq!(unknown.len(), 13, "{unknown:#?}");
    assert!(
        unknown.contains(&"parser.toml line 11: label_profile[0].logos[0].seen".to_string()),
        "{unknown:#?}"
    );
}

#[test]
fn a_parser_of_1_x_that_reaches_the_loader_is_refused_with_the_way_out() {
    for parser in [
        PARSER_HEAD.replace("2.0", "1.0"),
        "schema = \"1.0\"\n[order_id]\nforms = ['5\\d{17}']\n[[courier_classifier]]\ncourier_code = 1\n".into(),
    ] {
        let error = load_workflows(&parser, CONFIG_HEAD).unwrap_err();
        assert_eq!((error.line, error.col), (1, 10), "{error}");
        assert_eq!(
            error.message,
            "format 1.0 is too old: this version of the app reads 2.x. The app migrates a 1.x file \
             when it starts"
        );
    }
}

#[test]
fn a_rule_is_on_unless_the_file_says_it_is_off() {
    let rest = "[[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n";
    let text = format!(
        "{}[[sort_rules]]\nname = \"promo\"\norder_by = []\nenabled = false\n{rest}",
        with_rule(rest)
    );
    let workflows = loaded(PARSER_HEAD, &text);
    let on: Vec<(&str, bool)> = workflows
        .sort_rules
        .iter()
        .map(|rule| (rule.name.as_str(), rule.enabled))
        .collect();
    assert_eq!(on, [("r", true), ("promo", false)]);
}

#[test]
fn every_check_names_its_line_and_column() {
    let group = |code: &str, name: &str, filter: &str| {
        format!("[[sort_rules.groups]]\ncode = \"{code}\"\nname = \"{name}\"\n{filter}")
    };
    let rest = group("Z", "Lainnya", "");
    let cases: Vec<Case> = vec![
        (
            "not TOML",
            In::Parser,
            "schema = ".into(),
            (1, 10),
            "string",
        ),
        (
            "a newer major",
            In::Parser,
            "schema = \"3.0\"\n".into(),
            (0, 0),
            "was saved by a newer version of the app. Update the app to open it.",
        ),
        (
            "a parser older than 1.0",
            In::Parser,
            "schema = \"0.9\"\n".into(),
            (1, 10),
            "format 0.9 is too old: this version of the app reads 2.x. The app migrates a 1.x file",
        ),
        (
            "a config of a newer major",
            In::Config,
            "schema = \"4.0\"\n".into(),
            (0, 0),
            "was saved by a newer version of the app. Update the app to open it.",
        ),
        (
            "an older major",
            In::Config,
            "schema = \"0.9\"\n".into(),
            (1, 10),
            "format 0.9 is too old: this version of the app reads 3.x",
        ),
        (
            "no version",
            In::Config,
            "schema = \"1\"\n".into(),
            (1, 10),
            "is not a version number (such as 3.0)",
        ),
        (
            "a bad courier code",
            In::Parser,
            "schema = \"2.0\"\n[[couriers]]\ncode = \"J&T\"\nname = \"x\"\n".into(),
            (3, 8),
            "small letters",
        ),
        (
            "a courier twice",
            In::Parser,
            format!("{PARSER_HEAD}[[couriers]]\ncode = \"jnt\"\nname = \"again\"\n"),
            (6, 8),
            "two couriers have the Courier ID \"jnt\"",
        ),
        (
            "a profile naming no courier",
            In::Parser,
            format!("{PARSER_HEAD}[[label_profile]]\nname = \"x\"\ncourier_code = \"sicepat\"\n"),
            (7, 16),
            "courier_code \"sicepat\" names no courier",
        ),
        (
            "a profile with no name",
            In::Parser,
            format!("{PARSER_HEAD}[[label_profile]]\nname = \" \"\ncourier_code = \"jnt\"\n"),
            (6, 8),
            "name: an empty text finds nothing",
        ),
        (
            "a profile name twice",
            In::Parser,
            format!("{PROFILE}[[label_profile]]\nname = \"j&t\"\ncourier_code = \"jnt\"\n"),
            (9, 8),
            "profile \"j&t\" of courier \"jnt\" twice",
        ),
        (
            "a bad hash",
            In::Parser,
            format!("{PROFILE}logos = [{{ hash = \"39B9\" }}]\n"),
            (8, 19),
            "16 lower-case hex",
        ),
        (
            "a bad tracking pattern",
            In::Parser,
            format!("{PROFILE}tracking_id = [{{ pattern = 'J[XY' }}]\n"),
            (8, 28),
            "pattern \"J[XY\" is not a valid regex: unclosed character class",
        ),
        (
            "a pattern an empty text fits",
            In::Parser,
            format!("{PROFILE}tracking_id = [{{ caption = \"Kode\", pattern = '\\d*' }}]\n"),
            (8, 46),
            "also matches empty text",
        ),
        (
            "an empty keyword",
            In::Parser,
            format!("{PROFILE}keywords = [\" \"]\n"),
            (8, 13),
            "keywords: an empty text finds nothing",
        ),
        (
            "a header image of a courier and of no courier",
            In::Parser,
            format!(
                "{PROFILE}logos = [{{ hash = \"0123456789abcdef\" }}]\n[not_courier]\n\
                 logos = [{{ hash = \"0123456789abcdef\" }}]\n"
            ),
            (10, 19),
            " · J&T and Not couriers. Remove it from one of them.",
        ),
        (
            "an Order ID pattern that is no regex",
            In::Parser,
            format!("{PARSER_HEAD}[[order_id]]\npattern = '\\d{{18'\n"),
            (6, 11),
            "is not a valid regex",
        ),
        (
            "an Order ID caption with no words",
            In::Parser,
            format!("{PARSER_HEAD}[[order_id]]\ncaption = \"\"\npattern = '\\d{{18}}'\n"),
            (6, 11),
            "caption: an empty text finds nothing",
        ),
        (
            "a ship-by format that reads no whole date",
            In::Parser,
            format!("{PARSER_HEAD}[[ship_by]]\ncaption = \"Batas\"\nformat = \"%d-%m\"\n"),
            (7, 10),
            "format \"%d-%m\" does not give a whole date",
        ),
        (
            "a ship-by rule with no format",
            In::Parser,
            format!("{PARSER_HEAD}[[ship_by]]\ncaption = \"Batas\"\n"),
            (5, 1),
            "missing field `format`",
        ),
        (
            "every sort rule off",
            In::Config,
            with_rule(&format!("enabled = false\n{rest}")),
            (4, 8),
            "Every sort rule is disabled",
        ),
        (
            "a group without a filter before the last",
            In::Config,
            with_rule(&format!("{}{rest}", group("A", "Sepatu", ""))),
            (7, 8),
            "Group A has no filter, but only the last group can have none.",
        ),
        (
            "a group code twice",
            In::Config,
            with_rule(&format!(
                "{}{}",
                group("Z", "One", "filter = 'items.any(name.contains(\"a\"))'\n"),
                group("z", "Two", "")
            )),
            (11, 8),
            "Two groups have the code z.",
        ),
        (
            "a group with no code",
            In::Config,
            with_rule(&group("", "Sepatu", "")),
            (7, 8),
            "Group Sepatu has no code. Type 1 to 3 letters or digits.",
        ),
        (
            "a group with no name",
            In::Config,
            with_rule(&format!("{}{rest}", group("A", " ", ""))),
            (8, 8),
            "Group A has no name.",
        ),
        (
            "a group name twice",
            In::Config,
            with_rule(&format!(
                "{}{}",
                group(
                    "A",
                    "Lainnya",
                    "filter = 'items.any(name.contains(\"a\"))'\n"
                ),
                group("Z", "lainnya", "")
            )),
            (12, 8),
            "Two groups are named lainnya.",
        ),
        (
            "a sort rule name twice",
            In::Config,
            with_rule(&format!(
                "{rest}[[sort_rules]]\nname = \"r\"\norder_by = []\n{rest}"
            )),
            (10, 8),
            "Two sort rules are named r.",
        ),
        (
            "an empty filter",
            In::Config,
            with_rule(&format!("{}{rest}", group("A", "Sepatu", "filter = ''\n"))),
            (9, 11),
            "Group A has no condition.",
        ),
        (
            "a bad group code",
            In::Config,
            with_rule(&group("ABCD", "Long", "")),
            (7, 8),
            "The group code \"ABCD\" must be 1 to 3 letters or digits.",
        ),
        (
            "a filter error, one line",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group("A", "Sepatu", "filter = 'courier has \"x\"'\n")
            )),
            (9, 19),
            "Group A: After courier, type one of these: ==, !=, .contains(",
        ),
        (
            "a filter error, on its second line",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group(
                    "A",
                    "Sepatu",
                    "filter = '''\nshop.contains(\"a\")\nand ship_by < \"14:00\"\n'''\n"
                )
            )),
            (11, 15),
            "Group A: Type a date in quotes, like ship_by < ",
        ),
        (
            "a CSV field in a filter",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group("A", "Sepatu", "filter = 'sku_id == \"1\"'\n")
            )),
            (9, 11),
            "Group A: There is no field \"sku_id\".",
        ),
        (
            "a courier filter naming no courier",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group("A", "Sepatu", "filter = 'courier != \"J&T Express\"'\n")
            )),
            (9, 11),
            "Group A: No courier has the ID \"J&T Express\".",
        ),
        (
            "a filter in the words of syntax 1",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group("A", "Sepatu", "filter = 'name contains \"a\"'\n")
            )),
            (9, 11),
            "Group A: \"name\" is a field of an item. Type it inside items.all( … ) or items.any( … ).",
        ),
        (
            "a courier's ID with a space",
            In::Config,
            with_rule(&format!(
                "{}{rest}",
                group("A", "Sepatu", "filter = 'not courier == \" jnt\"'\n")
            )),
            (9, 11),
            "Group A: No courier has the ID \" jnt\".",
        ),
        (
            "no sort_rule_syntax",
            In::Config,
            "schema = \"3.0\"\n".into(),
            (1, 10),
            "The line sort_rule_syntax = 2 is missing. Add it under schema.",
        ),
        (
            "a sort_rule_syntax too low",
            In::Config,
            "schema = \"3.0\"\nsort_rule_syntax = 1\n".into(),
            (2, 20),
            "sort_rule_syntax must be 2.",
        ),
        (
            "a sort_rule_syntax that is no number",
            In::Config,
            "schema = \"3.0\"\nsort_rule_syntax = \"2\"\n".into(),
            (2, 20),
            "sort_rule_syntax must be 2.",
        ),
        (
            "a newer sort_rule_syntax",
            In::Config,
            "schema = \"3.0\"\nsort_rule_syntax = 3\n".into(),
            (0, 0),
            "was saved by a newer version of the app. Update the app to open it.",
        ),
    ];
    for (what, which, text, (line, col), fragment) in cases {
        let (file, result) = match which {
            In::Parser => (PARSER_FILE, load_workflows(&text, BUNDLED_CONFIG)),
            In::Config => (CONFIG_FILE, load_workflows(PARSER_HEAD, &text)),
        };
        let error = result.expect_err(what);
        assert_eq!((error.line, error.col), (line, col), "{what}: {error}");
        assert!(error.message.contains(fragment), "{what}: {error}");
        let place = match line {
            0 => format!("{file} was "),
            _ => format!("{file}, line {line}, column {col}: "),
        };
        assert!(error.to_string().starts_with(&place), "{what}: {error}");
    }
}

/// A parser with one profile, its last key at line 7.
const PROFILE: &str = "schema = \"2.0\"
[[couriers]]
code = \"jnt\"
name = \"J&T Express\"
[[label_profile]]
name = \"J&T\"
courier_code = \"jnt\"
";

/// What a case of the test above holds: its name, the file it fails in, the text, the line and
/// column of the error and a fragment of its message.
type Case<'a> = (&'a str, In, String, (usize, usize), &'a str);

/// The file a check fails in.
enum In {
    Parser,
    Config,
}

#[test]
fn accounts_are_read_and_checked_like_the_screens_check_them() {
    let rest = with_rule("[[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\n");
    let rest = rest.strip_prefix(CONFIG_HEAD).unwrap();
    let config = |accounts: &str| format!("{CONFIG_HEAD}{accounts}{rest}");
    let listed = config(
        "[[accounts]]\nname = \"Toko Alfa\"\nshops = [\" Toko Alfa \", \"Toko Alfa Official\"]\n\
         [[accounts]]\nname = \"Toko Beta\"\n",
    );
    let workflows = loaded(PARSER_HEAD, &listed);
    let accounts: Vec<(&str, &[String])> = workflows
        .accounts
        .iter()
        .map(|account| (account.name.as_str(), account.shops.as_slice()))
        .collect();
    assert_eq!(
        accounts,
        [
            (
                "Toko Alfa",
                ["Toko Alfa".to_string(), "Toko Alfa Official".to_string()].as_slice()
            ),
            ("Toko Beta", [].as_slice())
        ]
    );
    let refused = [
        (
            "an account twice",
            "[[accounts]]\nname = \"A\"\n[[accounts]]\nname = \"a\"\n",
            (6, 8),
        ),
        (
            "a shop of two accounts",
            "[[accounts]]\nname = \"A\"\nshops = [\"Toko\"]\n[[accounts]]\nname = \"B\"\nshops = [\"toko\"]\n",
            (8, 10),
        ),
        (
            "a bad account name",
            "[[accounts]]\nname = \"A/B\"\n",
            (4, 8),
        ),
    ];
    for (what, accounts, (line, col)) in refused {
        let error = load_workflows(PARSER_HEAD, &config(accounts)).expect_err(what);
        assert_eq!((error.line, error.col), (line, col), "{what}: {error}");
    }
}

#[test]
fn the_spx_forms_read_both_layouts_and_nothing_else() {
    let workflows = load_bundled();
    let spx = workflows
        .profile(&CourierCode::new("spx"), "Default")
        .expect("an SPX profile");
    let fits = |id: &str| spx.fitting(id, None).is_some();
    assert!(fits("SPXID00000000001A"));
    assert!(fits("CM00000000001"));
    assert!(!fits("CM0000000001"));
    assert!(!fits("CM00000000001X"));
    assert!(!fits("SPXID00000000001"));
}

#[test]
fn a_config_without_a_sort_rule_stands_in_with_the_built_in_one() {
    let workflows = loaded(PARSER_HEAD, CONFIG_HEAD);
    let rule = workflows.sort_rule("default").expect("the built-in rule");
    assert!(rule.enabled && rule.groups.len() == 1);
    assert_eq!(rule.groups[0].code, "Z");
    assert!(rule.groups[0].filter.is_none());
}

#[test]
fn a_key_no_reader_knows_is_named_unless_the_file_is_newer() {
    let config =
        with_rule("[[sort_rules.groups]]\ncode = \"Z\"\nname = \"Lainnya\"\nicon = \"box\"\n");
    let parser = format!("{PARSER_HEAD}colour = \"red\"\n");
    let found: Vec<String> = unknown_rules_keys(&parser, &config)
        .iter()
        .map(|(file, key)| format!("{file} {key}"))
        .collect();
    assert_eq!(
        found,
        [
            "parser.toml line 5: couriers[0].colour",
            "config.toml line 9: sort_rules[0].groups[0].icon",
        ]
    );
    let newer = config.replace("3.0", "3.4");
    assert_eq!(unknown_rules_keys(PARSER_HEAD, &newer), []);
    // `packing-app.toml`, beside the program, has its own schema.
    let app = "schema = \"1.0\"\n";
    assert!(of_a_newer_version(&app.replace("1.0", "1.2")) && !of_a_newer_version(app));
    let newer_parser = parser.replace("2.0", "2.3");
    assert_eq!(unknown_rules_keys(&newer_parser, CONFIG_HEAD), []);
}

#[test]
fn an_account_keeps_the_keys_this_version_does_not_know_through_a_rename() {
    let config = format!(
        "{CONFIG_HEAD}[[accounts]]\nname = \"Toko Alfa\"\nshops = [\"Alfa\"]\ncolour = \"red\"\n\n\
         [[accounts]]\n# the second\nname = \"Toko Beta\"\nshops = []\nicon = \"b\"\n"
    );
    let account = |name: &str, shops: &[&str]| Account {
        name: name.into(),
        shops: shops.iter().map(|shop| shop.to_string()).collect(),
    };
    let renamed = [
        account("Toko Alfa Jaya", &["Alfa"]),
        account("Toko Beta", &["Beta"]),
    ];
    let (written, _) = write_accounts(PARSER_HEAD, &config, &renamed).unwrap();
    assert!(
        written.contains("name = \"Toko Alfa Jaya\"\nshops = [\"Alfa\"]\ncolour = \"red\""),
        "{written}"
    );
    assert!(
        written.contains("# the second\nname = \"Toko Beta\"\nshops = [\"Beta\"]\nicon = \"b\""),
        "{written}"
    );

    let added = [
        account("Toko Alfa", &["Alfa"]),
        account("Toko Beta", &[]),
        account("Toko Gama", &[]),
    ];
    let (written, _) = write_accounts(PARSER_HEAD, &config, &added).unwrap();
    assert_eq!(
        written.matches("colour").count() + written.matches("icon").count(),
        2,
        "{written}"
    );
    let deleted = [account("Toko Beta", &[])];
    let (written, _) = write_accounts(PARSER_HEAD, &config, &deleted).unwrap();
    assert!(
        !written.contains("colour") && written.contains("icon"),
        "{written}"
    );
}

const TWO_COURIERS: &str = "schema = \"2.0\"
[[couriers]]
code = \"jnt\"
name = \"J&T Express\"
[[couriers]]
code = \"jne\"
name = \"JNE\"
[[label_profile]]
name = \"Default\"
courier_code = \"jnt\"
";

#[test]
fn two_couriers_may_each_hold_a_profile_of_the_same_name() {
    let parser =
        format!("{TWO_COURIERS}[[label_profile]]\nname = \"Default\"\ncourier_code = \"jne\"\n");
    let workflows = loaded(&parser, CONFIG_HEAD);
    assert_eq!(workflows.profiles.len(), 2);
    for code in ["jnt", "jne"] {
        let profile = workflows
            .profile(&CourierCode::new(code), "Default")
            .unwrap();
        assert_eq!(profile.courier.as_str(), code);
    }
}

#[test]
fn a_courier_with_two_profiles_of_one_name_is_refused_at_the_second_name() {
    let parser = format!(
        "{TWO_COURIERS}[[label_profile]]\nname = \"Default\"\ncourier_code = \"jne\"\n\
         [[label_profile]]\nname = \"default\"\ncourier_code = \"jne\"\n"
    );
    let error = load_workflows(&parser, CONFIG_HEAD).unwrap_err();
    assert_eq!((error.line, error.col), (15, 8), "{error}");
    assert!(error.to_string().contains("twice"), "{error}");
}
