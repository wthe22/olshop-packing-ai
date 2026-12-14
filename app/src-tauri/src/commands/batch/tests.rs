//! The app over `packing-batch` on the repeat fixture: a batch read and saved shows the same Day
//! screen to a second copy of the app, and writes its day summary; Printed, amend and revert through the commands; the plan's
//! edits for this batch; the sort rule preselected and *used in batch n*; the logo prompt's answers;
//! the Repeated orders choices; the shop prompt; restore and the panel. Search is [`search`], the summary of several dates [`range`].
//!
//! Skipped with a message when `pdfium.dll` has not been downloaded (tools/get-pdfium.sh).

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::orders::{LogoAnswer, UnseenLogo};
use packing_engine::workflows::{CONFIG_FILE, PARSER_FILE};
use packing_store::{DateFiles, DateFolder};
use serde_json::{Value, json};
use testkit::{PdfiumGuard, TempDir, testdata, vendor_dir};

use super::logo::{answer_logo, read_pictures};
use super::read::{Reading, read_into_draft};
use super::repeats::RepeatChoices;
use super::save::save_draft;
use super::shops::answer_shop;
use super::views::{PlanEdit, PlanView, ReadResult, SaveResultView};
use super::{amend_start, checked, plan_view, resolve, sort_rules_of};
use crate::commands::day::read_again::{
    check_with_labels, fix_label_orders, migrate_one, read_again,
};
use crate::commands::day::{Mark, OpenView, mark, output_bytes, overview, ready_to_open, revert};
use crate::commands::panel::panel;
use crate::commands::rules::{
    RuleCardInput, check, new_rule, renamed, rule_card, rules_view, save_card, switched,
};
use crate::commands::start::{start_information, use_folder};
use crate::{AppState, settings};

const DAY: &str = "2026-10-08";
const GROUP_FILE: &str = "1-Z Lainnya x4.pdf";

/// A program folder whose first start chose its `data` folder, with an account for each shop of the
/// repeat fixture; the guard keeps this test the only one using PDFium.
fn started(tag: &str) -> Option<(TempDir, AppState, PdfiumGuard)> {
    vendor_dir()?;
    let guard = testkit::pdfium_lock();
    let program = TempDir::new(tag);
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join("data")).unwrap();
    settings::change_accounts(program.path(), |accounts| {
        accounts.extend([
            account("Toko Contoh", &["Toko Contoh"]),
            account("Toko Lain", &["Toko Lain"]),
        ]);
        Ok(())
    })
    .unwrap();
    overview(&state, DAY).unwrap();
    Some((program, state, guard))
}

fn account(name: &str, shops: &[&str]) -> Account {
    Account {
        name: name.into(),
        shops: shops.iter().map(|shop| shop.to_string()).collect(),
    }
}

fn date() -> Date {
    DAY.parse().unwrap()
}

fn inputs() -> Vec<PathBuf> {
    ["labels-repeat-1.pdf", "labels-repeat-2.pdf"]
        .iter()
        .map(|name| testdata(name))
        .collect()
}

fn read_with(state: &AppState, rule: &str) -> Result<ReadResult, String> {
    let reading = Reading {
        paths: inputs(),
        rule: rule.into(),
        redo: None,
        date: date(),
    };
    read_into_draft(state, reading, |_| {}).map_err(|stop| stop.message)
}

fn read(state: &AppState) -> ReadResult {
    read_with(state, "default").unwrap()
}

fn save(state: &AppState) -> SaveResultView {
    let saved = save_draft(state, false, &|_| {}).unwrap();
    assert!(saved.saved, "{:?} {:?}", saved.errors, saved.warnings);
    saved
}

fn day(state: &AppState) -> Value {
    serde_json::to_value(overview(state, DAY).unwrap()).unwrap()
}

fn skipped() {
    eprintln!("skipped: pdfium.dll not downloaded (tools/get-pdfium.sh)");
}

