//! An item's Seller SKU in the summary PDFs: a column of its own, in Consolas and smaller than the
//! row's text, so a code reads apart from the names beside it.

use crate::page::fonts::Font;
use crate::page::measure::Measure;
use crate::page::{Builder, CELL_MARGIN, Cell};
use crate::section::ROW_H;

/// The column's width: 22 characters, the longest SKU seen, stand on one line.
pub(crate) const SKU_W: f32 = 41.0;
/// The room kept between the SKUs and the column before them.
pub(crate) const COLUMN_GAP: f32 = 3.0;
const SKU_PT: f32 = 9.0;

/// The lines a SKU takes in its column, none for no SKU: a SKU has no spaces to wrap at, so a longer
/// one goes on in the next line after the last character that fits.
pub(crate) fn sku_lines(sku: Option<&str>, measure: &Measure<'_>) -> Vec<String> {
    // Every Consolas character advances alike; a text's width leaves out the room around its ends.
    let width = |text| measure.width_mm(text, Font::Consola, SKU_PT);
    let character = width("00") - width("0");
    let fitting = ((SKU_W - 2.0 * CELL_MARGIN) / character) as usize;
    let characters: Vec<char> = sku.unwrap_or_default().chars().collect();
    characters
        .chunks(fitting.max(1))
        .map(|line| line.iter().collect())
        .collect()
}

/// The SKU's lines from `x`, the first in the row that starts at `top`.
pub(crate) fn draw_sku(builder: &mut Builder<'_, '_>, x: f32, top: f32, lines: &[String]) {
    for (index, text) in lines.iter().enumerate() {
        builder.cell(Cell {
            x,
            y: top + ROW_H * index as f32,
            h: ROW_H,
            size_pt: SKU_PT,
            font: Font::Consola,
            text,
        });
    }
}

#[cfg(test)]
mod tests;
