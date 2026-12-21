//! The summary PDF of a batch (summary-pdf.md), each part from a new page: the facts pages, which
//! say what the batch is so the paper alone can be traced; each group with its numbered order
//! contents; and the pick pages, what to take from stock. The verifier reads the header's counts,
//! the ledger and each group bar's counts back as text, so their words are fixed and their numbers
//! have no thousands separator. The day summary is drawn the same way from its own parts.

pub(crate) mod content;

use std::collections::BTreeMap;
use std::path::Path;

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::PdfId;
use packing_engine::names::Names;
use packing_engine::record::{BatchSaved, of_account};
use pdfium_render::prelude::Pdfium;

use crate::PdfError;
use crate::facts::{
    Columns, GAP_BELOW_SECTION, ROW_H, ROW_PT, RULE_GAP, Row, SHARE_W, TEXT_RIGHT, TEXT_X, count,
    draw_bar, draw_rows, draw_rule, draw_section, keep_together, kept_lines, new_page, share,
};
use crate::page::emit::{emit, header_ops};
use crate::page::fonts::{FONT_DIR, Font};
use crate::page::measure::Measure;
use crate::page::{BODY_TOP, BOTTOM, Builder, CELL_MARGIN, Cell, Op};
use crate::picks::draw_picks;
use crate::range_summary::days_section;
use crate::sku::{COLUMN_GAP, SKU_W, draw_sku, sku_lines};
use crate::summary_view::{BatchInputs, PICKS_HEADING, Part, SummaryView, Totals};

use self::content::ContentRow;

/// The width of an order content's count of orders, at the right edge.
const COUNT_W: f32 = 20.0;
/// The items of an order content whose orders have no packing list.
const NO_CONTENTS: &str = "No packing list";
/// A line under a group's bar, its label order: a little smaller than a row.
const NOTE_PT: f32 = 9.5;
const NOTE_H: f32 = 5.0;
/// How far a batch's files and ledger stand in from the line that names the batch.
const INPUT_INDENT: f32 = 4.0;

pub struct SummaryFacts<'a> {
    pub date: Date,
    /// The batch's record, its group PDFs already in `outputs`.
    pub record: &'a BatchSaved,
    /// The account whose summary this is (summary-pdf.md, *One account*); none: all accounts.
    pub account: Option<&'a str>,
    /// The app version the PDF prints.
    pub app: &'a str,
    /// What the couriers and the items are called.
    pub names: Names<'a>,
    /// The accounts of `config.toml`, which give each order its account by its shop.
    pub accounts: &'a [Account],
    /// The shops of each input of the date, as `day.toml` keeps them.
    pub input_shops: &'a BTreeMap<PdfId, Vec<String>>,
}

/// The batch's summary as its parts: the facts, each group, the picks.
pub fn summary_view(facts: &SummaryFacts<'_>) -> SummaryView {
    let whole = facts.record;
    let mine = facts
        .account
        .map(|account| of_account(whole, account, facts.accounts));
    let record = mine.as_ref().unwrap_or(whole);
    let counts = content::counts(record);
    let groups = content::group_sections(record, facts.names.separators)
        .into_iter()
        .map(|group| Part::Contents {
            heading: format!("{}  {}", group.code, group.name),
            right: format!(
                "{} · {}",
                count(group.orders, "order", "orders"),
                count(group.units as usize, "unit", "units")
            ),
            label_order: Some(format!("Labels: {}", group.label_order)),
            rows: group.contents,
        });
    SummaryView {
        title: format!(
            "Summary · {} · {} · batch {}",
            facts.account.unwrap_or("All accounts"),
            facts.date,
            record.batch
        ),
        counts: format!(
            "{} · {} · {}",
            count(counts.orders, "order", "orders"),
            count(counts.units as usize, "unit", "units"),
            count(counts.groups, "group", "groups")
        ),
        totals: Totals {
            orders: counts.orders,
            units: counts.units,
            batches: 1,
            groups: counts.groups,
        },
        parts: content::facts(record, whole, facts)
            .into_iter()
            .chain(groups)
            .chain(Part::picks(
                PICKS_HEADING,
                content::picks([record], facts.names.separators),
            ))
            .collect(),
        shares: false,
    }
}

/// Write the summary PDF, printed at `printed` (`hh:mm`), and return its page count.
pub fn write_summary(
    pdfium: &Pdfium,
    path: &Path,
    facts: &SummaryFacts<'_>,
    printed: &str,
) -> Result<usize, PdfError> {
    write_view(pdfium, path, &summary_view(facts), printed)
}

