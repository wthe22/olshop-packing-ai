//! Open files, read a page's text with positions, the page count and progress.
//!
//! The text runs are rebuilt from PDFium characters in one of two ways; do not "simplify" them
//! into one. The downloaded labels (wkhtmltopdf) and the test fixtures hold one character per
//! text object and need the geometry rebuild; the Shopee-style label holds whole strings per
//! text object, one run each.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};

use pdfium_render::prelude::*;

use packing_engine::text::{LogoImage, PageText, Run};
use packing_engine::workflows::Workflows;

use crate::PdfError;
use crate::logo;

/// How far down from the top of the page a logo may reach, in points.
pub const BAND_POINTS: f64 = 40.0;

/// A rounding tolerance for the band test: coordinates that meet the band to under half a point
/// still count as inside.
const BAND_TOLERANCE: f64 = 0.5;

/// The appearance of each band image the rules do not know, by its byte hash: drawn once a read, as a batch's
/// pages print the same few logos and one may unpack to 12 MB.
#[derive(Default)]
struct Appearances(HashMap<String, Option<String>>);

/// An opened label PDF. The document borrows the `Pdfium` it was opened with; it never leaves
/// the worker thread that owns that library.
pub struct OpenedFile<'a> {
    pub name: String,
    pub path: PathBuf,
    pub pages: usize,
    doc: PdfDocument<'a>,
    pdfium: &'a Pdfium,
}

impl<'a> OpenedFile<'a> {
    /// The document, for `write.rs` page copying. PDFium objects stay on their thread, so this
    /// is crate-internal only.
    pub(crate) fn document(&self) -> &PdfDocument<'a> {
        &self.doc
    }

    /// The text (whole-page string and rebuilt runs) of one 0-based page, with the logos of the
    /// page's header band. `workflows` are the rules the appearance decision uses.
    pub fn page_text(&self, index: usize, workflows: &Workflows) -> Result<PageText, PdfError> {
        self.page_of_read(index, workflows, &mut Appearances::default())
    }

    /// [`Self::page_text`] of one page of a read, which keeps `drawn` from page to page.
    fn page_of_read(
        &self,
        index: usize,
        workflows: &Workflows,
        drawn: &mut Appearances,
    ) -> Result<PageText, PdfError> {
        let page = page_at(&self.doc, &self.path, index)?;
        let text = page.text()?;
        let all = text.all();
        let runs = build_runs(&page, &text)?;
        let logos = self.logos_of(&page, index, workflows, drawn)?;
        Ok(PageText {
            text: all,
            runs,
            width: page.width().value as f64,
            height: page.height().value as f64,
            logos,
        })
    }

    /// The header-band image with byte hash `hash` on one 0-based page, as PNG bytes (the logo
    /// prompt shows the logo as printed). `None` when the page carries no such image.
    pub fn band_picture(&self, index: usize, hash: &str) -> Result<Option<Vec<u8>>, PdfError> {
        let scratch = self.scratch()?;
        let page = page_at(&scratch, &self.path, index)?;
        page_picture(&page, &scratch, hash)
    }

    /// One 0-based page drawn whole, `width` pixels wide, as PNG bytes: the logo prompt shows the
    /// label a logo or tag is printed on, with a box round the header image whose byte hash is
    /// `mark`, the one it asks about. Drawn on the scratch copy, as an image is.
    pub fn page_png(
        &self,
        index: usize,
        width: u32,
        mark: Option<&str>,
    ) -> Result<Option<Vec<u8>>, PdfError> {
        let scratch = self.scratch()?;
        let page = page_at(&scratch, &self.path, index)?;
        let (page_width, page_height) = (page.width().value as f64, page.height().value as f64);
        let bounds = match mark {
            Some(hash) => with_band_image(&page, hash, |_, bounds| {
                [bounds.left(), bounds.top(), bounds.right(), bounds.bottom()]
                    .map(|points| points.value as f64)
            })?,
            None => None,
        };
        let config = PdfRenderConfig::new().set_target_width(width as Pixels);
        let bitmap = page.render_with_config(&config)?;
        let (width, height) = (bitmap.width() as u32, bitmap.height() as u32);
        // Points count up from the page bottom; pixels count down from its top.
        let scale = f64::from(width) / page_width;
        let mark = bounds.map(|[left, top, right, bottom]| logo::Mark {
            left: left * scale,
            top: (page_height - top) * scale,
            right: right * scale,
            bottom: (page_height - bottom) * scale,
        });
        Ok(logo::page_png(&bitmap.as_rgba_bytes(), width, height, mark))
    }

    /// A second, throw-away copy of the file for rendering an image. `get_processed_image`
    /// rewrites the image object's matrix inside the page it is called on and the change survives
    /// a page reload (the QR and barcode images grew five times over), so it must never run on
    /// the document whose pages are later copied into the saved PDFs.
    fn scratch(&self) -> Result<PdfDocument<'a>, PdfError> {
        self.pdfium
            .load_pdf_from_file(&self.path, None)
            .map_err(|e| PdfError::Open {
                path: self.path.clone(),
                message: e.to_string(),
            })
    }

    /// The page's header-band logos. The byte hashes come from the real page (read-only); only a
    /// band image the rules do not know needs its appearance, and that is rendered on
    /// the scratch copy.
    fn logos_of(
        &self,
        page: &PdfPage<'_>,
        index: usize,
        workflows: &Workflows,
        Appearances(drawn): &mut Appearances,
    ) -> Result<Vec<LogoImage>, PdfError> {
        let mut logos = page_logos(page, &self.doc, &|_| true)?;
        let named = |hash: &str| workflows.knows_logo(hash);
        if !(logos.iter()).all(|logo| named(&logo.hash) || drawn.contains_key(&logo.hash)) {
            let scratch = self.scratch()?;
            let scratch_page = page_at(&scratch, &self.path, index)?;
            let seen = page_logos(&scratch_page, &scratch, &|hash| {
                named(hash) || drawn.contains_key(hash)
            })?;
            for logo in seen.into_iter().filter(|logo| !named(&logo.hash)) {
                drawn.entry(logo.hash).or_insert(logo.appearance);
            }
        }
        for logo in logos.iter_mut().filter(|logo| !named(&logo.hash)) {
            logo.appearance = drawn.get(&logo.hash).cloned().flatten();
        }
        Ok(logos)
    }
}

