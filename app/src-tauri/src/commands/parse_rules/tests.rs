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
    assert_eq!(view.not_couriers.len(), 5);
    assert_eq!((view.couriers.len(), view.profiles.len()), (10, 9));
    let spx = view
        .profiles
        .iter()
        .find(|p| p.courier_code == "spx")
        .unwrap();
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
        "The format %d-%m does not give a whole date. Use day, month and year, like %d-%m-%Y."
    );

    let refused = write_one_list(&state, &ListEdit::PackingList(vec![]));
    assert_eq!(refused.unwrap_err(), "Keep at least one row.");
}

#[test]
fn each_list_as_the_window_sends_it_is_written_whole() {
    let (program, state) = started("app-parse-lists");
    let send = |edit: serde_json::Value| {
        let edit: ListEditView = serde_json::from_value(edit).unwrap();
        write_one_list(&state, &edit.into()).unwrap()
    };
    let view = send(serde_json::json!({ "kind": "ship_by", "entries": [
        { "origin": null, "caption": "Kirim Sebelum", "format": "%d-%m-%Y", "description": "" },
    ] }));
    let captions: Vec<_> = view.ship_by.iter().map(|by| by.caption.as_str()).collect();
    assert_eq!(captions, ["Kirim Sebelum"]);

    let text = serde_json::json!({ "kind": "packing_list", "entries": ["Daftar Barang"] });
    assert_eq!(send(text).packing_list, ["Daftar Barang"]);

    let hash = view.not_couriers[0].hash.clone();
    let view = send(serde_json::json!({ "kind": "not_courier", "entries": [
        { "hash": hash, "description": "a strip" },
    ] }));
    assert_eq!(view.not_couriers.len(), 1);
    assert_eq!(view.not_couriers[0].description, "a strip");

    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    let written = fs::read_to_string(file).unwrap();
    for text in ["Kirim Sebelum", "Daftar Barang", "a strip"] {
        assert!(written.contains(text), "{text}");
    }
}

#[test]
fn a_parser_of_1_x_is_read_converted_and_never_edited_in_place() {
    let (program, state) = started("app-parser-older");
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    assert!(settings::rules_fault(state.program()).is_none());

    let older = "schema = \"1.0\"\n[[couriers]]\ncode = \"kurir\"\nname = \"Kurir\"\n";
    fs::write(&file, older).unwrap();
    assert!(settings::rules_fault(state.program()).is_none());
    let edit = ListEdit::PackingList(vec!["Packing List".into()]);
    assert!(write_one_list(&state, &edit).is_err(), "nothing is written");
    assert_eq!(fs::read_to_string(&file).unwrap(), older);
}
