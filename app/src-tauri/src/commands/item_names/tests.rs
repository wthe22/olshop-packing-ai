use testkit::TempDir;

use super::*;
use crate::commands::start::{start_information, use_folder};
use crate::settings::DEFAULT_DATA_DIR;

#[test]
fn the_separators_are_shown_as_the_file_lists_them_and_a_refused_one_writes_nothing() {
    let _guard = testkit::pdfium_lock();
    let program = TempDir::new("app-item-names");
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join(DEFAULT_DATA_DIR)).unwrap();
    assert_eq!(shown(&state).unwrap(), [" | "]);

    let two = vec![" | ".to_string(), " / ".to_string()];
    assert_eq!(write(&state, two.clone()).unwrap(), two);
    assert_eq!(shown(&state).unwrap(), two);

    let blank = write(&state, vec![" ".to_string()]).unwrap_err();
    assert!(blank.contains("only spaces"), "{blank}");
    assert_eq!(shown(&state).unwrap(), two);

    assert_eq!(write(&state, vec![]).unwrap(), [""; 0]);
    assert_eq!(shown(&state).unwrap(), [""; 0]);
}