/// Whether an object's box lies wholly in the page's top band. `height` is
/// the page height in points; the coordinates count from the page bottom.
fn in_band(bounds: &PdfQuadPoints, height: f64) -> bool {
    let band = height - BAND_POINTS;
    let bottom = bounds.bottom().value as f64;
    let top = bounds.top().value as f64;
    bottom >= band - BAND_TOLERANCE && top <= height + BAND_TOLERANCE
}

/// The header-band image whose encoded bytes hash to `hash`, as PNG bytes, for the logo prompt.
/// `None` when the page carries no such image. The image is composited onto white, so a masked
/// logo shows its wordmark (courier.md item 3).
pub fn page_picture(
    page: &PdfPage<'_>,
    document: &PdfDocument<'_>,
    hash: &str,
) -> Result<Option<Vec<u8>>, PdfError> {
    let picture = with_band_image(page, hash, |image, _| {
        let rendered = image.get_processed_image(document).ok()?;
        let rgba = rendered.to_rgba8();
        let (width, height) = rgba.dimensions();
        logo::picture_png(rgba.as_raw(), width, height)
    })?;
    Ok(picture.flatten())
}

/// `found` run on the header-band image whose encoded bytes hash to `hash`, with its box; `None`
/// when the page carries no such image.
fn with_band_image<T>(
    page: &PdfPage<'_>,
    hash: &str,
    found: impl FnOnce(&PdfPageImageObject<'_>, &PdfQuadPoints) -> T,
) -> Result<Option<T>, PdfError> {
    let page_height = page.height().value as f64;
    for object in page.objects().iter() {
        let Some(image) = object.as_image_object() else {
            continue;
        };
        let Ok(bounds) = object.bounds() else {
            continue;
        };
        if !in_band(&bounds, page_height) {
            continue;
        }
        let bytes = image.get_raw_image_data()?;
        if bytes.is_empty() || logo::hash_bytes(&bytes) != hash {
            continue;
        }
        return Ok(Some(found(image, &bounds)));
    }
    Ok(None)
}

/// The images whose **whole box** lies in the page's top band (the top
/// [`BAND_POINTS`] points, `y` counted from the page bottom) — on every sample style exactly the
/// courier's logo and the buying channel's strip.
///
/// Each image is hashed by its **encoded bytes**. Its **appearance** is computed only where
/// `known` does not already know that byte hash (the rules' logo and `not_courier`
/// lists), so a page whose logo the rules know pays no image decode.
pub fn page_logos(
    page: &PdfPage<'_>,
    document: &PdfDocument<'_>,
    known: &dyn Fn(&str) -> bool,
) -> Result<Vec<LogoImage>, PdfError> {
    let height = page.height().value as f64;
    let mut logos = Vec::new();
    for object in page.objects().iter() {
        let Some(image) = object.as_image_object() else {
            continue;
        };
        let Ok(bounds) = object.bounds() else {
            continue;
        };
        if !in_band(&bounds, height) {
            continue;
        }
        let bytes = image.get_raw_image_data()?;
        if bytes.is_empty() {
            continue;
        }
        let hash = logo::hash_bytes(&bytes);
        let appearance = if known(&hash) {
            None
        } else {
            appearance_of(image, document)
        };
        logos.push(LogoImage { hash, appearance });
    }
    Ok(logos)
}

/// The image's appearance hash, from PDFium's rendered bitmap (the `/SMask` is its alpha
/// channel). `None` when the image cannot be rendered.
fn appearance_of(image: &PdfPageImageObject<'_>, document: &PdfDocument<'_>) -> Option<String> {
    let rendered = image.get_processed_image(document).ok()?;
    let rgba = rendered.to_rgba8();
    let (width, height) = rgba.dimensions();
    if width == 0 || height == 0 {
        return None;
    }
    Some(logo::appearance_hash(
        rgba.as_raw(),
        width as usize,
        height as usize,
    ))
}

/// One 0-based page of a document; the error names the file and the page (1-based).
fn page_at<'a>(doc: &PdfDocument<'a>, path: &Path, index: usize) -> Result<PdfPage<'a>, PdfError> {
    doc.pages()
        .get(index as PdfPageIndex)
        .map_err(|e| PdfError::Open {
            path: path.to_path_buf(),
            message: format!("page {}: {e}", index + 1),
        })
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// Open one label file; reads only its page count.
pub fn open<'a>(pdfium: &'a Pdfium, path: &Path) -> Result<OpenedFile<'a>, PdfError> {
    let doc = pdfium
        .load_pdf_from_file(path, None)
        .map_err(|e| PdfError::Open {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
    let pages = doc.pages().len() as usize;
    Ok(OpenedFile {
        name: file_name(path),
        path: path.to_path_buf(),
        pages,
        doc,
        pdfium,
    })
}

/// Open several files in the given order.
pub fn open_all<'a>(
    pdfium: &'a Pdfium,
    paths: &[PathBuf],
) -> Result<Vec<OpenedFile<'a>>, PdfError> {
    paths.iter().map(|path| open(pdfium, path)).collect()
}