/// The inputs: each batch's files and its ledger; on the day summary under a line that names the
/// batch, standing in from it as the Summary screen shows them.
fn draw_inputs(
    builder: &mut Builder<'_, '_>,
    heading: &str,
    batches: &[BatchInputs],
    columns: Columns,
    measure: &Measure<'_>,
) {
    let lines =
        |rows: &[Row]| -> Vec<usize> { rows.iter().map(|row| 1 + row.notes.len()).collect() };
    // The bar keeps on its page what its first batch keeps, so it is never left alone at a foot.
    let first = batches.first().map_or(ROW_H + 2.0 * RULE_GAP, |inputs| {
        let rows = lines(&content::input_rows(inputs));
        match content::input_head(inputs) {
            Some(_) => batch_keep(&rows),
            None => rows
                .first()
                .map_or(0.0, |&n| row_keep(kept_lines(n, n.min(2)))),
        }
    });
    draw_bar(builder, heading, None, first);
    for inputs in batches {
        let rows = content::input_rows(inputs);
        // A day's batch whose files go on over a page names itself in the bar there.
        let (columns, continued) = match content::input_head(inputs) {
            Some(head) => {
                keep_together(builder, batch_keep(&lines(&rows)), heading);
                draw_rows(
                    builder,
                    std::slice::from_ref(&head),
                    columns,
                    measure,
                    heading,
                );
                (
                    columns.indented(INPUT_INDENT),
                    format!("{heading} · {}", head.text),
                )
            }
            None => (columns, heading.to_string()),
        };
        draw_rows(builder, &rows, columns, measure, &continued);
    }
    builder.y += GAP_BELOW_SECTION;
}

/// The room a ruled row of `lines` lines takes.
fn row_keep(lines: usize) -> f32 {
    ROW_H * lines as f32 + 2.0 * RULE_GAP
}

/// The room a batch's line and its rows keep on one page, each row as many lines as `lines` gives
/// it, none wrapped: all of them when they take a third of a page or less, so a page is never left
/// more than a third empty; else the line and what its first file keeps (a long one, its name and
/// its first note).
fn batch_keep(lines: &[usize]) -> f32 {
    let whole = row_keep(1) + lines.iter().map(|&n| row_keep(n)).sum::<f32>();
    match whole <= (BOTTOM - BODY_TOP) / 3.0 {
        true => whole,
        false => {
            row_keep(1)
                + lines
                    .first()
                    .map_or(0.0, |&n| row_keep(kept_lines(n, n.min(2))))
        }
    }
}

/// The key column of every key `view` prints: the batches' groups, the sort rule's codes and the
/// order contents' numbers.
fn key_columns(view: &SummaryView, measure: &Measure<'_>) -> Columns {
    let mut keys: Vec<&str> = Vec::new();
    for part in &view.parts {
        match part {
            Part::Facts(section) | Part::Counts(section) => {
                keys.extend(section.rows.iter().filter_map(|row| row.key.as_deref()));
            }
            Part::Rule { groups, .. } => {
                keys.extend(groups.iter().map(|group| group.code.as_str()))
            }
            Part::Contents { rows, .. } => keys.extend(rows.iter().map(|row| row.number.as_str())),
            Part::Days { .. } | Part::Inputs { .. } | Part::Picks { .. } => {}
        }
    }
    Columns::of_keys(keys, measure)
}

/// The kinds of part the PDF starts a new page between: the counts, the dates and the inputs are
/// facts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PageKind {
    Facts,
    Contents,
    Picks,
}

fn page_kind(part: &Part) -> PageKind {
    match part {
        Part::Facts(_)
        | Part::Counts(_)
        | Part::Rule { .. }
        | Part::Days { .. }
        | Part::Inputs { .. } => PageKind::Facts,
        Part::Contents { .. } => PageKind::Contents,
        Part::Picks { .. } => PageKind::Picks,
    }
}

/// Draw `view`'s parts, a part of another kind than the one before from a new page, under the
/// header of its title and counts, and return its page count.
pub fn write_view(
    pdfium: &Pdfium,
    path: &Path,
    view: &SummaryView,
    printed: &str,
) -> Result<usize, PdfError> {
    let font_dir = Path::new(FONT_DIR);
    let measure = Measure::new(pdfium, font_dir)?;
    let mut builder = Builder::new(&measure);
    let columns = key_columns(view, &measure);
    let mut before = None;
    for part in &view.parts {
        let kind = page_kind(part);
        if before.is_some_and(|before| before != kind) {
            new_page(&mut builder);
        }
        before = Some(kind);
        match part {
            Part::Facts(section) | Part::Counts(section) => {
                draw_section(&mut builder, section, columns, &measure)
            }
            Part::Rule {
                heading,
                label_order,
                groups,
            } => {
                let keep = NOTE_H + RULE_GAP + ROW_H + 2.0 * RULE_GAP;
                draw_bar(&mut builder, heading, None, keep);
                draw_note(&mut builder, label_order, &measure);
                draw_rows(
                    &mut builder,
                    &content::rule_rows(groups),
                    columns,
                    &measure,
                    heading,
                );
                builder.y += GAP_BELOW_SECTION;
            }
            Part::Days { heading, rows } => {
                draw_section(
                    &mut builder,
                    &days_section(heading, rows),
                    columns,
                    &measure,
                );
            }
            Part::Inputs { heading, batches } => {
                draw_inputs(&mut builder, heading, batches, columns, &measure);
            }
            Part::Contents {
                heading,
                right,
                label_order,
                rows,
            } => {
                let note = label_order.as_ref().map_or(0.0, |_| NOTE_H + RULE_GAP);
                draw_bar(&mut builder, heading, Some(right), ROW_H * 2.0 + note);
                if let Some(line) = label_order {
                    draw_note(&mut builder, line, &measure);
                }
                let at = ContentColumns {
                    items_x: columns.text,
                    total: (view.shares).then(|| rows.iter().map(|row| row.orders as u64).sum()),
                };
                for row in rows {
                    draw_content(&mut builder, row, at, &measure, heading);
                }
                builder.y += GAP_BELOW_SECTION;
            }
            Part::Picks { heading, rows } => {
                draw_picks(&mut builder, heading, rows, view.shares, &measure)
            }
        }
    }

    let subtitle = format!("{} · printed {printed}", view.counts);
    let body = builder.pages;
    let count = body.len();
    let pages: Vec<Vec<Op>> = body
        .into_iter()
        .enumerate()
        .map(|(index, ops)| {
            let mut page = header_ops(&view.title, &subtitle, index + 1, count, &measure);
            page.extend(ops);
            page
        })
        .collect();
    emit(pdfium, path, &pages, font_dir, &measure)
}

