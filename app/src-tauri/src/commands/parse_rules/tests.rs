use std::fs;

use packing_engine::workflows::{ListEdit, PARSER_FILE, ShipByEdit};
use testkit::TempDir;

use super::*;
use crate::commands::start::{start_information, use_folder};
use crate::settings::DEFAULT_DATA_DIR;

fn started(tag: &str) -> (TempDir, AppState) {
    let program = TempDir::new(tag);
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join(DEFAULT_DATA_DIR)).unwrap();
    (program, state)
}

#[test]
fn the_page_shows_every_part_and_a_list_is_written_into_the_data_folder() {
    let _guard = testkit::pdfium_lock();
    let (program, state) = started("app-parse-rules");
    let (_, workflows) = settings::workflows(state.program()).unwrap();
    let view = ParseRulesView::of(&workflows);
    let order_ids: Vec<_> = (view.order_ids.iter())
        .map(|rule| (rule.origin, rule.caption.as_str(), rule.pattern.as_str()))
        .collect();
    assert_eq!(
        order_ids,
        [
            (Some(0), "", r"5\d{17}"),
            (Some(1), "Order ID", r"\d{18}"),
            (Some(2), "No. Pesanan", r"\d{6}[0-9A-Z]{8}")
        ]
    );
    let ship_by: Vec<_> = (view.ship_by.iter())
        .map(|by| (by.caption.as_str(), by.format.as_str()))
        .collect();
    assert_eq!(
        ship_by,
        [("In transit by", "%d/%m/%Y"), ("Batas Kirim", "%d-%m-%Y")]
    );
    assert_eq!(view.ship_by[1].description, "the Shopee style");
    assert_eq!(view.packing_list, ["Packing List"]);
    assert_eq!(view.not_couriers, 5);
    assert_eq!((view.couriers.len(), view.profiles.len()), (10, 9));
    let spx = view.profiles.iter().find(|p| p.name == "SPX").unwrap();
    assert_eq!(
        (spx.logos.len(), spx.tracking_ids.len(), spx.enabled),
        (4, 2, true)
    );

    // The list as the page shows it, sent back, writes nothing.
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    let before = fs::read_to_string(&file).unwrap();
    let shown = ListEditView::OrderId(view.order_ids.clone());
    write_one_list(&state, &shown.into()).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), before);

    let edit = ListEdit::ShipBy(vec![ShipByEdit {
        origin: Some(1),
        caption: "Batas Kirim".into(),
        format: "%d-%m-%Y".into(),
        description: "the Shopee style".into(),
    }]);
    let view = write_one_list(&state, &edit).unwrap();
    assert_eq!(view.ship_by.len(), 1);
    let written = fs::read_to_string(&file).unwrap();
    assert!(!written.contains("In transit by"), "{written}");
    assert!(written.contains("[[ship_by]]\ncaption = \"Batas Kirim\"\nformat = \"%d-%m-%Y\""));

    let not_a_date = ListEdit::ShipBy(vec![ShipByEdit {
        caption: "Batas Kirim".into(),
        format: "%d-%m".into(),
        ..ShipByEdit::default()
    }]);
    assert_eq!(
        write_one_list(&state, &not_a_date).unwrap_err(),
        "%d-%m does not read a whole date: write it as %d/%m/%Y."
    );

    let refused = write_one_list(&state, &ListEdit::PackingList(vec![]));
    assert_eq!(refused.unwrap_err(), "Keep at least one.");
}

#[test]
fn a_parser_of_1_x_says_to_move_it_aside() {
    let (program, state) = started("app-parser-older");
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    let now = fs::read_to_string(&file).unwrap();
    assert!(settings::rules_fault(state.program()).is_none());

    fs::write(&file, now.replace(r#"schema = "2.0""#, r#"schema = "1.0""#)).unwrap();
    let fault = settings::rules_fault(state.program()).expect("an older file");
    assert_eq!(
        (fault.file, fault.text.as_str()),
        (PARSER_FILE, r#"schema = "1.0""#)
    );
    assert_eq!(
        fault.reason,
        "schema 1.0 is of an older format: this copy reads 2.x. Move parser.toml out of the data \
         folder: Packing writes a new one when it starts"
    );
    let edit = ListEdit::PackingList(vec!["Packing List".into()]);
    assert!(write_one_list(&state, &edit).is_err(), "nothing is written");
}
