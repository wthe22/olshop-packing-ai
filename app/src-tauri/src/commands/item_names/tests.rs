use testkit::TempDir;

use super::*;
use crate::commands::start::{start_information, use_folder};
use crate::settings::DEFAULT_DATA_DIR;

#[test]
fn the_separators_are_shown_as_the_file_lists_them_and_a_refused_text_writes_nothing() {
    let _guard = testkit::pdfium_lock();
    let program = TempDir::new("app-item-names");
    let state = AppState::new(program.path().to_path_buf());
    start_information(&state).unwrap();
    use_folder(&state, &program.path().join(DEFAULT_DATA_DIR)).unwrap();
    assert_eq!(shown(&state).unwrap(), "\" | \"");

    assert_eq!(
        write(&state, "\" | \",\" / \"").unwrap(),
        "\" | \", \" / \""
    );
    assert_eq!(shown(&state).unwrap(), "\" | \", \" / \"");

    let refused = write(&state, "|").unwrap_err();
    assert!(refused.contains("in quotes"), "{refused}");
    let blank = write(&state, "\" \"").unwrap_err();
    assert!(blank.contains("only spaces"), "{blank}");
    assert_eq!(shown(&state).unwrap(), "\" | \", \" / \"");

    assert_eq!(write(&state, "").unwrap(), "");
    assert_eq!(shown(&state).unwrap(), "");
}
