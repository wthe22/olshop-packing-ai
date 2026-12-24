//! Pages of a group PDF printed again after a printing error (day.md, *Reprint*): copied in memory
//! and checked. Nothing is written.

use std::num::NonZeroUsize;
use std::path::Path;

use packing_pdf::worker::PdfWorker;
use packing_pdf::{read, write};
use packing_verify::is_reprint_of;

use crate::BatchError;

/// The bytes of a PDF of `pages`, counted from 1, of the PDF at `source`, in the order given.
pub fn reprint(
    worker: &PdfWorker,
    source: &Path,
    pages: &[NonZeroUsize],
) -> Result<Vec<u8>, BatchError> {
    let path = source.to_path_buf();
    let wanted: Vec<_> = pages.iter().map(|page| (0, page.get() - 1)).collect();
    let copy = worker.run(move |pdfium| {
        let opened = read::open(pdfium, &path)?;
        write::copy_pages_to_bytes(pdfium, &[opened], &wanted)
    })??;
    if is_reprint_of(source, pages, &copy) {
        return Ok(copy);
    }
    let file = source.file_name().unwrap_or_default();
    Err(BatchError::NotReprinted {
        file: file.to_string_lossy().into_owned(),
    })
}
