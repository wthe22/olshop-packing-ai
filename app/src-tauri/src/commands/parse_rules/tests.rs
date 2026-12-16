use std::fs;

use packing_engine::ids::CourierCode;
use packing_engine::workflows::{ListEdit, PARSER_FILE};
use testkit::TempDir;

use super::*;
use crate::commands::couriers::set_form;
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
    assert_eq!(view.order_id_forms, [r"5\d{17}"]);
    assert_eq!(view.order_id_captioned[1].caption, "No. Pesanan");
    assert_eq!(view.ship_by, ["In transit by", "Batas Kirim"]);
    assert_eq!(view.packing_list, ["Packing List"]);
    assert_eq!(view.not_couriers, 5);

    let edit = ListEdit::ShipBy(vec!["Batas Kirim".into()]);
    let view = write_one_list(&state, &edit).unwrap();
    assert_eq!(view.ship_by, ["Batas Kirim"]);
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    assert!(
        fs::read_to_string(&file)
            .unwrap()
            .contains(r#"captions = ["Batas Kirim"]"#)
    );

    let refused = write_one_list(&state, &ListEdit::PackingList(vec![]));
    assert_eq!(refused.unwrap_err(), "Keep at least one.");

    // A read's tracking-ID question sets only the form: the caption and words stay.
    let gojek = CourierCode::new("gojek");
    let couriers = set_form(&state, &gojek, r"[A-Z]{2}\d{5}".into()).unwrap();
    let (_, workflows) = settings::workflows(state.program()).unwrap();
    let view = ParseRulesView::of(&workflows);
    assert_eq!(couriers, view.couriers);
    let clues = workflows
        .classifiers
        .iter()
        .find(|c| c.courier == gojek)
        .unwrap();
    assert_eq!(clues.tracking_id.as_ref().unwrap().source, r"[A-Z]{2}\d{5}");
    assert_eq!(clues.text, ["GKS"]);
    assert!(clues.tracking_caption.is_some());
}