#[test]
fn a_saved_batch_shows_the_same_day_after_a_restart() {
    let Some((program, state, guard)) = started("app-save") else {
        return skipped();
    };
    assert_eq!(day(&state)["batches"], Value::Array(Vec::new()));
    let read = read(&state);
    assert_eq!((read.orders, read.total_orders, read.files), (4, 4, 2));
    let shown = serde_json::to_value(&read).unwrap();
    assert_eq!(
        shown["shop_orders"],
        json!([
            { "shop": "Toko Contoh", "orders": 3 },
            { "shop": "Toko Lain", "orders": 1 },
        ]),
        "the batch's orders by shop, the most first"
    );
    let inputs: Vec<(&Value, &Value, &Value)> = shown["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|input| (&input["name"], &input["orders"], &input["shops"]))
        .collect();
    assert_eq!(
        inputs,
        [
            (
                &json!("labels-repeat-1.pdf"),
                &json!(3),
                &json!(["Toko Contoh"])
            ),
            (
                &json!("labels-repeat-2.pdf"),
                &json!(2),
                &json!(["Toko Contoh", "Toko Lain"])
            ),
        ],
        "each input with the orders it holds a label of, a repeated one in both"
    );
    assert!(read.logos.is_empty());
    assert!(
        read.warnings
            .last()
            .is_some_and(|last| last.file.is_none() && last.text.contains("more than once")),
        "{:?}",
        read.warnings
    );
    assert_eq!(read.plan.rows[0].file_name, GROUP_FILE);
    let planned = serde_json::to_value(&read.plan.rows[0].runs).unwrap();

    let saved = save(&state);
    assert_eq!((saved.batch, saved.pdfs), (BatchId::new(1), 1));
    let shown = day(&state);
    let batch = &shown["batches"][0];
    assert_eq!(batch["pdfs"][0]["file"], GROUP_FILE);
    assert_eq!(
        batch["pdfs"][0]["runs"], planned,
        "the row's ▸ lists the Plan screen's contents"
    );
    assert!(!planned.as_array().unwrap().is_empty());
    assert!(
        batch.get("summary").is_none(),
        "no summary PDF: it is made from the records"
    );
    assert_eq!(batch["orders"], 4);
    let left_out = batch["left_out"].as_array().unwrap();
    assert_eq!(left_out.len(), 2);
    assert_eq!(left_out[0]["reason"], "repeat", "{left_out:?}");
    assert!(
        left_out[0]["kept_input"]
            .as_str()
            .unwrap()
            .starts_with("labels-repeat-"),
        "the copy kept names its input: {left_out:?}"
    );
    drop(state);
    let again = AppState::new(program.path().to_path_buf());
    start_information(&again).unwrap();
    assert_eq!(
        day(&again),
        shown,
        "the date's files alone give the same Day screen"
    );
    drop(guard);
}

#[test]
fn sent_printed_amend_and_revert_commit_the_date() {
    let Some((_program, state, _guard)) = started("app-amend") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let z = (BatchId::new(1), "Z");
    mark(&state, DAY, z, Mark::Printed, true).unwrap();
    assert_eq!(day(&state)["batches"][0]["pdfs"][0]["printed"], true);
    let sent = |on| mark(&state, DAY, z, Mark::Sent, on);
    sent(true).unwrap();
    let time = day(&state)["batches"][0]["pdfs"][0]["sent"].clone();
    assert!(
        time.as_str()
            .is_some_and(|time| time.len() == 5 && time.as_bytes()[2] == b':'),
        "sent at hh:mm: {time}"
    );
    sent(false).unwrap();
    assert_eq!(day(&state)["batches"][0]["pdfs"][0]["sent"], Value::Null);
    sent(true).unwrap();

    assert!(
        amend_start(&state, date(), BatchId::new(2), |_| {}).is_err(),
        "only the newest batch is amended"
    );
    let start = amend_start(&state, date(), BatchId::new(1), |_| {}).unwrap();
    assert_eq!(
        (start.batch, start.read.amend),
        (BatchId::new(1), Some(BatchId::new(1)))
    );
    assert_eq!(start.files.len(), 2);
    assert!(
        start
            .files
            .iter()
            .all(|f| Path::new(&f.path).starts_with(state.program()))
    );
    assert_eq!(save(&state).batch, BatchId::new(1));
    let amended = day(&state);
    assert_eq!(amended["batches"][0]["pdfs"][0]["printed"], false);
    assert_eq!(amended["batches"][0]["pdfs"][0]["sent"], Value::Null);

    assert!(revert(&state, DAY, BatchId::new(2), None).is_err());
    let picked = state.program().join("kept");
    let kept = revert(&state, DAY, BatchId::new(1), Some(picked.clone())).unwrap();
    let folder = PathBuf::from(kept.unwrap());
    assert_eq!(
        folder.parent(),
        Some(picked.as_path()),
        "a new folder in the one picked"
    );
    let copies: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        !copies.is_empty() && copies.iter().all(|name| name.starts_with("1 Input ")),
        "the label PDFs of the day, and nothing else: {copies:?}"
    );
    assert_eq!(day(&state)["batches"], Value::Array(Vec::new()));
}

