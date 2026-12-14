//! The sort rule chosen on the Plan screen and a plan changed for one batch, Check data's legacy
//! order written into the rules that hold none, and a read's stop named under its file, two files
//! with the same orders included.

use std::fs;

use packing_engine::ids::BatchId;
use packing_engine::label_order::{Direction, SortField, SortKey};
use packing_engine::workflows::CONFIG_FILE;
use testkit::testdata;

use super::super::plan_view::choose_rule;
use super::super::read::{Reading, read_into_draft};
use super::super::views::PlanEdit;
use super::{date, edit, read, save, skipped, started};
use crate::commands::batch::{amend_start, checked, sort_rules_of};
use crate::commands::rules::{legacy_orders, without_label_order};
use crate::settings;

const SECOND_RULE: &str = "
[[label_sort_rules]]
name = \"default\"

[[label_sort_rules.label_groups]]
code = \"Z\"
name = \"Lainnya\"

[[label_sort_rules]]
name = \"harian\"

[[label_sort_rules.label_groups]]
code = \"H\"
name = \"Harian\"
";

#[test]
fn a_changed_plan_is_saved_as_custom_and_is_not_the_rule_used_last() {
    let Some((program, state, _guard)) = started("app-custom") else {
        return skipped();
    };
    let config = program.path().join("data").join(CONFIG_FILE);
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, format!("{text}{SECOND_RULE}")).unwrap();
    let before = fs::read_to_string(&config).unwrap();

    let first = read(&state);
    assert_eq!(first.plan.sort_rule, "default");
    assert_eq!(first.plan.rules, ["default", "harian"]);

    let chosen = state
        .with_draft(|open| {
            let (_, workflows) = settings::workflows(state.program())?;
            choose_rule(open, &workflows, "harian")?;
            assert!(choose_rule(open, &workflows, "nobody").is_err());
            Ok(open
                .draft
                .plan
                .groups
                .iter()
                .map(|group| group.code.clone())
                .collect::<Vec<_>>())
        })
        .unwrap();
    assert_eq!(
        chosen,
        ["H"],
        "the plan is built again from the chosen rule"
    );

    let renamed = edit(
        &state,
        &[PlanEdit::Rename {
            index: 0,
            name: "Semua.pdf".into(),
        }],
    )
    .unwrap();
    assert_eq!(
        renamed.sort_rule, "harian",
        "a file name is not a change of the plan"
    );
    let moved = edit(&state, &[PlanEdit::MoveUp { index: 0 }]).unwrap();
    assert_eq!(moved.sort_rule, "harian", "a move that moves nothing");
    let ticked = edit(
        &state,
        &[PlanEdit::Add {
            at: 0,
            code: "S".into(),
            name: "Spion".into(),
            condition: "name contains \"spion\"".into(),
        }],
    )
    .unwrap();
    assert_eq!(ticked.sort_rule, "Custom - Batch 1");
    assert_eq!(ticked.from_rule.as_deref(), Some("harian"));

    save(&state);
    assert_eq!(
        fs::read_to_string(&config).unwrap(),
        before,
        "config.toml unchanged"
    );
    let after = sort_rules_of(&state).unwrap();
    assert_eq!(after.last_used, None, "a Custom batch is not a rule used");
    assert_eq!(after.preselected, "default");

    let amend = amend_start(&state, date(), BatchId::new(1), |_| {}).unwrap();
    assert_eq!(amend.read.plan.sort_rule, "Custom - Batch 1");
    let codes: Vec<&str> = amend
        .read
        .plan
        .rows
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert_eq!(
        codes,
        ["S", "H"],
        "the amend plans with the groups as saved"
    );
}

#[test]
fn a_label_order_changed_for_one_batch_is_custom_and_its_amend_keeps_it() {
    let Some((_program, state, _guard)) = started("app-label-order") else {
        return skipped();
    };
    let first = read(&state);
    assert_eq!(first.plan.sort_rule, "default");
    assert_eq!(
        first.plan.label_order,
        [],
        "the built-in rule prints as read"
    );
    let by_name = vec![SortKey::new(SortField::Name, Direction::Descending)];
    let same = edit(&state, &[PlanEdit::SetBatchOrder { order: Vec::new() }]).unwrap();
    assert_eq!(
        same.sort_rule, "default",
        "the rule's own order changes nothing"
    );
    let changed = edit(
        &state,
        &[
            PlanEdit::SetBatchOrder {
                order: by_name.clone(),
            },
            PlanEdit::SetGroupOrder {
                index: 0,
                order: Some(vec![SortKey::new(SortField::OrderId, Direction::Ascending)]),
            },
        ],
    )
    .unwrap();
    assert_eq!(changed.sort_rule, "Custom - Batch 1");
    assert_eq!(changed.label_order, by_name);
    assert!(changed.rows[0].label_order.is_some());
    assert!(
        edit(
            &state,
            &[PlanEdit::SetBatchOrder {
                order: [by_name.clone(), by_name.clone()].concat()
            }]
        )
        .is_err(),
        "an order with a field twice"
    );

    save(&state);
    let amend = amend_start(&state, date(), BatchId::new(1), |_| {}).unwrap();
    assert_eq!(amend.read.plan.sort_rule, "Custom - Batch 1");
    assert_eq!(
        amend.read.plan.label_order, by_name,
        "the amend sorts as saved"
    );
    assert_eq!(
        amend.read.plan.rows[0].label_order,
        Some(vec![SortKey::new(SortField::OrderId, Direction::Ascending)])
    );
}

