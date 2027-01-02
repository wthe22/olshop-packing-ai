use std::fs;
use std::path::PathBuf;

use packing_engine::workflows::{CONFIG_FILE, PARSER_FILE};
use testkit::TempDir;

use super::*;
use crate::settings::APP_FILE;

#[test]
fn the_shown_version_comes_from_one_place() {
    let shown = format!("v{}", env!("CARGO_PKG_VERSION"));
    assert_eq!(version_text(), shown);
    assert_eq!(window_title(), format!("Packing {shown}"));
    assert_eq!(about().version, shown);
}

#[test]
fn about_names_the_schema_of_every_stored_file_and_what_it_migrates() {
    let schemas: Vec<(&str, String, Vec<String>)> = about()
        .schemas
        .into_iter()
        .map(|row| (row.file, row.schema, row.migrates))
        .collect();
    let want: [(&str, &str, &[&str]); 10] = [
        ("day.toml", "4.1", &["3.0", "3.1", "3.2", "4.0"]),
        ("label-pages.csv", "1.1", &[]),
        ("order-contents.csv", "1.0", &[]),
        ("problems.toml", "1.0", &[]),
        ("summary.toml", "1.1", &[]),
        ("checksum.toml", "1.0", &[]),
        ("parser.toml", "2.0", &["1.0"]),
        ("config.toml", "3.0", &["1.0", "2.0"]),
        ("app.toml", "1.0", &[]),
        ("packing-app.toml", "1.0", &[]),
    ];
    assert_eq!(
        schemas,
        want.map(|(file, schema, migrates)| (
            file,
            schema.to_string(),
            migrates.iter().map(ToString::to_string).collect()
        ))
    );
}

#[test]
fn the_build_time_is_a_local_date_and_minute() {
    let built = about().built;
    assert!(
        jiff::civil::DateTime::strptime("%Y-%m-%d %H:%M", &built).is_ok(),
        "{built}"
    );
}

#[test]
fn explorer_gets_the_path_as_its_only_argument() {
    let path = r"C:\Packing\packing-data\2026-10-07\output";
    let command = explorer_command(path);
    let args: Vec<_> = command.get_args().collect();
    assert_eq!(args, [path]);
}

#[test]
fn a_first_start_opens_the_data_folder_and_writes_its_two_files() {
    let _guard = testkit::pdfium_lock();
    let program = TempDir::new("app-start");
    let state = AppState::new(program.path().to_path_buf());
    let info = start_information(&state).unwrap();
    assert!(info.data_folder.is_none());
    assert!(
        !program.path().join(APP_FILE).exists(),
        "nothing is written before a data folder is chosen"
    );

    let dir = use_folder(&state, &program.path().join(DEFAULT_DATA_DIR))
        .unwrap()
        .data_folder;
    let written = fs::read_to_string(program.path().join(APP_FILE)).unwrap();
    assert!(written.contains("data_dir = \"packing-data\""), "{written}");
    for file in [PARSER_FILE, CONFIG_FILE] {
        assert!(Path::new(&dir).join(file).is_file(), "the bundled {file}");
    }
    assert!(
        Path::new(&dir).join(".lock").is_file(),
        "its lock is taken once"
    );

    let second = AppState::new(program.path().to_path_buf());
    let info = start_information(&second).expect("a second copy shares the folder");

    assert_eq!(info.data_folder.as_deref(), Some(dir.as_str()));
}

#[test]
fn a_data_folder_that_was_renamed_is_named_never_made_again_and_can_be_chosen_in_its_new_place() {
    let _guard = testkit::pdfium_lock();
    let program = TempDir::new("app-start-renamed");
    let state = AppState::new(program.path().to_path_buf());
    let dir = PathBuf::from(
        use_folder(&state, &program.path().join(DEFAULT_DATA_DIR))
            .unwrap()
            .data_folder,
    );
    fs::rename(&dir, program.path().join("moved")).unwrap();

    let state = AppState::new(program.path().to_path_buf());
    let info = start_information(&state).unwrap();
    assert_eq!(
        info.problem,
        Some(format!(
            "{} was not found. If it was moved or renamed, choose it where it is now. If its drive is not connected, connect the drive and start the app again.",
            dir.display()
        ))
    );
    assert!(info.folder_missing, "there is no data to view");
    assert!(!dir.exists(), "no empty folder takes its place");

    // Put back, it opens; so does the renamed one, chosen.
    fs::rename(program.path().join("moved"), &dir).unwrap();
    let info = start_information(&state).unwrap();
    assert_eq!((info.problem, info.folder_missing), (None, false));
    fs::rename(&dir, program.path().join("moved")).unwrap();
    let state = AppState::new(program.path().to_path_buf());
    assert!(start_information(&state).unwrap().folder_missing);
    let chosen = use_folder(&state, &program.path().join("moved")).unwrap();
    assert_eq!((chosen.problem, chosen.folder_missing), (None, false));
    assert!(!dir.exists());
}