fn edit(state: &AppState, edits: &[PlanEdit]) -> Result<PlanView, String> {
    state.with_draft(|open| {
        super::plan_view::apply_edits(open, edits)?;
        state.with_data(|data| {
            let day = data.open_day(open.date)?;
            Ok(plan_view::plan_view(
                open,
                day.files.day(),
                &crate::settings::workflows(state.program())?.1,
            ))
        })
    })
}

#[test]
fn a_one_off_group_skip_and_rename_change_this_batch_only() {
    let Some((_program, state, _guard)) = started("app-plan") else {
        return skipped();
    };
    read(&state);
    let added = edit(
        &state,
        &[
            PlanEdit::Add {
                at: 5,
                code: "S".into(),
                name: "Spion".into(),
                condition: "name contains \"spion\"".into(),
            },
            PlanEdit::Rename {
                index: 0,
                name: "Spion hari ini.pdf".into(),
            },
        ],
    )
    .unwrap();
    let counts: Vec<(&str, usize)> = added
        .rows
        .iter()
        .map(|row| (row.code.as_str(), row.orders))
        .collect();
    assert_eq!(counts, [("S", 2), ("Z", 2)], "added above the rest row");
    assert_eq!(added.rows[0].file_name, "Spion hari ini.pdf");

    let skipped = edit(
        &state,
        &[PlanEdit::SetSkipped {
            index: 0,
            skipped: true,
        }],
    )
    .unwrap();
    assert_eq!((skipped.rows[0].orders, skipped.rows[1].orders), (0, 4));

    let refused = PlanEdit::Add {
        at: 0,
        code: "X".into(),
        name: "Broken".into(),
        condition: "name contains".into(),
    };
    assert!(edit(&state, &[refused]).is_err());
    assert_eq!(
        edit(&state, &[]).unwrap().rows.len(),
        2,
        "the plan as before"
    );

    let saved = save(&state);
    assert_eq!(saved.pdfs, 1, "the skipped group writes no file");
}

