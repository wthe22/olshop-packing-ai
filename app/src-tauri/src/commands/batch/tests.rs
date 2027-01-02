//! The app over `packing-batch` on the repeat fixture: a batch read and saved shows the same Day
//! screen to a second copy of the app, and writes its day summary; Printed, amend and revert through the commands; the plan's
//! edits for this batch; the sort rule preselected and *used in batch n*; the logo prompt's answers;
//! the shop prompt; restore and the panel. Search is [`search`], the summary of several dates [`range`].

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::orders::{LogoAnswer, UnseenLogo};
use packing_engine::workflows::{CONFIG_FILE, PARSER_FILE};
use serde_json::{Value, json};
use testkit::{PdfiumGuard, TempDir, testdata};

use super::logo::{answer_logo, draw_new_pictures, read_pictures};
use super::read::{Reading, read_into_draft};
use super::save::save_draft;
use super::shops::answer_shop;
use super::views::{PlanEdit, PlanView, ReadResult, SaveResultView};
use super::{amend_start, checked, plan_view, sort_rules_of};
use crate::commands::day::check::{check_with_labels, fix, migrate_one};
use crate::commands::day::{
    GroupMark, Mark, OpenView, ShownBatch, mark, output_bytes, overview, ready_to_open, revert,
};
use crate::commands::panel::panel;
use crate::commands::rules::{
    RuleCardInput, check, new_rule, renamed, rule_card, rules_view, save_card, switched,
};
use crate::commands::start::{start_information, use_folder};
use crate::testing::revert_shown;
use crate::{AppState, settings};

const DAY: &str = "2026-10-08";
const GROUP_FILE: &str = "1-Z Lainnya x4.pdf";

/// A program folder whose first start chose its `data` folder, with an account for each shop of the
/// repeat fixture; the guard keeps this test the only one using PDFium.
fn started(tag: &str) -> (TempDir, AppState, PdfiumGuard) {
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
    (program, state, guard)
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
        first: Vec::new(),
        rule: rule.into(),
        redo: None,
        date: date(),
        left: None,
    };
    read_into_draft(state, reading, |_| {}, &|_| {}).map_err(|stop| stop.message)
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

#[test]
fn a_saved_batch_shows_the_same_day_after_a_restart() {
    let (program, state, guard) = started("app-save");
    assert_eq!(day(&state)["batches"], Value::Array(Vec::new()));
    let read = read(&state);
    assert_eq!((read.orders, read.already_saved), (4, 0));
    let shown = serde_json::to_value(&read).unwrap();
    assert_eq!(
        shown["batch_shops"],
        json!(["Toko Contoh", "Toko Lain"]),
        "the batch's shops by name"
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
    let report = serde_json::to_value(&read.report).unwrap();
    assert!(
        (report["summary"].as_array().unwrap().iter()).any(|line| line["kind"] == "repeats"),
        "the repeat is counted: {report}"
    );
    let repeat_rows = (report["files"].as_array().unwrap().iter())
        .flat_map(|file| file["rows"].as_array().unwrap())
        .filter(|row| row["what"][0]["kind"] == "repeat")
        .count();
    assert!(repeat_rows > 0, "and listed under its file: {report}");
    assert_eq!(read.plan.rows[0].file_name, GROUP_FILE);
    let planned = serde_json::to_value(&read.plan.rows[0].runs).unwrap();

    let saved = save(&state);
    assert_eq!((saved.batch, saved.pdfs), (BatchId::new(1), 1));
    let shown = day(&state);
    let batch = &shown["batches"][0];
    assert_eq!(batch["pdfs"][0]["file"], GROUP_FILE);
    assert_eq!(
        batch["pdfs"][0]["pages"], 5,
        "4 orders, one of them a 2-page label"
    );
    assert_eq!(
        batch["pdfs"][0]["runs"], planned,
        "the row's ▸ lists the Plan screen's contents"
    );
    let items = planned[0]["items"].as_array().unwrap();
    assert!(items[0]["name"].is_string() && items[0]["quantity"].is_number());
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
    let (_program, state, _guard) = started("app-amend");
    read(&state);
    save(&state);
    let z = |mark| GroupMark {
        batch: BatchId::new(1),
        group: "Z",
        mark,
    };
    mark(&state, DAY, z(Mark::Printed), true).unwrap();
    assert_eq!(day(&state)["batches"][0]["pdfs"][0]["printed"], true);
    let sent = |on| mark(&state, DAY, z(Mark::Sent), on);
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

    assert!(revert_shown(&state, DAY, BatchId::new(2), None).is_err());
    let earlier = ShownBatch {
        batch: BatchId::new(1),
        saved_at: "2026-10-07T09:00:00+07:00".into(),
    };
    let refused = revert(&state, DAY, &earlier, None).unwrap_err();
    assert!(refused.contains("Batch 1 was not reverted"), "{refused}");
    assert_eq!(
        day(&state),
        amended,
        "an amend made since is not reverted unseen"
    );
    let picked = state.program().join("kept");
    let kept = revert_shown(&state, DAY, BatchId::new(1), Some(picked.clone())).unwrap();
    let folder = PathBuf::from(kept.folder.unwrap());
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
                &day.folder,
                day.files.day(),
                &crate::settings::workflows(state.program())?.1,
            ))
        })
    })
}

