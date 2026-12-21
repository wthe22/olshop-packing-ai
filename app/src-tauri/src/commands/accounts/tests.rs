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
fn one_save_writes_every_change_and_a_refused_one_nothing() {
    let _guard = testkit::pdfium_lock();
    let (_program, state) = started("app-accounts");
    let edit = |was: Option<&str>, name: &str, shops: &[&str]| AccountEdit {
        was: was.map(str::to_string),
        name: name.into(),
        shops: shops.iter().map(|shop| shop.to_string()).collect(),
    };
    let alfa = edit(None, "Toko Alfa", &["Toko Alfa", "Alfa Official"]);
    save(&state, &[alfa, edit(None, "Toko Beta", &[])], &[]).unwrap();
    let refused = save(
        &state,
        &[edit(None, "toko alfa", &[])],
        &["Toko Beta".into()],
    );
    assert_eq!(
        refused,
        Err("toko alfa: another account has that name.".to_string())
    );
    assert_eq!(settings::accounts(state.program()).unwrap().len(), 2);

    let renamed = edit(Some("Toko Alfa"), "Toko Gamma", &["Alfa Official"]);
    let written = save(&state, &[renamed], &["Toko Beta".into()]).unwrap();
    assert_eq!(written, settings::accounts(state.program()).unwrap());
    assert_eq!(written.len(), 1);
    assert_eq!(written[0].name, "Toko Gamma");
    assert_eq!(written[0].shops, ["Alfa Official"]);
}