#[test]
fn check_data_writes_the_legacy_order_into_the_rules_that_hold_none() {
    let Some((program, state, _guard)) = started("app-rule-orders") else {
        return skipped();
    };
    assert!(without_label_order(&state).unwrap().is_empty(), "no rule");
    let config = program.path().join("data").join(CONFIG_FILE);
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, format!("{text}{SECOND_RULE}")).unwrap();
    assert_eq!(without_label_order(&state).unwrap(), ["default", "harian"]);
    assert_eq!(
        read(&state).plan.label_order,
        legacy(),
        "until then, as before"
    );

    legacy_orders(&state).unwrap();
    assert!(without_label_order(&state).unwrap().is_empty());
    let written = fs::read_to_string(&config).unwrap();
    let line = "label_order = [\"content_orders desc\", \"order_content asc\"]";
    let lines = written.lines().filter(|text| *text == line).count();
    assert_eq!(lines, 2, "{written}");
    let (_, workflows) = settings::workflows(state.program()).unwrap();
    let orders: Vec<&[SortKey]> = workflows
        .sort_rules
        .iter()
        .map(|rule| rule.label_order.keys())
        .collect();
    assert_eq!(orders, [legacy(), legacy()], "each prints as before");
}

/// The order of a rule whose file has none, until Check data writes it in.
fn legacy() -> Vec<SortKey> {
    vec![
        SortKey::new(SortField::ContentOrders, Direction::Descending),
        SortKey::new(SortField::OrderContent, Direction::Ascending),
    ]
}

#[test]
fn a_stop_names_every_problem_of_every_file_at_once_and_leaves_no_draft() {
    let Some((program, state, _guard)) = started("app-stop") else {
        return skipped();
    };
    read(&state);
    let broken = program.path().join("broken.pdf");
    std::fs::write(&broken, b"not a PDF").unwrap();
    let plain = testdata("labels-plain.pdf");
    let paths = vec![plain.clone(), broken.clone()];
    let listed = checked(&state, &paths, None).unwrap();
    let pages: Vec<Option<u16>> = listed.iter().map(|file| file.pages).collect();
    assert_eq!(
        pages,
        [Some(3), None],
        "a file that does not open is listed without pages"
    );

    let reading = Reading {
        paths,
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let Err(stop) = read_into_draft(&state, reading, |_| {}) else {
        panic!("a file of plain labels reads");
    };
    let shown = serde_json::to_value(&stop).unwrap();
    assert_eq!(
        shown["problems"],
        serde_json::json!([
            { "path": broken.display().to_string(), "pages": [], "kind": "not_pdf" },
            { "path": plain.display().to_string(), "pages": [1, 2, 3], "kind": "no_slip" },
        ]),
        "{}",
        stop.message
    );
    assert!(
        state.with_draft(|_| Ok(())).is_err(),
        "the draft of the earlier read is not left to be saved"
    );
}

#[test]
fn two_files_with_the_same_orders_stop_the_read_each_naming_the_other() {
    let Some((_program, state, _guard)) = started("app-reprint") else {
        return skipped();
    };
    let first = testdata("labels-repeat-1.pdf");
    let second = testdata("labels-repeat-2.pdf");
    let reprint = testdata("labels-reprint.pdf");
    let path = |file: &std::path::Path| file.display().to_string();
    let reading = Reading {
        paths: vec![first, second.clone(), reprint.clone()],
        rule: "default".into(),
        redo: None,
        date: date(),
    };
    let Err(stop) = read_into_draft(&state, reading, |_| {}) else {
        panic!("a file printed again reads");
    };
    assert_eq!(
        serde_json::to_value(&stop).unwrap()["problems"],
        serde_json::json!([
            { "path": path(&second), "pages": [], "kind": "same_orders", "orders": 2, "others": [path(&reprint)] },
            { "path": path(&reprint), "pages": [], "kind": "same_orders", "orders": 2, "others": [path(&second)] },
        ]),
        "{}",
        stop.message
    );
    assert!(state.with_draft(|_| Ok(())).is_err(), "nothing to save");
}