#[test]
fn a_group_unticked_changes_this_batch_only() {
    let (_program, state, _guard) = started("app-plan");
    read(&state);
    let unticked = edit(
        &state,
        &[PlanEdit::SetSkipped {
            index: 0,
            skipped: true,
        }],
    )
    .unwrap();
    let counts: Vec<(&str, usize)> = unticked
        .rows
        .iter()
        .map(|row| (row.code.as_str(), row.orders))
        .collect();
    assert_eq!(
        counts,
        [("Z", 0), ("?", 4)],
        "the rest's orders go to ? Uncategorised"
    );

    let refused = PlanEdit::SetSkipped {
        index: 9,
        skipped: true,
    };
    assert!(edit(&state, &[refused]).is_err());
    assert_eq!(
        edit(&state, &[]).unwrap().rows.len(),
        2,
        "the plan as before"
    );

    let saved = save(&state);
    assert_eq!(saved.pdfs, 1, "the unticked group writes no file");
}

#[test]
fn the_newest_batchs_rule_is_preselected_and_its_files_are_used_in_it() {
    let (program, state, _guard) = started("app-rules");
    let second = "
[[sort_rules]]
name = \"default\"
order_by = []

[[sort_rules.groups]]
code = \"Z\"
name = \"Lainnya\"

[[sort_rules]]
name = \"harian\"
order_by = []

[[sort_rules.groups]]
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
    let files = checked(&state, date(), &inputs(), None).unwrap();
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
        first: Vec::new(),
        rule: "default".into(),
        redo: None,
        date: "2026-10-09".parse().unwrap(),
        left: None,
    };
    read_into_draft(&state, reading, |_| {}, &|_| {}).unwrap();
    assert_eq!(
        sort_rules_of(&state).unwrap().preselected,
        "default",
        "the Plan screen's Back keeps the rule just read"
    );
}

#[test]
fn a_logo_an_answer_brings_up_gets_its_pictures_and_those_drawn_stay() {
    let (_program, state, _guard) = started("app-logo-new");
    read(&state);
    let unseen = |hash: &str| UnseenLogo {
        hash: hash.into(),
        appearance: None,
        pages: 1,
        order_ids: vec![OrderId::new("580000000000000101")],
    };
    let drawn = state
        .with_draft(|open| {
            open.draft.unseen_logos = vec![unseen("0123456789abcdef"), unseen("fedcba9876543210")];
            let before = crate::Pictures {
                logo: Some("drawn before".into()),
                page: None,
            };
            open.pictures = [("0123456789abcdef".to_string(), before)].into();
            draw_new_pictures(&state, open);
            Ok(open.pictures.clone())
        })
        .unwrap();
    assert_eq!(drawn.len(), 2, "the logo the read brought up is drawn");
    assert_eq!(
        drawn["0123456789abcdef"].logo.as_deref(),
        Some("drawn before"),
        "one drawn before is kept"
    );
    assert!(drawn.contains_key("fedcba9876543210"));
}

