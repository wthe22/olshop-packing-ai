//! The Sort rules screen's edits of `config.toml`: the owner's comments stay, an
//! unchanged filter keeps its text, the groups are written in the screen's order, and an edit that
//! fails a check changes nothing.

use packing_engine::label_order::LabelOrder;
use packing_engine::workflows::{
    BUNDLED_CONFIG, BUNDLED_PARSER, EditError, GroupEdit, NewRule, RuleEdit, Workflows, add_rule,
    delete_rule, load_workflows, rename_rule, set_rule_enabled, write_rule,
};

const HARIAN: &str = r#"
[[sort_rules]]
name = "default"
order_by = []

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"

# The rule for the usual days.
[[sort_rules]]
name = "harian"
order_by = []

# Shoes first: they go out with the first pickup.
[[sort_rules.groups]]
code = "A"
name = "Sepatu"
filter = 'items.any(name.contains("sepatu"))'

[[sort_rules.groups]]
code = "B"
name = "Spion & Knalpot"
filter = '''
not items.any(name.contains("sepatu"))
and items.any(name.contains("spion") or name.contains("knalpot"))
'''

[[sort_rules.groups]]
code = "Z"
name = "Lainnya"
"#;

fn file() -> String {
    format!("{BUNDLED_CONFIG}{HARIAN}")
}

fn group(code: &str, name: &str, filter: Option<&str>, origin: Option<usize>) -> GroupEdit {
    GroupEdit {
        code: code.into(),
        name: name.into(),
        filter: filter.map(Into::into),
        label_order: None,
        origin,
    }
}

/// The rule's groups written with the default label order.
fn write_groups(
    text: &str,
    rule: &str,
    groups: &[GroupEdit],
) -> Result<(String, Workflows), EditError> {
    let card = RuleEdit {
        label_order: LabelOrder::legacy(),
        groups: groups.to_vec(),
    };
    write_rule(BUNDLED_PARSER, text, rule, &card)
}

fn codes(workflows: &Workflows, rule: &str) -> Vec<String> {
    let rule = workflows.sort_rule(rule).unwrap();
    rule.groups.iter().map(|group| group.code.clone()).collect()
}

#[test]
fn a_rules_groups_are_written_in_order_with_comments_and_unchanged_filters_kept() {
    let text = file();
    let b_filter = load_workflows(BUNDLED_PARSER, &text)
        .unwrap()
        .sort_rule("harian")
        .unwrap()
        .groups[1]
        .filter
        .clone()
        .unwrap()
        .text;
    let groups = [
        group("B", "Spion", Some(&b_filter), Some(1)),
        group(
            "A",
            "Sepatu",
            Some("items.any(name.contains(\"sepatu\") or name.contains(\"sandal\"))"),
            Some(0),
        ),
        group("C", "Jok", Some("items.any(name.contains(\"jok\"))"), None),
        group("Z", "Lainnya", None, Some(2)),
    ];
    let (written, workflows) = write_groups(&text, "harian", &groups).unwrap();
    assert_eq!(codes(&workflows, "harian"), ["B", "A", "C", "Z"]);
    assert_eq!(
        codes(&workflows, "default"),
        ["Z"],
        "another rule is untouched"
    );
    assert!(written.contains("# The rule for the usual days."));
    assert!(
        written.contains(
            "# Shoes first: they go out with the first pickup.\n[[sort_rules.groups]]\ncode = \"A\""
        ),
        "{written}"
    );
    assert!(
        written.contains("filter = '''\nnot items.any(name.contains(\"sepatu\"))\nand items.any("),
        "an unchanged filter keeps its lines"
    );
    assert!(
        written.contains(
            "filter = 'items.any(name.contains(\"sepatu\") or name.contains(\"sandal\"))'"
        ),
        "a changed one is one literal line"
    );
    assert!(written.contains("name = \"Spion\""));
    assert!(
        written.find("code = \"B\"").unwrap() < written.find("code = \"A\"").unwrap(),
        "{written}"
    );
    let as_written: Vec<GroupEdit> = groups
        .iter()
        .enumerate()
        .map(|(at, group)| GroupEdit {
            origin: Some(at),
            ..group.clone()
        })
        .collect();
    let (again, _) = write_groups(&written, "harian", &as_written).unwrap();
    assert_eq!(
        again, written,
        "writing the same groups again changes nothing"
    );
}