#[test]
fn the_newest_batchs_rule_is_preselected_and_its_files_are_used_in_it() {
    let Some((program, state, _guard)) = started("app-rules") else {
        return skipped();
    };
    let second = "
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
    let config = program.path().join("data").join(CONFIG_FILE);
    let text = fs::read_to_string(&config).unwrap();
    fs::write(&config, format!("{text}{second}")).unwrap();
    let before = sort_rules_of(&state).unwrap();
    assert_eq!(before.rules, ["default", "harian"]);
    assert_eq!(
        before.preselected, "default",
        "no batch yet: the first rule"
    );
    assert!(
        read_with(&state, "nobody").is_err(),
        "a rule the file does not hold"
    );

    read_with(&state, "harian").unwrap();
    save(&state);
    assert_eq!(sort_rules_of(&state).unwrap().preselected, "harian");
    let files = checked(&state, &inputs(), None).unwrap();
    assert!(
        files
            .iter()
            .all(|file| file.used_in_batch == Some(BatchId::new(1)))
    );
    assert_eq!(files[0].pages, Some(6));

    overview(&state, "2026-10-09").unwrap();
    let next_day = sort_rules_of(&state).unwrap();
    assert_eq!(
        next_day.preselected, "harian",
        "a new date starts on the rule used last"
    );
    assert_eq!(next_day.last_used.as_deref(), Some("harian"));

    switched(&state, "harian", false).unwrap();
    let off = sort_rules_of(&state).unwrap();
    assert_eq!(off.rules, ["default"], "a rule that is off is not offered");
    assert_eq!(off.preselected, "default");
    assert_eq!(off.last_used.as_deref(), Some("harian"));
    assert!(
        switched(&state, "default", false).is_err(),
        "the only rule that is on stays on"
    );
    let view = serde_json::to_value(rules_view(&state).unwrap()).unwrap();
    assert_eq!(
        view["rules"],
        serde_json::json!([
            { "name": "default", "enabled": true },
            { "name": "harian", "enabled": false },
        ])
    );
    switched(&state, "harian", true).unwrap();

    let reading = Reading {
        paths: inputs(),
        rule: "default".into(),
        redo: None,
        date: "2026-10-09".parse().unwrap(),
    };
    read_into_draft(&state, reading, |_| {}).unwrap();
    assert_eq!(
        sort_rules_of(&state).unwrap().preselected,
        "default",
        "the Plan screen's Back keeps the rule just read"
    );
}

#[test]
fn a_logo_answer_is_remembered_in_the_rules_and_the_prompt_moves_on() {
    let Some((program, state, _guard)) = started("app-logo") else {
        return skipped();
    };
    read(&state);
    let unseen = |hash: &str| UnseenLogo {
        hash: hash.into(),
        appearance: None,
        pages: 1,
        order_ids: vec![OrderId::new("580000000000000101")],
    };
    state
        .with_draft(|open| {
            open.draft.unseen_logos = vec![unseen("0123456789abcdef"), unseen("fedcba9876543210")];
            open.pictures = state.with_worker(|worker| read_pictures(worker, &open.draft))?;
            Ok(())
        })
        .unwrap();

    let passed = answer_logo(&state, "fedcba9876543210", &LogoAnswer::Skip).unwrap();
    let asked: Vec<&str> = passed.logos.iter().map(|logo| logo.hash.as_str()).collect();
    assert_eq!(asked, ["0123456789abcdef"], "*I don't know* asks no more");
    assert_eq!(
        passed.logos[0].picture, None,
        "no page carries the made-up logo"
    );
    assert_eq!(passed.couriers[0], "J&T Express");
    let nobody = LogoAnswer::Courier {
        name: "Nobody".into(),
    };
    assert!(answer_logo(&state, "0123456789abcdef", &nobody).is_err());

    let jnt = LogoAnswer::Courier {
        name: "J&T Express".into(),
    };
    let named = answer_logo(&state, "0123456789abcdef", &jnt).unwrap();
    assert!(
        named.logos.is_empty(),
        "the copies were read again with the new rules"
    );
    answer_logo(&state, "fedcba9876543210", &LogoAnswer::NotCourier).unwrap();
    let rules = fs::read_to_string(program.path().join("data").join(PARSER_FILE)).unwrap();
    assert!(
        rules.contains("\"39b9b7b9f61d0e7f\", \"0123456789abcdef\""),
        "{rules}"
    );
    assert!(rules.contains("fedcba9876543210"));
}

