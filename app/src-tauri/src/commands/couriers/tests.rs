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
        ..CourierEdit::default()
    }
}

fn couriers(state: &AppState) -> Vec<CourierView> {
    CourierView::all(&settings::workflows(state.program()).unwrap().1)
}

#[test]
fn a_courier_is_added_changed_and_deleted_in_the_data_folders_parser_file() {
    let _guard = testkit::pdfium_lock();
    let (program, state) = started("app-couriers");
    let added = add(&state, &edit("Kurir Contoh", Some(r"KC\d{10}"))).unwrap();
    let added = added.last().unwrap();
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
    let words = CourierEdit {
        text: vec!["KILAT".into()],
        ..edit("Kurir Dua", None)
    };
    change(&state, &code, &words).unwrap();
    let now = couriers(&state);
    let changed = now.iter().find(|c| c.code == "kurir-contoh").unwrap();
    assert_eq!(changed.name, "Kurir Dua");
    assert_eq!(changed.tracking_id, None);
    assert_eq!(changed.text, ["KILAT"]);

    // The instant couriers show the caption their tracking ID is read after, and SPX its logos.
    let gojek = now.iter().find(|c| c.code == "gojek").unwrap();
    assert_eq!(gojek.tracking_caption.as_deref(), Some("Kode Pengambilan"));
    assert_eq!(now.iter().find(|c| c.code == "spx").unwrap().logos, 4);
    assert_eq!(gojek.picked_by, None);

    let workflows = write(&state, |parser, config| {
        forget_logos(parser, config, &CourierCode::new("spx")).map_err(|e| e.to_string())
    })
    .unwrap();
    assert!(
        CourierView::all(&workflows)
            .iter()
            .all(|c| c.code != "spx" || c.logos == 0)
    );
    let workflows = write(&state, |parser, config| {
        delete_courier(parser, config, &code).map_err(|e| e.to_string())
    })
    .unwrap();
    assert!(
        CourierView::all(&workflows)
            .iter()
            .all(|c| c.code != "kurir-contoh")
    );
}