#[test]
fn a_rule_is_added_renamed_and_deleted_and_the_last_one_stays() {
    let text = file();
    let (added, workflows) = add_rule(BUNDLED_PARSER, &text, "ramadhan", NewRule::Empty).unwrap();
    assert_eq!(codes(&workflows, "ramadhan"), ["Z"]);
    let (copied, workflows) =
        add_rule(BUNDLED_PARSER, &added, "lebaran", NewRule::CopyOf("harian")).unwrap();
    assert_eq!(codes(&workflows, "lebaran"), ["A", "B", "Z"]);
    assert!(
        copied.contains("# The rule for the usual days."),
        "the copy leaves the original's comment where it is"
    );
    let (renamed, workflows) =
        rename_rule(BUNDLED_PARSER, &copied, "lebaran", "idul fitri").unwrap();
    assert!(workflows.sort_rule("lebaran").is_none());
    assert_eq!(codes(&workflows, "idul fitri"), ["A", "B", "Z"]);
    let (deleted, workflows) = delete_rule(BUNDLED_PARSER, &renamed, "ramadhan").unwrap();
    assert!(workflows.sort_rule("ramadhan").is_none());
    assert!(deleted.contains("# The rule for the usual days."));

    assert_eq!(
        delete_rule(BUNDLED_PARSER, BUNDLED_CONFIG, "default").unwrap_err(),
        EditError::LastRule
    );
    assert_eq!(
        rename_rule(BUNDLED_PARSER, &text, "minggu", "x").unwrap_err(),
        EditError::NoRule("minggu".into())
    );
    assert_eq!(
        add_rule(BUNDLED_PARSER, &text, "Custom - Batch 3", NewRule::Empty).unwrap_err(),
        EditError::CustomName,
        "the name of a plan changed for one batch"
    );
    assert_eq!(
        rename_rule(BUNDLED_PARSER, &text, "harian", " custom-harian").unwrap_err(),
        EditError::CustomName
    );
    let (renamed_custom, _) =
        rename_rule(BUNDLED_PARSER, &text, "harian", "Custom Parts - Lebaran").unwrap();
    assert!(
        renamed_custom.contains("Custom Parts - Lebaran"),
        "Custom without a dash is a name"
    );
    match add_rule(BUNDLED_PARSER, &text, "harian", NewRule::Empty).unwrap_err() {
        EditError::Check(error) => assert_eq!(error.message, "Two sort rules are named harian."),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_rule_is_switched_off_and_on_and_one_always_stays_on() {
    let text = file();
    let on = |workflows: &Workflows, rule: &str| workflows.sort_rule(rule).unwrap().enabled;

    let (off, workflows) = set_rule_enabled(BUNDLED_PARSER, &text, "default", false).unwrap();
    assert!(!on(&workflows, "default"));
    assert!(on(&workflows, "harian"));
    assert!(
        off.contains("name = \"default\"\norder_by = []\nenabled = false\n"),
        "{off}"
    );
    assert!(off.contains("# The rule for the usual days."));
    assert_eq!(codes(&workflows, "default"), ["Z"], "its groups stay");

    assert_eq!(
        set_rule_enabled(BUNDLED_PARSER, &off, "harian", false).unwrap_err(),
        EditError::LastOn
    );
    assert_eq!(
        delete_rule(BUNDLED_PARSER, &off, "harian").unwrap_err(),
        EditError::LastOn
    );
    let (copied, workflows) =
        add_rule(BUNDLED_PARSER, &off, "promo", NewRule::CopyOf("default")).unwrap();
    assert!(on(&workflows, "promo"), "a copy starts on");
    let (_, workflows) = delete_rule(BUNDLED_PARSER, &copied, "default").unwrap();
    assert!(
        workflows.sort_rule("default").is_none(),
        "a rule that is off can go"
    );

    let (again, workflows) = set_rule_enabled(BUNDLED_PARSER, &off, "default", true).unwrap();
    assert!(on(&workflows, "default"));
    assert!(
        !again.contains("name = \"default\"\nenabled"),
        "on is written as no key at all"
    );
    assert_eq!(
        set_rule_enabled(BUNDLED_PARSER, &text, "minggu", true).unwrap_err(),
        EditError::NoRule("minggu".into())
    );
}

#[test]
fn an_edit_that_fails_a_check_names_its_place_and_returns_nothing() {
    let text = file();
    let rest_not_last = [
        group("Z", "Lainnya", None, Some(2)),
        group(
            "A",
            "Sepatu",
            Some("items.any(name.contains(\"sepatu\"))"),
            Some(0),
        ),
    ];
    match write_groups(&text, "harian", &rest_not_last).unwrap_err() {
        EditError::Check(error) => {
            assert!(
                error
                    .message
                    .contains("has no filter, but only the last group"),
                "{error}"
            );
            assert!(error.line > 0, "{error}");
        }
        other => panic!("{other:?}"),
    }
    let bad_filter = [
        group("A", "Sepatu", Some("name has \"x\""), Some(0)),
        group("Z", "Lainnya", None, Some(2)),
    ];
    assert!(matches!(
        write_groups(&text, "harian", &bad_filter),
        Err(EditError::Check(_))
    ));
}
