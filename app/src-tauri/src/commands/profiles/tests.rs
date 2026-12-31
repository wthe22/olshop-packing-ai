use std::fs;

use packing_engine::workflows::PARSER_FILE;
use serde_json::json;
use testkit::TempDir;

use super::*;
use crate::commands::couriers;
use crate::commands::start::{start_information, use_folder};
use crate::settings::DEFAULT_DATA_DIR;

fn started(tag: &str) -> (TempDir, AppState) {
    let program = TempDir::new(tag);
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join(DEFAULT_DATA_DIR)).unwrap();
    (program, state)
}

/// A profile as its form sends it.
fn form(name: &str, pattern: &str, keywords: &[&str]) -> ProfileView {
    serde_json::from_value(json!({
        "name": name,
        "courier_code": "kurir-contoh",
        "enabled": true,
        "logos": [],
        "tracking_ids": [
            { "origin": null, "caption": "Resi", "pattern": pattern, "description": "made up" }
        ],
        "keywords": keywords,
    }))
    .unwrap()
}

fn profile<'a>(view: &'a ParseRulesView, name: &str) -> Option<&'a ProfileView> {
    (view.profiles.iter()).find(|p| p.courier_code == "kurir-contoh" && p.name == name)
}

#[test]
fn a_profile_is_added_changed_and_deleted_and_its_courier_stays() {
    let (program, state) = started("app-profiles");
    let courier = serde_json::from_value::<couriers::NewCourierView>(json!({
        "code": "kurir-contoh", "name": "Kurir Contoh", "tracking_id": null,
    }))
    .unwrap();
    couriers::add(&state, &courier.into()).unwrap();

    let view = add(&state, form("Reguler", r"KC\d{10}", &["REGULER"])).unwrap();
    let added = profile(&view, "Reguler").unwrap();
    assert_eq!(added.keywords, ["REGULER"]);
    assert_eq!(added.tracking_ids[0].caption, "Resi");
    let file = program.path().join(DEFAULT_DATA_DIR).join(PARSER_FILE);
    let before = fs::read_to_string(&file).unwrap();
    assert!(add(&state, form("Reguler", r"KC\d{10}", &[])).is_err());
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        before,
        "a refused one writes nothing"
    );

    let mut edit = form("Kargo", r"KG\d{8}", &["KARGO"]);
    edit.enabled = false;
    let view = change(&state, "kurir-contoh", "Reguler", edit).unwrap();
    assert!(profile(&view, "Reguler").is_none());
    let changed = profile(&view, "Kargo").unwrap();
    assert!(!changed.enabled);
    assert_eq!(changed.tracking_ids[0].pattern, r"KG\d{8}");

    let view = delete(&state, "kurir-contoh", "Kargo").unwrap();
    assert!(profile(&view, "Kargo").is_none());
    let shown = serde_json::to_value(&view).unwrap();
    let couriers = shown["couriers"].as_array().unwrap();
    assert_eq!(couriers.last().unwrap()["code"], "kurir-contoh");
    assert!(delete(&state, "kurir-contoh", "Kargo").is_err());
}

#[test]
fn a_logo_moves_with_its_note_to_not_couriers_and_back() {
    let (_program, state) = started("app-logo-move");
    let (_, workflows) = crate::settings::workflows(state.program()).unwrap();
    let from = (workflows.profiles.iter())
        .find(|p| p.logos.len() > 1)
        .unwrap();
    let logo = from.logos[0].clone();
    let has = |logos: &[LogoView]| {
        logos
            .iter()
            .any(|l| l.hash == logo.hash && l.description == logo.description)
    };

    let view = move_to(&state, &logo.hash, LogoAnswer::NotCourier).unwrap();
    assert!(has(&view.not_couriers));
    assert!(view.profiles.iter().all(|p| !has(&p.logos)));

    let back = LogoAnswer::Profile {
        courier: from.courier.as_str().to_string(),
        name: from.name.clone(),
    };
    let view = move_to(&state, &logo.hash, back).unwrap();
    assert!(!has(&view.not_couriers));
    assert!(view.profiles.iter().any(|p| has(&p.logos)));

    assert!(move_to(&state, &logo.hash, LogoAnswer::Skip).is_err());
}