#[test]
fn an_app_toml_that_does_not_read_stops_the_start_and_a_newer_one_does_not() {
    let _guard = testkit::pdfium_lock();
    let program = TempDir::new("app-start-app-toml");
    let dir = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap();
    fs::create_dir_all(&dir).unwrap();
    let started = |text: &str| {
        fs::write(dir.join(APP_TOML), text).unwrap();
        let state = AppState::new(program.path().to_path_buf());
        start_information(&state).unwrap().problem
    };
    let problem = started("schema = \"1.0\"\n[[reminders]\n").unwrap();
    assert!(problem.starts_with("app.toml, line 2, "), "{problem}");
    assert_eq!(started("schema = \"2.0\"\n"), None);
    assert_eq!(started("schema = \"1.0\"\n"), None);
}

#[test]
fn the_theme_and_the_data_folder_are_kept_apart_in_the_settings() {
    let program = TempDir::new("app-theme");
    assert_eq!(settings::theme(program.path()).unwrap(), Theme::System);
    settings::set_theme(program.path(), Theme::Dark).unwrap();
    let dir = program.path().join(DEFAULT_DATA_DIR);
    settings::set_data_dir(program.path(), &dir).unwrap();
    assert_eq!(settings::theme(program.path()).unwrap(), Theme::Dark);
    settings::set_theme(program.path(), Theme::Light).unwrap();
    assert_eq!(settings::data_dir(program.path()).unwrap(), Some(dir));
    let written = fs::read_to_string(program.path().join(APP_FILE)).unwrap();
    assert!(written.contains("theme = \"light\""), "{written}");
}

#[test]
fn a_data_folder_that_cannot_be_written_into_the_settings_is_not_changed() {
    let program = TempDir::new("app-refused");
    // A folder stands where the new text is written first.
    fs::create_dir(program.path().join(format!("{APP_FILE}.tmp"))).unwrap();
    let error = settings::set_data_dir(program.path(), &program.path().join("data")).unwrap_err();
    let file = program.path().join(APP_FILE);
    let said = format!(
        "The data folder was not changed. Cannot use {}: ",
        file.display()
    );
    assert!(error.starts_with(&said), "{error}");
    assert_eq!(settings::data_dir(program.path()).unwrap(), None);
}

#[test]
fn a_key_this_version_does_not_know_is_named_only_in_a_file_of_its_version() {
    let program = TempDir::new("app-unknown");
    let file = program.path().join(APP_FILE);
    fs::write(&file, "schema = \"1.0\"\ntheme = \"dark\"\nzoom = 125\n").unwrap();
    assert_eq!(
        settings::unknown_keys(program.path()).unwrap(),
        ["packing-app.toml, line 3: zoom"]
    );
    fs::write(&file, "schema = \"1.3\"\ntheme = \"dark\"\nzoom = 125\n").unwrap();
    assert!(
        settings::unknown_keys(program.path()).unwrap().is_empty(),
        "a newer minor's keys"
    );
}

#[test]
fn a_newer_minor_of_the_settings_reads_and_keeps_its_keys() {
    let program = TempDir::new("app-newer");
    let file = program.path().join(APP_FILE);
    fs::write(&file, "schema = \"1.3\"\ntheme = \"dark\"\nzoom = 125\n").unwrap();
    assert_eq!(settings::theme(program.path()).unwrap(), Theme::Dark);
    settings::set_theme(program.path(), Theme::Light).unwrap();
    let written = fs::read_to_string(&file).unwrap();
    assert_eq!(written, "schema = \"1.3\"\ntheme = \"light\"\nzoom = 125\n");

    fs::write(&file, "schema = \"2.0\"\n").unwrap();
    let error = settings::theme(program.path()).unwrap_err();
    assert_eq!(
        error,
        "packing-app.toml was saved by a newer version of the app. Update the app to open it."
    );
    assert_eq!(
        settings::set_theme(program.path(), Theme::Dark).unwrap_err(),
        format!("The theme was not saved. {error}")
    );
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "schema = \"2.0\"\n",
        "nothing written"
    );
}

#[test]
fn the_title_bar_follows_windows_unless_a_theme_is_chosen() {
    assert_eq!(window_theme(Theme::System), None);
    assert_eq!(window_theme(Theme::Light), Some(tauri::Theme::Light));
    assert_eq!(window_theme(Theme::Dark), Some(tauri::Theme::Dark));
}