/// Walk the pages of already-opened files in order, calling `on_page(file, page, text)` and
/// `progress(pages_done, pages_total)` after each page. Between pages the cancel flag is read;
/// when it is set the walk stops with [`PdfError::Cancelled`]. `workflows` are the rules, used for the band images'
/// appearance decision.
pub fn for_each_page<F>(
    files: &[OpenedFile<'_>],
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(usize, usize),
    workflows: &Workflows,
    on_page: &mut F,
) -> Result<(), PdfError>
where
    F: FnMut(usize, usize, &PageText) -> Result<(), PdfError>,
{
    let total: usize = files.iter().map(|file| file.pages).sum();
    let mut done = 0usize;
    let mut drawn = Appearances::default();
    for (file_index, file) in files.iter().enumerate() {
        for page_index in 0..file.pages {
            if cancel.load(AtomicOrdering::Relaxed) {
                return Err(PdfError::Cancelled);
            }
            let page = file.page_of_read(page_index, workflows, &mut drawn)?;
            on_page(file_index, page_index, &page)?;
            done += 1;
            progress(done, total);
        }
    }
    Ok(())
}

/// Open the files and read every page (the plain reader the tests and CLI use).
pub fn read_all(
    pdfium: &Pdfium,
    paths: &[PathBuf],
    cancel: &AtomicBool,
    workflows: &Workflows,
    progress: &mut dyn FnMut(usize, usize),
) -> Result<Vec<packing_engine::orders::PageItem>, PdfError> {
    let files = open_all(pdfium, paths)?;
    let mut pages = Vec::new();
    for_each_page(
        &files,
        cancel,
        progress,
        workflows,
        &mut |file, page, text| {
            pages.push((file, page, text.clone()));
            Ok(())
        },
    )?;
    Ok(pages)
}

/// Rebuild a page's runs; see the module comment for why there are two strategies.
fn build_runs(page: &PdfPage, text: &PdfPageText) -> Result<Vec<Run>, PdfError> {
    // Detect the granularity from the first few text objects only: the Shopee-style pages lead
    // with multi-char objects, the downloaded labels have no multi-char object at all. This keeps
    // the (quadratic) `chars` scan off the per-glyph pages.
    let mut per_glyph = true;
    let mut seen = 0usize;
    for object in page.objects().iter() {
        if let Some(text_object) = object.as_text_object() {
            if text_object
                .chars(text)
                .map(|chars| chars.len() > 1)
                .unwrap_or(false)
            {
                per_glyph = false;
                break;
            }
            seen += 1;
            if seen >= 16 {
                break;
            }
        }
    }
    if per_glyph {
        build_runs_geometry(text)
    } else {
        build_runs_objects(page, text)
    }
}

/// Whole strings per text object (the Shopee-style label): one run per text object, characters
/// in PDFium index order, origin from the first glyph. A label that switches font inside a word
/// prints it as two objects that touch: an object on the same line that starts left of, or within
/// `SPACE_POINTS` of, the previous one's right edge continues its run.
fn build_runs_objects(page: &PdfPage, text: &PdfPageText) -> Result<Vec<Run>, PdfError> {
    const SPACE_POINTS: f64 = 1.0;
    const LINE_TOLERANCE: f64 = 0.7;
    let mut runs: Vec<Run> = Vec::new();
    let mut last_right: Option<f64> = None;
    for object in page.objects().iter() {
        let Some(text_object) = object.as_text_object() else {
            continue;
        };
        let chars = text_object.chars(text)?;
        let mut string = String::new();
        let mut origin: Option<(f64, f64)> = None;
        let mut bounds: Option<(f64, f64)> = None;
        for character in chars.iter() {
            let raw = character.unicode_string().unwrap_or_default();
            for ch in raw.chars() {
                // PDFium reports a hyphen at a line end as U+0002; the PDF text is a real '-'.
                string.push(if ch == '\u{0002}' { '-' } else { ch });
            }
            if raw.trim().is_empty() {
                continue;
            }
            if origin.is_none()
                && let Ok((x, y)) = character.origin()
            {
                origin = Some((x.value as f64, y.value as f64));
            }
            if let Ok(rect) = character.loose_bounds() {
                let (left, right) = (rect.left().value as f64, rect.right().value as f64);
                bounds = Some(bounds.map_or((left, right), |(l, r)| (l.min(left), r.max(right))));
            }
        }
        let trimmed = string.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (x, y) = origin.unwrap_or((0.0, 0.0));
        let touches = match (runs.last(), last_right, bounds) {
            (Some(previous), Some(right), Some((left, _))) => {
                (previous.y - y).abs() <= LINE_TOLERANCE
                    && left > previous.x
                    && left - right <= SPACE_POINTS
            }
            _ => false,
        };
        let right = bounds.map_or(x, |(_, right)| right);
        if touches {
            let previous = runs.last_mut().expect("a previous run");
            previous.text.push_str(trimmed);
            previous.right = previous.right.max(right);
        } else {
            runs.push(Run {
                x,
                y,
                right,
                text: trimmed.to_string(),
            });
        }
        last_right = bounds.map(|(_, right)| right);
    }
    Ok(runs)
}

/// Per-glyph objects (wkhtmltopdf samples): PDFium's character order is not the visual order, so
/// characters are placed by their box first, then grouped: a run ends at a line change, a
/// horizontal gap wider than `SPLIT_POINTS`, or a font name/size change; a gap wider than
/// `SPACE_POINTS` inside a run becomes a space. A run's (x, y) is its first character's origin.
fn build_runs_geometry(text: &PdfPageText) -> Result<Vec<Run>, PdfError> {
    let mut items = collect_glyphs(text)?;
    // Top to bottom, then left to right.
    items.sort_by(|a, b| {
        b.y.partial_cmp(&a.y)
            .unwrap_or(Ordering::Equal)
            .then(a.left.partial_cmp(&b.left).unwrap_or(Ordering::Equal))
    });
    Ok(glyph_runs(items))
}

/// A character and where it stands: its box's sides, and its origin on the baseline.
struct PlacedChar {
    x: f64,
    y: f64,
    left: f64,
    right: f64,
    font: String,
    size: f32,
    text: String,
}

/// The page's characters with their boxes and origins, whitespace dropped.
fn collect_glyphs(text: &PdfPageText) -> Result<Vec<PlacedChar>, PdfError> {
    let chars = text.chars();
    let count = chars.len();
    let mut items: Vec<PlacedChar> = Vec::new();
    let mut last_y = 0.0f64;
    for i in 0..count {
        let character = chars.get(i)?;
        let raw = character.unicode_string().unwrap_or_default();
        let string: String = raw
            .chars()
            .map(|ch| if ch == '\u{0002}' { '-' } else { ch })
            .collect();
        if string.trim().is_empty() {
            continue;
        }
        let (left, right) = match character.loose_bounds() {
            Ok(rect) => (rect.left().value as f64, rect.right().value as f64),
            Err(_) => match character.tight_bounds() {
                Ok(rect) => (rect.left().value as f64, rect.right().value as f64),
                Err(_) => continue,
            },
        };
        let (origin_x, origin_y) = match character.origin() {
            Ok((x, y)) => (x.value as f64, y.value as f64),
            Err(_) => (left, last_y),
        };
        if origin_y.is_finite() {
            last_y = origin_y;
        }
        items.push(PlacedChar {
            x: origin_x,
            y: origin_y,
            left,
            right,
            font: character.font_name(),
            size: character.unscaled_font_size().value,
            text: string,
        });
    }
    Ok(items)
}

/// Group the placed characters into runs: a run ends at a line change, a horizontal gap wider
/// than `SPLIT_POINTS` either way, or a font name/size change; a gap wider than `SPACE_POINTS`
/// inside a run becomes a space. A jump back to the left is another text printed over this one (a
/// receiver's name long enough to wrap onto the area line).
fn glyph_runs(items: Vec<PlacedChar>) -> Vec<Run> {
    const SPLIT_POINTS: f64 = 5.0;
    const SPACE_POINTS: f64 = 1.0;
    const LINE_TOLERANCE: f64 = 0.7;

    let mut runs: Vec<Run> = Vec::new();
    let mut buffer = String::new();
    let mut run_x = 0.0f64;
    let mut run_y = 0.0f64;
    let mut run_font = String::new();
    let mut run_size = 0.0f32;
    let mut last_right = 0.0f64;
    let mut have = false;
    for item in items {
        let gap = item.left - last_right;
        let new_run = !have
            || (item.y - run_y).abs() > LINE_TOLERANCE
            || gap.abs() > SPLIT_POINTS
            || item.font != run_font
            || (item.size - run_size).abs() > 0.01;
        if new_run {
            if have {
                push_run(&mut runs, &mut buffer, run_x, run_y, last_right);
                buffer.clear();
            }
            run_x = item.x;
            run_y = item.y;
            run_font = item.font;
            run_size = item.size;
        } else if gap > SPACE_POINTS {
            buffer.push(' ');
        }
        buffer.push_str(&item.text);
        last_right = item.right;
        have = true;
    }
    if have {
        push_run(&mut runs, &mut buffer, run_x, run_y, last_right);
    }
    runs
}

/// The run of `buffer` that starts at `(x, y)` and ends at `right`.
fn push_run(runs: &mut Vec<Run>, buffer: &mut str, x: f64, y: f64, right: f64) {
    let trimmed = buffer.trim();
    if !trimmed.is_empty() {
        runs.push(Run {
            x,
            y,
            right,
            text: trimmed.to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{PlacedChar, glyph_runs};

    fn glyphs(y: f64, x: f64, text: &str) -> Vec<PlacedChar> {
        text.chars()
            .enumerate()
            .map(|(i, ch)| {
                let left = x + 5.0 * i as f64;
                PlacedChar {
                    x: left,
                    y,
                    left,
                    right: left + 4.5,
                    font: "F".to_string(),
                    size: 8.0,
                    text: ch.to_string(),
                }
            })
            .collect()
    }

    #[test]
    fn a_text_printed_over_another_line_is_a_run_of_its_own() {
        let mut items = glyphs(336.5, 56.0, "N**a");
        items.extend(glyphs(335.9, 19.4, "JAWA,KOTA,DESA"));
        let texts: Vec<(f64, String)> = glyph_runs(items)
            .into_iter()
            .map(|run| (run.x, run.text))
            .collect();
        assert_eq!(
            texts,
            [
                (56.0, "N**a".to_string()),
                (19.4, "JAWA,KOTA,DESA".to_string())
            ]
        );
    }
}
