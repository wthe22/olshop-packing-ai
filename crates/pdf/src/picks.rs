//! The pick pages: one table across the page, as the Summary screen shows the picks. Under column
//! heads, each pick's units in bold, the item's name and its variation in columns of their own; an
//! item's name once over the variations that follow it, a rule under each item, and an item's pick
//! of no variation beside its others saying so. An item that does not fit at the foot of a page
//! starts on the next one; one taller than a page breaks between its variations, its name again
//! over the rest.

use std::collections::BTreeSet;

use crate::facts::{
    GAP_ABOVE_BAR, GAP_BELOW_BAR, GAP_BELOW_SECTION, ROW_H, ROW_PT, RULE_GAP, TEXT_RIGHT, TEXT_X,
    draw_bar, draw_rule, new_page,
};
use crate::page::fonts::Font;
use crate::page::measure::Measure;
use crate::page::{BAR_H, BODY_TOP, BOTTOM, Builder, CELL_MARGIN, Cell};
use crate::summary_view::Pick;

/// The units' column: their numbers end at its right, 1 mm in.
const UNITS_W: f32 = 14.0;
/// Where the item's name starts, its variation's, and the room kept between the two.
const ITEM_X: f32 = TEXT_X + 17.0;
const VARIANT_X: f32 = 128.0;
const COLUMN_GAP: f32 = 4.0;
const HEAD_PT: f32 = 9.0;
const HEAD_H: f32 = 5.0;
/// An item's pick of no variation, beside the item's others.
const NO_VARIANT: &str = "No variant";
/// Where an item starts on a page begun with the bar and the column heads, and the room it has
/// there above the rule under it.
const PAGE_TOP: f32 = BODY_TOP + GAP_ABOVE_BAR + BAR_H + GAP_BELOW_BAR + HEAD_H + 2.0 * RULE_GAP;
const PAGE_ROOM: f32 = BOTTOM - PAGE_TOP - 2.0 * RULE_GAP;

/// The pick part: its bar, the column heads, then each item.
pub(crate) fn draw_picks(
    builder: &mut Builder<'_, '_>,
    heading: &str,
    picks: &[Pick],
    measure: &Measure<'_>,
) {
    let several = several(picks);
    draw_bar(builder, heading, None, HEAD_H + ROW_H + 4.0 * RULE_GAP);
    draw_heads(builder);
    for item in picks.chunk_by(|a, b| a.name == b.name) {
        draw_item(builder, heading, &Item::new(item, &several, measure));
    }
    builder.y += GAP_BELOW_SECTION;
}

/// An item's picks as the page prints them: its name and each variation wrapped in their columns.
struct Item {
    name: Vec<String>,
    rows: Vec<PickRow>,
}

struct PickRow {
    units: String,
    variant: Vec<String>,
}

impl Item {
    fn new(picks: &[Pick], several: &Several<'_>, measure: &Measure<'_>) -> Item {
        let wrap = |text: &str, width: f32| match text {
            "" => Vec::new(),
            text => measure.wrap(text, width - 2.0 * CELL_MARGIN, Font::Arial, ROW_PT),
        };
        let rows = picks
            .iter()
            .map(|pick| {
                let variant = match pick.variant.as_str() {
                    "" if several.contains(pick.name.as_str()) => NO_VARIANT,
                    variant => variant,
                };
                PickRow {
                    units: grouped(pick.units),
                    variant: wrap(variant, TEXT_RIGHT - VARIANT_X),
                }
            })
            .collect();
        Item {
            name: wrap(&picks[0].name, VARIANT_X - COLUMN_GAP - ITEM_X),
            rows,
        }
    }

    /// The height of the name over `rows`, without the rule under them.
    fn height(&self, rows: &[PickRow]) -> f32 {
        let lines: usize = rows.iter().map(PickRow::lines).sum();
        ROW_H * self.name.len().max(lines) as f32
    }
}

impl PickRow {
    fn lines(&self) -> usize {
        self.variant.len().max(1)
    }
}

/// The item whole where it fits; else from the next page; and one taller than a page in pieces.
fn draw_item(builder: &mut Builder<'_, '_>, heading: &str, item: &Item) {
    let mut rest = &item.rows[..];
    // On a page just begun, a piece of at least one row is drawn whatever its height.
    let mut fresh = false;
    while !rest.is_empty() {
        let room = BOTTOM - builder.y - 2.0 * RULE_GAP;
        let take = if item.height(rest) <= room {
            rest.len()
        } else if item.height(rest) <= PAGE_ROOM && !fresh {
            0
        } else {
            (1..rest.len())
                .rev()
                .find(|&n| item.height(&rest[..n]) <= room)
                .unwrap_or(usize::from(fresh))
        };
        if take > 0 {
            draw_rows(builder, &item.name, &rest[..take]);
            rest = &rest[take..];
        }
        if !rest.is_empty() {
            continue_page(builder, heading);
            fresh = true;
        }
    }
}

/// The name beside the first of `rows`, the rows' units and variations, and the rule under them.
fn draw_rows(builder: &mut Builder<'_, '_>, name: &[String], rows: &[PickRow]) {
    let top = builder.y;
    for (index, line) in name.iter().enumerate() {
        text(builder, ITEM_X, top + ROW_H * index as f32, line);
    }
    let mut y = top;
    for row in rows {
        builder.cell_right(
            Cell {
                x: TEXT_X,
                y,
                h: ROW_H,
                size_pt: ROW_PT,
                font: Font::ArialBold,
                text: &row.units,
            },
            UNITS_W,
        );
        for (index, line) in row.variant.iter().enumerate() {
            text(builder, VARIANT_X, y + ROW_H * index as f32, line);
        }
        y += ROW_H * row.lines() as f32;
    }
    draw_rule(builder, top + (y - top).max(ROW_H * name.len() as f32));
}

fn text(builder: &mut Builder<'_, '_>, x: f32, y: f32, text: &str) {
    builder.cell(Cell {
        x,
        y,
        h: ROW_H,
        size_pt: ROW_PT,
        font: Font::Arial,
        text,
    });
}

/// *Units*, *Item* and *Variant* over their columns.
fn draw_heads(builder: &mut Builder<'_, '_>) {
    let top = builder.y;
    let head = |x, text| Cell {
        x,
        y: top,
        h: HEAD_H,
        size_pt: HEAD_PT,
        font: Font::ArialBold,
        text,
    };
    builder.cell_right(head(TEXT_X, "Units"), UNITS_W);
    builder.cell(head(ITEM_X, "Item"));
    builder.cell(head(VARIANT_X, "Variant"));
    draw_rule(builder, top + HEAD_H);
}

fn continue_page(builder: &mut Builder<'_, '_>, heading: &str) {
    new_page(builder);
    draw_bar(builder, &format!("{heading} (continued)"), None, 0.0);
    draw_heads(builder);
}

/// The items of more than one pick.
type Several<'p> = BTreeSet<&'p str>;

fn several(picks: &[Pick]) -> Several<'_> {
    let mut seen = BTreeSet::new();
    picks
        .iter()
        .filter(|pick| !seen.insert(pick.name.as_str()))
        .map(|pick| pick.name.as_str())
        .collect()
}

/// Thousands separated by commas: `1,234`.
fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests;