#[test]
fn a_logo_answer_is_remembered_in_the_rules_and_i_dont_know_writes_nothing() {
    let (program, state, _guard) = started("app-logo");
    read(&state);
    let unseen = |hash: &str| UnseenLogo {
        hash: hash.into(),
        appearance: None,
        pages: 1,
        order_ids: vec![OrderId::new("580000000000000101")],
    };
    state
        .with_draft(|open| {
            open.draft.unseen_logos = vec![
                unseen("0123456789abcdef"),
                unseen("fedcba9876543210"),
                unseen("1111111111111111"),
            ];
            open.pictures = state.with_worker(|worker| read_pictures(worker, &open.draft))?;
            Ok(())
        })
        .unwrap();

    let passed = answer_logo(&state, "fedcba9876543210", &LogoAnswer::Skip).unwrap();
    let asked: Vec<&str> = passed.logos.iter().map(|logo| logo.hash.as_str()).collect();
    assert_eq!(
        asked,
        ["0123456789abcdef", "fedcba9876543210", "1111111111111111"],
        "*I don't know* leaves the problem"
    );
    assert_eq!(
        passed.logos[0].picture, None,
        "no page carries the made-up logo"
    );
    assert_eq!(passed.couriers[0], "J&T Express");
    assert_eq!(passed.profiles[0].name, "Default");
    assert_eq!(passed.profiles[0].courier, "jnt-express");
    assert_eq!(passed.profiles[0].courier_name, "J&T Express");
    let grab = passed.profiles.last().unwrap();
    assert_eq!(
        (grab.courier.as_str(), grab.name.as_str()),
        ("grab", "Default"),
        "Grab has no profile: offered last, under the one an answer makes"
    );
    let nobody = LogoAnswer::Profile {
        courier: "jnt-express".into(),
        name: "Nobody".into(),
    };
    assert!(answer_logo(&state, "0123456789abcdef", &nobody).is_err());

    let jnt = LogoAnswer::Profile {
        courier: "jnt-express".into(),
        name: "Default".into(),
    };
    let named = answer_logo(&state, "0123456789abcdef", &jnt).unwrap();
    assert!(
        named.logos.is_empty(),
        "the copies were read again with the new rules"
    );
    answer_logo(&state, "fedcba9876543210", &LogoAnswer::NotCourier).unwrap();
    let grab = LogoAnswer::Profile {
        courier: "grab".into(),
        name: "Default".into(),
    };
    let made = answer_logo(&state, "1111111111111111", &grab).unwrap();
    assert!(made.profiles.iter().any(|p| p.courier == "grab"));
    let again = LogoAnswer::Profile {
        courier: "grab".into(),
        name: "Default 2".into(),
    };
    assert!(
        answer_logo(&state, "1111111111111111", &again).is_err(),
        "a courier with a profile is answered by that profile's name"
    );
    let rules = fs::read_to_string(program.path().join("data").join(PARSER_FILE)).unwrap();
    let grab_profile =
        "name = \"Default\"\ncourier_code = \"grab\"\nlogos = [{ hash = \"1111111111111111\" }]";
    assert!(rules.contains(grab_profile), "{rules}");
    assert!(rules.contains("{ hash = \"0123456789abcdef\" }"), "{rules}");
    assert!(rules.contains("fedcba9876543210"));
}

