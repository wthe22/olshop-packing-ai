use std::fs;

use serde_json::json;
use testkit::TempDir;

use super::overview;
use crate::AppState;
use crate::commands::start::{start_information, use_folder};
use crate::settings::DEFAULT_DATA_DIR;

#[test]
fn a_date_names_the_data_of_older_versions_beside_it() {
    let program = TempDir::new("app-older-beside");
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    let data = program.path().join(DEFAULT_DATA_DIR);
    use_folder(&state, &data).unwrap();
    let older =
        || serde_json::to_value(overview(&state, "2026-10-07").unwrap()).unwrap()["older"].clone();
    assert_eq!(older(), json!([]));

    fs::create_dir(data.join("toko contoh")).unwrap();
    fs::write(data.join("toko contoh/settings.toml"), "").unwrap();
    assert_eq!(
        older(),
        json!([{ "version": "v0.4", "names": ["toko contoh\\"] }])
    );
}
