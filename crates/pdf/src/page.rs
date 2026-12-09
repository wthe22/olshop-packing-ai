//! The A4 page the summary PDFs are drawn on: the page geometry in millimetres and the drawing
//! operations a page is made of.
//!
//! The geometry, in millimetres: a cell's text baseline sits at `top + 0.5*h + 0.3*font_size`
//! and a left-aligned cell indents its text by the 1 mm cell margin. Wrapping width is the
//! column width minus twice that margin.

pub(crate) mod emit;
pub(crate) mod fonts;
pub(crate) mod measure;

use self::fonts::Font;
use self::measure::{Measure, PT_PER_MM};

// Layout constants, millimetres.
pub(crate) const PAGE_H: f32 = 297.0;
pub(crate) const MARGIN: f32 = 10.0;
pub(crate) const BOTTOM: f32 = PAGE_H - MARGIN; // 287
pub(crate) const CELL_MARGIN: f32 = 1.0;
/// The page header's height: title 7 + counts line 5 + the 1 mm gap.
const HEADER_H: f32 = 13.0;
/// Where the body starts on every page — below the header, never at the top margin, or the first
/// row of the body is printed over the title and the counts line.
pub(crate) const BODY_TOP: f32 = MARGIN + HEADER_H; // 23
pub(crate) const BAR_H: f32 = 6.5; // heading bar height

/// One drawing operation, in millimetres from the page's top-left.
#[derive(Clone, Debug)]
pub(crate) enum Op {
    Text {
        x: f32,
        /// Baseline distance from the page top.
        baseline: f32,
        size_pt: f32,
        font: Font,
        text: String,
    },
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    },
    Fill {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
    },
}

/// One piece of text a page draws: where it sits (millimetres from the page's top-left, `y` is
/// the cell's top), the cell's height and the font.
pub(crate) struct Cell<'t> {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) h: f32,
    pub(crate) size_pt: f32,
    pub(crate) font: Font,
    pub(crate) text: &'t str,
}

pub(crate) struct Builder<'m, 'a> {
    pub(crate) pages: Vec<Vec<Op>>,
    pub(crate) y: f32,
    measure: &'m Measure<'a>,
}

impl<'m, 'a> Builder<'m, 'a> {
    pub(crate) fn new(measure: &'m Measure<'a>) -> Builder<'m, 'a> {
        Builder {
            pages: vec![Vec::new()],
            y: BODY_TOP,
            measure,
        }
    }

    fn ops(&mut self) -> &mut Vec<Op> {
        self.pages.last_mut().expect("at least one page")
    }

    /// A baseline for a cell of height `h` at top `y_top`.
    fn baseline(y_top: f32, h: f32, size_pt: f32) -> f32 {
        y_top + 0.5 * h + 0.3 * (size_pt / PT_PER_MM)
    }

    /// Left-aligned cell text, indented by the cell margin.
    pub(crate) fn cell(&mut self, cell: Cell<'_>) {
        let baseline = Self::baseline(cell.y, cell.h, cell.size_pt);
        self.ops().push(Op::Text {
            x: cell.x + CELL_MARGIN,
            baseline,
            size_pt: cell.size_pt,
            font: cell.font,
            text: cell.text.to_string(),
        });
    }

    /// Right-aligned text inside a cell of width `w`: its advance, not its ink, ends at the edge,
    /// so the digits of numbers right-aligned on one edge stand under each other.
    pub(crate) fn cell_right(&mut self, cell: Cell<'_>, w: f32) {
        let width = self.measure.advance_mm(cell.text, cell.font, cell.size_pt);
        let baseline = Self::baseline(cell.y, cell.h, cell.size_pt);
        self.ops().push(Op::Text {
            x: cell.x + w - CELL_MARGIN - width,
            baseline,
            size_pt: cell.size_pt,
            font: cell.font,
            text: cell.text.to_string(),
        });
    }

    pub(crate) fn fill(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.ops().push(Op::Fill { x, y, w, h });
    }

    pub(crate) fn horizontal_line(&mut self, x1: f32, y: f32, x2: f32) {
        self.ops().push(Op::Line {
            x1,
            y1: y,
            x2,
            y2: y,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::fonts::{cid_required, segments};

    /// Which characters are drawn with the CID font, and — the part the text layer depends on —
    /// that no CID run ever holds a character the CID font encodes wrongly (a plain space becomes
    /// U+00A0, `-` U+00AD, `·` U+A78F, so a run with one of those in it would spoil a viewer's
    /// text layer).
    #[test]
    fn only_the_characters_pdfium_encodes_wrongly_use_the_cid_font() {
        // The header, the counts line and plain names: one run, no CID font.
        for text in [
            "Summary · 2026-10-11 · batch 1",
            "54 orders · 77 units · printed 13:15",
            "Sepatu Standar Samping Motor",
            "Pick summary (units to take from stock)",
        ] {
            let parts = segments(text);
            assert_eq!(parts.len(), 1, "{text:?} is one run: {parts:?}");
            assert!(!parts[0].1, "{text:?} needs no CID font");
        }

        // An item line: only the `×` needs the CID font; the `—` is a plain run of its own, so the
        // text after it starts at its true origin.
        assert_eq!(
            segments("Sepatu Standar Samping Motor — honda  ×1"),
            vec![
                ("Sepatu Standar Samping Motor ", false),
                ("—", false),
                (" honda  ", false),
                ("×", true),
                ("1", false),
            ]
        );
        assert_eq!(segments("——"), vec![("—", false), ("—", false)]);

        // Characters PDFium writes as `ÿ` each get their own run — the spaces between them stay
        // plain, and no run mixes the two.
        let parts = segments("Kabel Ñ ² ® ñ ½° ±");
        assert!(
            parts.len() > 3,
            "each such character is its own run: {parts:?}"
        );
        for (chunk, cid) in &parts {
            for ch in chunk.chars() {
                assert_eq!(
                    *cid,
                    cid_required(ch),
                    "{ch:?} in run {chunk:?} needs the CID font: {cid}"
                );
            }
        }
    }
}
