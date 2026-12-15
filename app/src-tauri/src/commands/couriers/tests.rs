use std::fs;

use packing_engine::workflows::PARSER_FILE;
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

fn edit(name: &str, form: Option<&str>) -> CourierEdit {
    CourierEdit {
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    }
}

#[test]
fn a_courier_is_added_and_changed_in_the_data_folders_parser_file() {
    let _guard = testkit::pdfium_lock();
    let (program, state) = started("app-couriers");
    let couriers = add(&state, &edit("Kurir Contoh", Some(r"KC\d{10}"))).unwrap();
    let added = couriers.last().unwrap();
    assert_eq!(added.code, "kurir-contoh");
    assert_eq!(added.tracking_id.as_deref(), Some(r"KC\d{10}"));
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    assert!(fs::read_to_string(&file).unwrap().contains("Kurir Contoh"));

    let refused = add(&state, &edit("kurir contoh", None));
    assert_eq!(
        refused,
        Err("There is already a courier \"kurir contoh\".".to_string())
    );

    let code = CourierCode::new("kurir-contoh");
    change(&state, &code, &edit("Kurir Dua", None)).unwrap();
    let state_now = CourierView::all(&settings::workflows(state.program()).unwrap().1);
    let changed = state_now.iter().find(|c| c.code == "kurir-contoh").unwrap();
    assert_eq!(changed.name, "Kurir Dua");
    assert_eq!(changed.tracking_id, None);

    // The instant couriers show the caption their tracking ID is read after.
    let gojek = state_now.iter().find(|c| c.code == "gojek").unwrap();
    assert_eq!(gojek.tracking_caption.as_deref(), Some("Kode Pengambilan"));
    assert!(state_now.iter().any(|c| c.code == "instant"));
}