#[test]
fn open_writes_a_deleted_group_pdf_again_from_the_dates_files() {
    let Some((program, state, _guard)) = started("app-open") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let output = program.path().join("data").join(DAY);
    let group = output.join(GROUP_FILE);
    fs::remove_file(&group).unwrap();
    let (path, view) = ready_to_open(&state, DAY, GROUP_FILE).unwrap();
    assert_eq!(
        (path.as_path(), view),
        (group.as_path(), OpenView::WrittenAgain)
    );
    assert!(group.is_file());
    assert_eq!(
        ready_to_open(&state, DAY, GROUP_FILE).unwrap().1,
        OpenView::Opened
    );
    let bytes = output_bytes(&state, DAY, GROUP_FILE).unwrap();
    assert_eq!(
        (bytes.len() as u64, &bytes[..5]),
        (fs::metadata(&group).unwrap().len(), &b"%PDF-"[..])
    );
    assert!(output_bytes(&state, DAY, "9 Summary.pdf").is_err());
    assert!(ready_to_open(&state, DAY, "..\\1-Z Lainnya x4.pdf").is_err());
    assert!(
        ready_to_open(&state, DAY, "1 Summary.pdf").is_err(),
        "a file no batch wrote is not written: no summary PDF"
    );
}

#[test]
fn the_panel_lists_the_dates_with_the_orders_of_the_months_shown() {
    let Some((program, state, _guard)) = started("app-panel") else {
        return skipped();
    };
    read(&state);
    save(&state);
    state.summaries().reset(program.path().join("data"));
    let shown = |months: &[&str]| {
        let months: Vec<String> = months.iter().map(ToString::to_string).collect();
        serde_json::to_value(panel(&state, &months).unwrap()).unwrap()
    };
    let saved_of = |shown: &Value| {
        let dates = shown["dates"].as_array().unwrap();
        dates.iter().find(|row| row["date"] == DAY).unwrap().clone()
    };
    assert_eq!(
        saved_of(&shown(&[]))["orders"],
        Value::Null,
        "a month not shown is not read"
    );
    let date = DAY.parse().unwrap();
    assert!(!state.summaries().with(|summaries| summaries.has_read(date)));
    let shown = shown(&[&DAY[..7]]);
    let dates = shown["dates"].as_array().unwrap();
    assert!(dates.iter().any(|row| row["today"] == true));
    let saved = saved_of(&shown);
    assert_eq!(saved["orders"], 4, "read from its day.toml");
    assert!(saved["folder"].as_str().unwrap().ends_with(DAY));
    let today = dates.iter().find(|row| row["today"] == true).unwrap();
    assert_eq!(
        today["folder"],
        Value::Null,
        "no folder before its first commit"
    );

    assert_eq!(
        panel(&state, &["Dec".to_string()]).err().as_deref(),
        Some("Not a month: Dec")
    );
    // A day.toml that cannot be opened, as a folder of that name: its month's list is refused.
    std::fs::create_dir_all(program.path().join("data/2026-09-01/day.toml")).unwrap();
    assert!(panel(&state, &["2026-09".to_string()]).is_err());
    assert!(
        panel(&state, &[DAY[..7].to_string()]).is_ok(),
        "another month still lists"
    );
}