#[test]
fn open_writes_a_deleted_group_pdf_again_from_the_dates_files() {
    let (program, state, _guard) = started("app-open");
    read(&state);
    save(&state);
    let output = program.path().join("data").join(DAY);
    let group = output.join(GROUP_FILE);
    fs::remove_file(&group).unwrap();
    let (path, view) = ready_to_open(&state, DAY, GROUP_FILE).unwrap();
    assert_eq!(
        (path.as_path(), view),
        (
            group.as_path(),
            OpenView::WrittenAgain {
                after_save: Vec::new()
            }
        )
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
    let refused = ready_to_open(&state, DAY, "1 Summary.pdf").unwrap_err();
    assert!(
        refused.starts_with(
            "1 Summary.pdf is not in the data folder and could not be created again. "
        ),
        "a file no batch wrote is not written, and the message says why after the file: {refused}"
    );
}

#[test]
fn the_panel_lists_the_dates_with_the_orders_of_the_months_shown() {
    let (program, state, _guard) = started("app-panel");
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
fn a_saved_sort_rule_keeps_the_files_comments_and_the_open_plan_follows_it() {
    let (program, state, _guard) = started("app-rules");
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
        { "code": "A", "name": "Spion", "filter": "items.any(name.contains(\"spion\"))", "origin": null },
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
        { "code": "A", "name": "Spion", "filter": "shop has \"spion\"", "origin": null },
        { "code": "Z", "name": "Lainnya", "filter": null, "origin": 0 }
    ]));
    let refused = serde_json::to_value(check(&state, "default", &broken)).unwrap();
    assert!(
        refused["errors"][0].is_string() && refused["counts"].is_null(),
        "{refused}"
    );
    assert_eq!(
        refused["general"],
        "Group A: After shop, type one of these: ==, !=, .contains(\"…\"), .starts_with(\"…\").",
        "without a place in the file"
    );

    save_card(&state, "default", &spion).unwrap();
    let file = fs::read_to_string(program.path().join("data").join(CONFIG_FILE)).unwrap();
    assert!(file.contains("# Sort rules: a batch is sorted by the rule chosen for it."));
    assert!(
        file.contains("filter = 'items.any(name.contains(\"spion\"))'"),
        "{file}"
    );
    let plan = |state: &AppState| {
        state.with_draft(|open| {
            state.with_data(|data| {
                let day = data.open_day(open.date)?;
                Ok(plan_view::plan_view(
                    open,
                    &day.folder,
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

mod again;
mod custom;
mod disabled;
mod interrupted;
mod other_date;
mod questions;
mod range;
mod reminders;
mod repeats;
mod reprint;
mod saved;
mod search;
mod shops;
mod summary;
mod two_orders;

#[test]
fn a_deleted_pages_csv_stops_every_change_and_fix_writes_what_the_labels_give() {
    let (program, state, _guard) = started("app-fix");
    read(&state);
    save(&state);
    let csv = program
        .path()
        .join("data")
        .join(DAY)
        .join("label-pages.csv");
    let written = fs::read_to_string(&csv).unwrap();
    fs::remove_file(&csv).unwrap();
    assert_eq!(
        day(&state)["files"],
        json!({ "files": [{ "file": "label-pages.csv", "missing": true }], "read_only": false, "writable": false })
    );
    let (steps, _) = std::sync::mpsc::channel();
    let checked = |state: &AppState| {
        serde_json::to_value(check_with_labels(state, DAY, steps.clone()).unwrap()).unwrap()
    };
    assert_eq!(
        checked(&state),
        json!({ "kind": "changed", "files": ["label-pages.csv"], "problems": [], "old_format": null }),
        "it is named"
    );
    assert!(fix(&state, DAY, steps.clone()).is_err(), "refused");
    assert!(!csv.exists(), "nothing written");

    // Back, with a shop emptied by hand: the check names it, the Fix writes it back.
    fs::write(&csv, written.replacen(",Toko Contoh,", ",,", 1)).unwrap();
    let found = checked(&state);
    assert_eq!(found["kind"], "read");
    assert_eq!(found["differences"][0]["field"], "shop");
    let done = serde_json::to_value(fix(&state, DAY, steps.clone()).unwrap()).unwrap();
    assert_eq!(done, json!({ "written": true, "errors": [] }));
    assert_eq!(fs::read_to_string(&csv).unwrap(), written);
    assert_eq!(day(&state)["files"]["files"], json!([]));
    assert_eq!(day(&state)["totals"]["orders"], 4);
    assert_eq!(
        checked(&state),
        json!({
            "kind": "read", "differences": [], "unknown": [], "pages": [], "problems": [],
            "old_format": null
        }),
        "the orders are as their labels give them"
    );
    assert!(
        migrate_one(&state, DAY, steps).is_err(),
        "a date of this format is not migrated"
    );
    assert_eq!(
        fs::read_to_string(&csv).unwrap(),
        written,
        "nothing written"
    );
}

mod check_data;

#[test]
fn another_data_folder_takes_no_batch_prepared_in_the_one_before() {
    let (program, state, _guard) = started("app-batch-other-folder");
    read(&state);
    use_folder(&state, &program.path().join("data")).unwrap();
    assert!(state.with_draft(|_| Ok(())).is_ok(), "the folder in use");
    let other = program.path().join("other");
    use_folder(&state, &other).unwrap();
    let error = save_draft(&state, false, &|_| {}).err();
    assert_eq!(error.as_deref(), Some("No batch is being prepared."));
    assert!(!other.join(DAY).exists());
}
