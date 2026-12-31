//! New batch's **Open** (new-batch.md › The file list): a listed input PDF shown in the app's viewer
//! from its bytes, or opened in the PC's PDF viewer. Only a `.pdf` path is read or opened; a file gone
//! from disk since it was listed is an error that names it.

use std::path::Path;

use packing_engine::text::windows_sentence;

use crate::commands::start::open_with_explorer;

/// The path as given, once it names a PDF.
fn pdf_path(path: &str) -> Result<&Path, String> {
    let file = Path::new(path);
    let pdf = (file.extension()).is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"));
    if pdf {
        Ok(file)
    } else {
        Err(format!("Cannot open {path}: it is not a PDF."))
    }
}

/// The bytes of the input PDF at `path`.
pub(super) fn input_bytes(path: &str) -> Result<Vec<u8>, String> {
    let file = pdf_path(path)?;
    std::fs::read(file).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => format!("Cannot open {path}: it is not there any more."),
        _ => format!("Cannot open {path}: {}.", windows_sentence(&error)),
    })
}

/// The input PDF at `path` in the PC's PDF viewer.
pub(super) fn open_input(path: &str) -> Result<(), String> {
    pdf_path(path)?;
    open_with_explorer(path)
}

#[cfg(test)]
mod tests {
    use testkit::TempDir;

    use super::*;

    #[test]
    fn a_listed_pdf_gives_its_bytes_whatever_the_case_of_its_extension() {
        let dir = TempDir::new("input-pdf");
        let path = dir.path().join("label - JY0000001234.PDF");
        std::fs::write(&path, b"%PDF-1.7").unwrap();
        assert_eq!(
            input_bytes(&path.display().to_string()).unwrap(),
            b"%PDF-1.7"
        );
    }

    #[test]
    fn a_file_gone_since_it_was_listed_is_named_and_nothing_else_is_read() {
        let dir = TempDir::new("input-pdf");
        let path = dir.path().join("gone.pdf").display().to_string();
        assert_eq!(
            input_bytes(&path).unwrap_err(),
            format!("Cannot open {path}: it is not there any more.")
        );
        assert_eq!(
            open_input(&path).unwrap_err(),
            format!("Cannot open {path}: it is not there any more.")
        );
    }

    #[test]
    fn a_path_that_is_no_pdf_is_neither_read_nor_opened() {
        let dir = TempDir::new("input-pdf");
        let path = dir.path().join("config.toml");
        std::fs::write(&path, "schema = \"1.0\"").unwrap();
        let path = path.display().to_string();
        let refused = format!("Cannot open {path}: it is not a PDF.");
        assert_eq!(input_bytes(&path).unwrap_err(), refused);
        assert_eq!(open_input(&path).unwrap_err(), refused);
    }
}