#[test]
fn the_last_copies_are_kept_when_chosen_and_the_batch_saves() {
    let Some((_program, state, _guard)) = started("app-repeats") else {
        return skipped();
    };
    let first = serde_json::to_value(read(&state)).unwrap();
    let group = &first["repeats"]["groups"][0];
    assert_eq!(first["repeats"]["groups"].as_array().unwrap().len(), 1);
    assert_eq!(group["choice"]["kind"], "keep_first");
    assert_eq!(
        group["take_out"],
        serde_json::json!([{ "file": 2, "only_here": 1 }]),
        "file 1 holds a repeat with no copy elsewhere; file 2 also holds an order of its own"
    );

    let choices = |value: Value| -> RepeatChoices { serde_json::from_value(value).unwrap() };
    let wrong = choices(serde_json::json!({
        "groups": [],
        "by_hand": [{ "order_id": "580000000000000103", "copy": 0 }]
    }));
    assert!(
        resolve(&state, &wrong).is_err(),
        "a copy of another order is refused"
    );
    let by_hand = choices(serde_json::json!({
        "groups": [],
        "by_hand": [{ "order_id": "580000000000000103", "copy": 3 }]
    }));
    let chosen = serde_json::to_value(resolve(&state, &by_hand).unwrap()).unwrap();
    assert_eq!(chosen["repeats"]["groups"][0]["by_hand"], true);

    let last = choices(serde_json::json!({
        "groups": [{ "group": 1, "choice": { "kind": "keep_last" } }],
        "by_hand": []
    }));
    let resolved = serde_json::to_value(resolve(&state, &last).unwrap()).unwrap();
    let files = &resolved["repeats"]["groups"][0]["files"];
    assert_eq!(
        (files[0]["kept"].clone(), files[0]["left_out"].clone()),
        (1.into(), 2.into())
    );
    save(&state);
    let shown = day(&state);
    let left_out = shown["batches"][0]["left_out"].as_array().unwrap();
    let spion = left_out
        .iter()
        .find(|copy| copy["order_id"] == "580000000000000102")
        .unwrap();
    assert_eq!(
        (spion["page_start"].clone(), spion["kept_page"].clone()),
        (2.into(), 4.into()),
        "the first copy left out, the last kept"
    );
}

#[test]
fn a_repeat_left_out_whole_saves_with_none_of_its_copies() {
    let Some((_program, state, _guard)) = started("app-repeats-none") else {
        return skipped();
    };
    read(&state);
    let none: RepeatChoices = serde_json::from_value(serde_json::json!({
        "groups": [],
        "by_hand": [{ "order_id": "580000000000000102", "copy": null }]
    }))
    .unwrap();
    let resolved = serde_json::to_value(resolve(&state, &none).unwrap()).unwrap();
    let orders = resolved["repeats"]["groups"][0]["orders"]
        .as_array()
        .unwrap();
    let left = orders
        .iter()
        .find(|order| order["order_id"] == "580000000000000102")
        .unwrap();
    assert_eq!(left["kept"], Value::Null);
    save(&state);
    let shown = day(&state);
    let left_out = shown["batches"][0]["left_out"].as_array().unwrap();
    let copies: Vec<&Value> = left_out
        .iter()
        .filter(|copy| copy["order_id"] == "580000000000000102")
        .collect();
    assert_eq!(copies.len(), 2, "both copies left out");
    assert!(
        copies
            .iter()
            .all(|copy| copy["reason"] == "repeat_none_kept")
    );
}