/// A line of text under a bar, smaller than a row and without a rule: a group's or a rule's label
/// order.
fn draw_note(builder: &mut Builder<'_, '_>, text: &str, measure: &Measure<'_>) {
    for line in measure.wrap(text, TEXT_RIGHT - TEXT_X, Font::Arial, NOTE_PT) {
        builder.cell(Cell {
            x: TEXT_X,
            y: builder.y,
            h: NOTE_H,
            size_pt: NOTE_PT,
            font: Font::Arial,
            text: &line,
        });
        builder.y += NOTE_H;
    }
    builder.y += RULE_GAP;
}

/// Where an order content's items start, and the orders of every content when each prints its
/// share of them.
#[derive(Clone, Copy)]
struct ContentColumns {
    items_x: f32,
    total: Option<u64>,
}

/// An item of an order content in lines: its text wrapped at spaces, and its SKU beside it.
struct ItemLines {
    text: Vec<String>,
    sku: Vec<String>,
}

impl ItemLines {
    /// The content's items, their text in `width`; an order content with no packing list says so.
    fn all(content: &ContentRow, width: f32, measure: &Measure<'_>) -> Vec<ItemLines> {
        if content.items.is_empty() {
            return vec![ItemLines {
                text: vec![NO_CONTENTS.to_string()],
                sku: Vec::new(),
            }];
        }
        content
            .items
            .iter()
            .map(|item| ItemLines {
                text: measure.wrap(&item.text(), width, Font::Arial, ROW_PT),
                sku: sku_lines(item.sku.as_deref(), measure),
            })
            .collect()
    }

    fn height(&self) -> f32 {
        ROW_H * self.text.len().max(self.sku.len()) as f32
    }
}

/// One order content: its number, its items, each with its SKU beside it, and its number of orders at
/// the right, its share of all orders just before it when the summary prints shares; a content that
/// does not fit starts on the next page under its section's bar.
fn draw_content(
    builder: &mut Builder<'_, '_>,
    content: &ContentRow,
    at: ContentColumns,
    measure: &Measure<'_>,
    heading: &str,
) {
    let x = at.items_x;
    let share_w = at.total.map_or(0.0, |_| SHARE_W);
    let sku_x = TEXT_RIGHT - COUNT_W - share_w - SKU_W;
    let items = ItemLines::all(content, sku_x - COLUMN_GAP - x, measure);
    let height = items.iter().map(ItemLines::height).sum::<f32>();
    keep_together(builder, height + 2.0 * RULE_GAP, heading);
    let top = builder.y;
    builder.cell(Cell {
        x: TEXT_X,
        y: top,
        h: ROW_H,
        size_pt: ROW_PT,
        font: Font::ArialBold,
        text: &content.number,
    });
    let mut y = top;
    for item in &items {
        for (index, text) in item.text.iter().enumerate() {
            builder.cell(Cell {
                x,
                y: y + ROW_H * index as f32,
                h: ROW_H,
                size_pt: ROW_PT,
                font: Font::Arial,
                text,
            });
        }
        draw_sku(builder, sku_x, y, &item.sku);
        y += item.height();
    }
    builder.cell_right(
        Cell {
            x: TEXT_RIGHT + CELL_MARGIN - COUNT_W,
            y: top,
            h: ROW_H,
            size_pt: 11.5,
            font: Font::ArialBold,
            text: &content.orders.to_string(),
        },
        COUNT_W,
    );
    if let Some(total) = at.total {
        builder.cell_right(
            Cell {
                x: TEXT_RIGHT + CELL_MARGIN - COUNT_W - SHARE_W,
                y: top,
                h: ROW_H,
                size_pt: ROW_PT,
                font: Font::Arial,
                text: &share(content.orders as u64, total),
            },
            SHARE_W,
        );
    }
    draw_rule(builder, top + height);
}

#[cfg(test)]
pub(crate) mod tests;
