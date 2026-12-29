//! Copy pages into a new PDF, saved or in memory, unchanged (pixel-identical at 150 DPI).

use std::path::Path;

use pdfium_render::prelude::*;

use crate::PdfError;
use crate::read::OpenedFile;

/// Source files joined into one in-memory document, which any number of new PDFs copy their pages
/// from. PDFium shares a page's resources (fonts) only within one import call: copying page by page
/// put a font copy on every page (564 label pages became 51 MB instead of 5 MB). So all pages of a
/// new PDF are imported from the joined document in a single call, in the wanted order.
pub struct Joined<'a> {
    pdfium: &'a Pdfium,
    document: PdfDocument<'a>,
    files: Vec<JoinedFile>,
}

struct JoinedFile {
    name: String,
    /// The pages of the files before it.
    offset: usize,
    pages: usize,
}

impl<'a> Joined<'a> {
    pub fn of(pdfium: &'a Pdfium, sources: &[OpenedFile<'_>]) -> Result<Self, PdfError> {
        let mut document = pdfium.create_new_pdf()?;
        let mut files = Vec::with_capacity(sources.len());
        for source in sources {
            files.push(JoinedFile {
                name: source.name.clone(),
                offset: document.pages().len() as usize,
                pages: source.pages,
            });
            document.pages_mut().append(source.document())?;
        }
        Ok(Self {
            pdfium,
            document,
            files,
        })
    }

    /// Copy the given `(file index, page index)` pages, in order, into a new PDF saved at `out`.
    pub fn copy_pages(&self, pages: &[(usize, usize)], out: &Path) -> Result<(), PdfError> {
        let mut numbers = Vec::with_capacity(pages.len());
        for &(file, page) in pages {
            let source = self.files.get(file).ok_or_else(|| {
                PdfError::Message(format!(
                    "page refers to file {file}, but only {} files are open",
                    self.files.len()
                ))
            })?;
            check_page(&source.name, page, source.pages)?;
            numbers.push(source.offset + page);
        }
        copied(self.pdfium, &self.document, &numbers)?
            .save_to_file(out)
            .map_err(|e| PdfError::Io {
                path: out.to_path_buf(),
                message: e.to_string(),
            })
    }
}

/// The bytes of a new PDF of the given pages of one file, counted from 0, in order.
pub fn copy_pages_to_bytes(
    pdfium: &Pdfium,
    source: &OpenedFile<'_>,
    pages: &[usize],
) -> Result<Vec<u8>, PdfError> {
    for &page in pages {
        check_page(&source.name, page, source.pages)?;
    }
    Ok(copied(pdfium, source.document(), pages)?.save_to_bytes()?)
}

fn check_page(name: &str, page: usize, pages: usize) -> Result<(), PdfError> {
    if page < pages {
        return Ok(());
    }
    Err(PdfError::Message(format!(
        "{name}: page {} does not exist ({pages} pages)",
        page + 1
    )))
}

/// A new document of `pages` of `source`, counted from 0, imported in one call.
fn copied<'a>(
    pdfium: &'a Pdfium,
    source: &PdfDocument<'_>,
    pages: &[usize],
) -> Result<PdfDocument<'a>, PdfError> {
    if pages.is_empty() {
        return Err(PdfError::Message("no pages to copy".to_string()));
    }
    // The range string counts pages from 1; PDFium keeps the order written.
    let range: Vec<String> = pages.iter().map(|page| (page + 1).to_string()).collect();
    let mut destination = pdfium.create_new_pdf()?;
    destination
        .pages_mut()
        .copy_pages_from_document(source, &range.join(","), 0)?;
    Ok(destination)
}