#[test]
fn a_saved_sort_rule_keeps_the_files_comments_and_the_open_plan_follows_it() {
    let Some((program, state, _guard)) = started("app-rules") else {
        return skipped();
    };
    read(&state);
    let groups = |groups: Value| -> RuleCardInput {
        let order = serde_json::json!([
            { "field": "content_orders", "direction": "descending" },
            { "field": "order_content", "direction": "ascending" }
        ]);
        serde_json::from_value(serde_json::json!({ "label_order": order, "groups": groups }))
            .unwrap()
    };
    let spion = groups(serde_json::json!([
        { "code": "A", "name": "Spion", "filter": "name contains \"spion\"", "origin": null },
        { "code": "Z", "name": "Lainnya", "filter": null, "origin": 0 }
    ]));
    let checked = serde_json::to_value(check(&state, "default", &spion)).unwrap();
    assert_eq!(checked["general"], Value::Null, "{checked}");
    assert_eq!(
        checked["counts"],
        serde_json::json!([2, 2]),
        "the two spion orders, then the rest"
    );
    let broken = groups(serde_json::json!([
        { "code": "A", "name": "Spion", "filter": "name has \"spion\"", "origin": null },
        { "code": "Z", "name": "Lainnya", "filter": null, "origin": 0 }
    ]));
    let refused = serde_json::to_value(check(&state, "default", &broken)).unwrap();
    assert!(
        refused["errors"][0].is_string() && refused["counts"].is_null(),
        "{refused}"
    );

    save_card(&state, "default", &spion).unwrap();
    let file = fs::read_to_string(program.path().join("data").join(CONFIG_FILE)).unwrap();
    assert!(file.contains("# Sort rules: a batch is sorted by the rule chosen for it."));
    assert!(
        file.contains("filter = 'name contains \"spion\"'"),
        "{file}"
    );
    let plan = |state: &AppState| {
        state.with_draft(|open| {
            state.with_data(|data| {
                let day = data.open_day(open.date)?;
                Ok(plan_view::plan_view(
                    open,
                    day.files.day(),
                    &crate::settings::workflows(state.program())?.1,
                ))
            })
        })
    };
    let followed = plan(&state).unwrap();
    assert_eq!(
        followed.rows[0].code, "A",
        "the open plan follows the saved rule"
    );

    new_rule(&state, "harian", Some("default")).unwrap();
    renamed(&state, "default", "biasa").unwrap();
    let view = serde_json::to_value(rules_view(&state).unwrap()).unwrap();
    assert_eq!(
        view["rules"],
        serde_json::json!([
            { "name": "biasa", "enabled": true },
            { "name": "harian", "enabled": true },
        ])
    );
    assert_eq!(
        view["draft_rule"], "biasa",
        "the draft's rule takes the new name"
    );
    assert_eq!(plan(&state).unwrap().sort_rule, "biasa");
    let card = serde_json::to_value(rule_card(&state, "harian").unwrap()).unwrap();
    assert_eq!(card["groups"].as_array().unwrap().len(), 2);
}

mod custom;
mod range;
mod search;
mod shops;
mod summary;
mod tags;

#[test]
fn a_deleted_orders_csv_is_named_and_read_again_from_the_labels() {
    let Some((program, state, _guard)) = started("app-read-again") else {
        return skipped();
    };
    read(&state);
    save(&state);
    let csv = program.path().join("data").join(DAY).join("orders.csv");
    let written = fs::read(&csv).unwrap();
    fs::remove_file(&csv).unwrap();
    assert_eq!(
        day(&state)["files"]["files"],
        json!([{ "file": "orders.csv", "missing": true }])
    );
    let (steps, _) = std::sync::mpsc::channel();
    let checked = |state: &AppState| {
        serde_json::to_value(check_with_labels(state, DAY, steps.clone()).unwrap()).unwrap()
    };
    assert_eq!(
        checked(&state),
        json!({ "kind": "changed", "no_label_order": [], "problems": [], "old_format": null }),
        "its Day screen asks"
    );
    let done = serde_json::to_value(read_again(&state, DAY, steps.clone()).unwrap()).unwrap();
    assert_eq!(done, json!({ "written": true, "errors": [] }));
    let lines = |text: &str| text.lines().count();
    let again = fs::read_to_string(&csv).unwrap();
    assert_eq!(lines(&again), lines(&String::from_utf8(written).unwrap()));
    assert!(
        again.contains(",1000,5,"),
        "content IDs go on from order-contents.toml: {again}"
    );
    assert_eq!(day(&state)["files"]["files"], json!([]));
    assert_eq!(day(&state)["totals"]["orders"], 4);
    assert_eq!(
        checked(&state),
        json!({
            "kind": "read", "differences": [], "unknown": [], "no_label_order": [],
            "problems": [], "old_format": null
        }),
        "the orders are as their labels give them, and its batch has its label order"
    );
    fix_label_orders(&state, DAY).unwrap();
    assert_eq!(fs::read_to_string(&csv).unwrap(), again, "nothing to write");
    migrate_one(&state, DAY).unwrap();
    assert_eq!(
        fs::read_to_string(&csv).unwrap(),
        again,
        "written as it was"
    );
    assert_eq!(checked(&state)["old_format"], json!(null));
}

mod check_data;
