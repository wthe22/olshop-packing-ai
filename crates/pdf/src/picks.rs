//! The pick pages: one table across the page, as the Summary screen shows the picks one row a
//! variation. Under column heads, each pick's units in bold (on the summary of several dates with
//! their share of all units beside them), its item's name, its variation and its Seller SKU in columns
//! of their own, a rule under each row; every row names its item, so a row reads on its own, and an item's pick of
//! no variation beside its others says so. A row that does not fit at the foot of a page starts the
//! next one, under the bar again and the heads.

use std::collections::BTreeSet;

use crate::facts::{
    GAP_BELOW_SECTION, ROW_H, ROW_PT, RULE_GAP, SHARE_W, TEXT_RIGHT, TEXT_X, draw_bar, draw_rule,
    new_page, share,
};
use crate::page::fonts::Font;
use crate::page::measure::Measure;
use crate::page::{BOTTOM, Builder, CELL_MARGIN, Cell};
use crate::sku::{COLUMN_GAP, SKU_W, draw_sku, sku_lines};
use crate::summary_view::Pick;

/// The units' column: their numbers end at its right, 1 mm in.
const UNITS_W: f32 = 14.0;
/// Where the item's name starts, its variation and its SKU.
const ITEM_X: f32 = TEXT_X + 17.0;
const VARIANT_X: f32 = 110.0;
const SKU_X: f32 = TEXT_RIGHT - SKU_W;
const HEAD_PT: f32 = 9.0;
const HEAD_H: f32 = 5.0;
/// An item's pick of no variation, beside the item's others.
const NO_VARIANT: &str = "No variant";

/// The pick part: its bar, the column heads, then each pick a row; with `shares`, each pick's share
/// of all units beside its units.
pub(crate) fn draw_picks(
    builder: &mut Builder<'_, '_>,
    heading: &str,
    picks: &[Pick],
    shares: bool,
    measure: &Measure<'_>,
) {
    let several = several(picks);
    let table = Table::new(picks, shares);
    draw_bar(builder, heading, None, HEAD_H + ROW_H + 4.0 * RULE_GAP);
    draw_heads(builder, table);
    for pick in picks {
        let row = PickRow::new(pick, &several, table, measure);
        // A page just begun takes the row whatever its height.
        if row.height() > BOTTOM - builder.y - 2.0 * RULE_GAP {
            continue_page(builder, heading, table);
        }
        draw_row(builder, &row, table);
    }
    builder.y += GAP_BELOW_SECTION;
}

/// Where the item's name starts, and the units of every pick when each row prints its share of them.
#[derive(Clone, Copy)]
struct Table {
    item_x: f32,
    total: Option<u64>,
}

impl Table {
    fn new(picks: &[Pick], shares: bool) -> Table {
        match shares {
            true => Table {
                item_x: ITEM_X + SHARE_W,
                total: Some(picks.iter().map(|pick| pick.units.unsigned_abs()).sum()),
            },
            false => Table {
                item_x: ITEM_X,
                total: None,
            },
        }
    }
}

/// A pick as the page prints it: its units and their share, its item's name, its variation and its
/// SKU wrapped in their columns.
struct PickRow {
    units: String,
    share: Option<String>,
    name: Vec<String>,
    variant: Vec<String>,
    sku: Vec<String>,
}

impl PickRow {
    fn new(pick: &Pick, several: &Several<'_>, table: Table, measure: &Measure<'_>) -> PickRow {
        let wrap = |text: &str, width: f32| match text {
            "" => Vec::new(),
            text => measure.wrap(text, width - 2.0 * CELL_MARGIN, Font::Arial, ROW_PT),
        };
        let variant = match pick.variant.as_str() {
            "" if several.contains(pick.name.as_str()) => NO_VARIANT,
            variant => variant,
        };
        PickRow {
            units: grouped(pick.units),
            share: (table.total).map(|total| share(pick.units.unsigned_abs(), total)),
            name: wrap(&pick.name, VARIANT_X - COLUMN_GAP - table.item_x),
            variant: wrap(variant, SKU_X - COLUMN_GAP - VARIANT_X),
            sku: sku_lines(pick.sku.as_deref(), measure),
        }
    }

    /// The row's height without the rule under it: the most lines a column of it takes.
    fn height(&self) -> f32 {
        let lines = self.name.len().max(self.variant.len()).max(self.sku.len());
        ROW_H * lines.max(1) as f32
    }
}

/// The row's units, their share, name, variation and SKU, and the rule under it.
fn draw_row(builder: &mut Builder<'_, '_>, row: &PickRow, table: Table) {
    let top = builder.y;
    let cell = |text, font| Cell {
        x: TEXT_X,
        y: top,
        h: ROW_H,
        size_pt: ROW_PT,
        font,
        text,
    };
    builder.cell_right(cell(&row.units, Font::ArialBold), UNITS_W);
    if let Some(share) = &row.share {
        builder.cell_right(cell(share, Font::Arial), UNITS_W + SHARE_W);
    }
    for (x, lines) in [(table.item_x, &row.name), (VARIANT_X, &row.variant)] {
        for (index, line) in lines.iter().enumerate() {
            text(builder, x, top + ROW_H * index as f32, line);
        }
    }
    draw_sku(builder, SKU_X, top, &row.sku);
    draw_rule(builder, top + row.height());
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

/// *Units*, *Item*, *Variant* and *SKU* over their columns; the shares' column has no head, its `%` says it.
fn draw_heads(builder: &mut Builder<'_, '_>, table: Table) {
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
    builder.cell(head(table.item_x, "Item"));
    builder.cell(head(VARIANT_X, "Variant"));
    builder.cell(head(SKU_X, "SKU"));
    draw_rule(builder, top + HEAD_H);
}

fn continue_page(builder: &mut Builder<'_, '_>, heading: &str, table: Table) {
    new_page(builder);
    draw_bar(builder, &format!("{heading} (continued)"), None, 0.0);
    draw_heads(builder, table);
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
