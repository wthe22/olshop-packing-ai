use std::fs;

use packing_engine::workflows::{PARSER_FILE, ProfileEdit, change_profile};
use testkit::TempDir;

use super::*;
use crate::commands::profiles::ProfileView;
use crate::commands::start::{start_information, use_folder};
use crate::settings::{self, DEFAULT_DATA_DIR};

fn started(tag: &str) -> (TempDir, AppState) {
    let program = TempDir::new(tag);
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join(DEFAULT_DATA_DIR)).unwrap();
    (program, state)
}

fn new(code: &str, name: &str, form: Option<&str>) -> NewCourier {
    NewCourier {
        code: CourierCode::new(code),
        name: name.to_string(),
        tracking_id: form.map(str::to_string),
    }
}

#[test]
fn a_courier_is_added_with_its_profile_and_deleted_in_the_data_folders_parser_file() {
    let _guard = testkit::pdfium_lock();
    let (program, state) = started("app-couriers");
    let view = add(
        &state,
        &new("kurir-contoh", "Kurir Contoh", Some(r"KC\d{10}")),
    )
    .unwrap();
    let added = view.couriers.last().unwrap();
    assert_eq!(
        (added.code.as_str(), added.picked_by.as_deref()),
        ("kurir-contoh", None)
    );
    let profile = view.profiles.last().unwrap();
    assert_eq!(
        (profile.name.as_str(), profile.courier_code.as_str()),
        ("Default", "kurir-contoh")
    );
    assert_eq!(profile.tracking_ids[0].pattern, r"KC\d{10}");
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    assert!(fs::read_to_string(&file).unwrap().contains("Kurir Contoh"));

    let refused = add(&state, &new("kc", "kurir contoh", None)).unwrap_err();
    assert_eq!(refused, "There is already a courier \"kurir contoh\".");

    // A read's tracking-ID question sets the pattern of the courier's first profile.
    let code = CourierCode::new("kurir-contoh");
    let view = set_form(&state, &code, "", r"KC\d{12}", "").unwrap();
    assert_eq!(
        view.profiles.last().unwrap().tracking_ids[0].pattern,
        r"KC\d{12}"
    );

    // The page's Save of a profile as it was writes nothing.
    let before = fs::read_to_string(&file).unwrap();
    let (config, workflows) = settings::workflows(state.program()).unwrap();
    for shown in ProfileView::all(&workflows) {
        let name = shown.name.clone();
        let courier = CourierCode::new(&shown.courier_code);
        let edit = ProfileEdit::from(shown);
        let (written, _) = change_profile(&before, &config, &courier, &name, &edit).unwrap();
        assert_eq!(written, before, "{name}");
    }

    // Another name, the same code: saved orders and sort rules keep the courier.
    let view = rename(&state, "kurir-contoh", "Kurir Baru").unwrap();
    let renamed = view.couriers.last().unwrap();
    assert_eq!(
        (renamed.code.as_str(), renamed.name.as_str()),
        ("kurir-contoh", "Kurir Baru")
    );
    assert!(rename(&state, "tidak-ada", "Kurir Lain").is_err());

    let view = delete(&state, "kurir-contoh").unwrap();
    assert!(view.couriers.iter().all(|c| c.code != "kurir-contoh"));
    assert!(
        view.profiles
            .iter()
            .all(|p| p.courier_code != "kurir-contoh")
    );
}
