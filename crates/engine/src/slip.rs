//! The slip table read by position: the columns of a page's packing slip, and the rows between
//! them.

use std::cmp::Ordering;
use std::sync::OnceLock;

use regex::Regex;

use crate::text::{PageText, Run};

const COLUMN_TOLERANCE: f64 = 3.0; // a column starts this much left of its header word
const LINE_TOLERANCE: f64 = 0.6; // a run a hair above a row's y still belongs to that row
const EXCLUDED: [&str; 3] = ["Order ID", "Qty Total", "Customer Message"];
const DEFAULT_VARIATION: &str = "Default";
// A cell's text stops at least this far left of the next column (the Shopee-style slip's measure):
// a line that one more character would take past it is full.
const EDGE_POINTS: f64 = 2.0;

/// One slip row: the Product Name, the variation (``""`` when the slip says `Default`), the
/// Seller SKU and the quantity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlipLine {
    pub name: String,
    pub variation: String,
    pub seller_sku: String,
    pub quantity: i64,
}

/// The slip table of one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slip {
    pub lines: Vec<SlipLine>,
    pub qty_total: Option<i64>,
    pub customer_message: String,
}

/// The job of one slip column: which value of a `SlipLine` its cell holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColumnRole {
    Name,
    Variation,
    SellerSku,
    Qty,
}

/// A slip's table header: its four words left to right, each with the role of its column.
struct SlipHeader {
    words: [(&'static str, ColumnRole); 4],
    /// How the style's instant-service label, whose tracking ID is read after a caption, wraps a
    /// cell.
    instant_wrap: Wrap,
}

/// The TikTok and Tokopedia slip; its `SKU` column holds the variation.
const ENGLISH_SLIP: SlipHeader = SlipHeader {
    words: [
        ("Product Name", ColumnRole::Name),
        ("SKU", ColumnRole::Variation),
        ("Seller SKU", ColumnRole::SellerSku),
        ("Qty", ColumnRole::Qty),
    ],
    instant_wrap: Wrap::Word,
};

/// The Shopee-style slip: the same three cells under Indonesian names, and its `SKU` column
/// holds the seller SKU where the English slip's holds the variation.
const SHOPEE_SLIP: SlipHeader = SlipHeader {
    words: [
        ("Nama Produk", ColumnRole::Name),
        ("SKU", ColumnRole::SellerSku),
        ("Variasi", ColumnRole::Variation),
        ("Qty", ColumnRole::Qty),
    ],
    instant_wrap: Wrap::Character,
};

const SLIP_HEADERS: [SlipHeader; 2] = [ENGLISH_SLIP, SHOPEE_SLIP];

/// Where a slip breaks a cell's text that does not fit on one line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrap {
    /// Between words: the lines join with a space, except after `-` and after a line cut inside a
    /// word too long for the column.
    Word,
    /// At any character, inside a word too (the Shopee-style instant label): the lines join with
    /// nothing between. A break that fell on a space loses that space.
    Character,
}

fn int_re() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"^-?\d+$").expect("built-in slip int regex"))
}

fn is_int(text: &str) -> bool {
    int_re().is_match(text)
}

fn cmp_asc(a: f64, b: f64) -> Ordering {
    a.total_cmp(&b)
}

/// The slip table of one page, or `None` when the page carries no slip header. `captioned`: the
/// page's tracking ID was read after a caption (an instant-service label).
pub fn read_slip(page: &PageText, captioned: bool) -> Option<Slip> {
    let runs = &page.runs;
    let (header_y, columns, header) = find_header(runs, page.width)?;
    let wrap = if captioned {
        header.instant_wrap
    } else {
        Wrap::Word
    };
    let table_end = table_end(runs, header_y);
    let rows = rows(runs, &columns, header_y, table_end);
    let lower_bound = table_end.unwrap_or(f64::NEG_INFINITY);
    let lines = cells(runs, &columns, &rows, lower_bound, wrap)
        .into_iter()
        .map(|(cells, quantity)| slip_line(&columns, &cells, quantity))
        .collect();
    Some(Slip {
        lines,
        qty_total: qty_total(runs),
        customer_message: customer_message(runs),
    })
}

struct Column {
    role: ColumnRole,
    /// The header word's x less `COLUMN_TOLERANCE`.
    left: f64,
    /// The next column's word x, the page width after the last.
    right: f64,
}

/// A row of the table, at the height of its Qty value.
struct Row {
    y: f64,
    quantity: i64,
}

/// The header line's y, its columns and the header found: the first line that holds one of the
/// slip headers.
fn find_header(runs: &[Run], page_width: f64) -> Option<(f64, Vec<Column>, &'static SlipHeader)> {
    for line in lines(runs) {
        let (text, starts) = joined(&line);
        for header in &SLIP_HEADERS {
            if let Some(columns) = columns_of(&text, &starts, header, page_width) {
                return Some((line[0].y, columns, header));
            }
        }
    }
    None
}

/// The page's runs grouped into lines: a run joins a line while its y is within
/// `LINE_TOLERANCE` of the line's first run. Each line's runs are in x order.
fn lines(runs: &[Run]) -> Vec<Vec<&Run>> {
    let mut sorted: Vec<&Run> = runs.iter().collect();
    sorted.sort_by(|a, b| cmp_asc(b.y, a.y).then_with(|| cmp_asc(a.x, b.x)));
    let mut lines: Vec<Vec<&Run>> = Vec::new();
    for run in sorted {
        match lines.last_mut() {
            Some(line) if (line[0].y - run.y).abs() < LINE_TOLERANCE => line.push(run),
            _ => lines.push(vec![run]),
        }
    }
    lines
}

/// The line's text — its runs' texts joined with no separator — and each run's start offset.
/// Joining without a separator is what lets a header word the style splits across two runs
/// (`V` + `ariasi`) be found.
fn joined<'a>(line: &[&'a Run]) -> (String, Vec<(&'a Run, usize)>) {
    let mut text = String::new();
    let mut starts = Vec::with_capacity(line.len());
    for run in line {
        starts.push((*run, text.len()));
        text.push_str(&run.text);
    }
    (text, starts)
}

/// The columns of a header whose four words sit in this line's text at strictly increasing
/// offsets; `None` when the line does not hold the header.
fn columns_of(
    text: &str,
    starts: &[(&Run, usize)],
    header: &SlipHeader,
    page_width: f64,
) -> Option<Vec<Column>> {
    let xs = word_xs(text, starts, header)?;
    let mut columns = Vec::with_capacity(xs.len());
    for (index, (_, role)) in header.words.iter().enumerate() {
        let right = xs.get(index + 1).copied().unwrap_or(page_width);
        columns.push(Column {
            role: *role,
            left: xs[index] - COLUMN_TOLERANCE,
            right,
        });
    }
    Some(columns)
}

/// The x of the run holding each of the header's words, in header order; `None` when a word is
/// missing or comes before an earlier one.
fn word_xs(text: &str, starts: &[(&Run, usize)], header: &SlipHeader) -> Option<Vec<f64>> {
    let mut xs = Vec::with_capacity(header.words.len());
    let mut from = 0usize;
    for (word, _) in header.words.iter() {
        let at = text[from..].find(*word)? + from;
        xs.push(run_at(starts, at).x);
        from = at + word.len();
    }
    Some(xs)
}

/// The run whose text holds the character at byte `offset`.
fn run_at<'a>(starts: &[(&'a Run, usize)], offset: usize) -> &'a Run {
    starts
        .iter()
        .rev()
        .find(|(_, start)| *start <= offset)
        .map(|(run, _)| *run)
        .expect("the line's first run holds the first character")
}

/// The y of the caption that ends the slip's table: `Qty Total:` on the TikTok and Tokopedia
/// slips, `Pesan:` on the Shopee-style one, whose table prints no total: the first under the
/// header, so nothing the label prints above it ends the table. The runs below it — the caption's value and the footer's tracking IDs — are not
/// part of the last row.
fn table_end(runs: &[Run], header_y: f64) -> Option<f64> {
    runs.iter()
        .filter(|run| {
            run.y < header_y - LINE_TOLERANCE
                && (run.text.starts_with("Qty Total") || run.text.starts_with("Pesan:"))
        })
        .map(|run| run.y)
        .reduce(f64::max)
}

/// The captions of the slip's own lines; what stands on such a line is no part of an item.
fn own_captions(runs: &[Run]) -> Vec<&Run> {
    (runs.iter())
        .filter(|run| EXCLUDED.iter().any(|caption| run.text.starts_with(caption)))
        .collect()
}

fn same_line(a: &Run, b: &Run) -> bool {
    (a.y - b.y).abs() < LINE_TOLERANCE
}

/// Which of the page's runs are the seller's and the buyer's own words, `None` on a page with no
/// slip: the rows of the table, between its header row and the caption that ends it (the page's
/// foot on a page the table runs off), and the buyer's message on its caption's line. The slip's
/// own lines in that band — `Order ID`, `Qty Total`, `Customer Message` — are not, nor what the
/// rest of the page prints.
pub(crate) fn free_words(page: &PageText) -> Option<Vec<bool>> {
    let runs = &page.runs;
    let (header_y, ..) = find_header(runs, page.width)?;
    let end = table_end(runs, header_y);
    let own = own_captions(runs);
    let message: Vec<&Run> = (runs.iter())
        .filter(|run| run.text == "Customer Message" || run.text.starts_with("Pesan:"))
        .collect();
    let free = runs.iter().map(|run| {
        let in_rows = run.y < header_y - LINE_TOLERANCE
            && end.is_none_or(|end| run.y > end + LINE_TOLERANCE)
            && !own.iter().any(|caption| same_line(caption, run));
        let said = (message.iter()).any(|caption| same_line(caption, run) && run.x >= caption.x);
        in_rows || said
    });
    Some(free.collect())
}

/// The number the slip prints beside its `Qty Total:` caption; the cross-check against the sum of
/// the rows' quantities.
fn qty_total(runs: &[Run]) -> Option<i64> {
    let caption = runs.iter().find(|run| run.text.starts_with("Qty Total"))?;
    runs.iter()
        .find(|other| {
            other.x > caption.x
                && (other.y - caption.y).abs() < LINE_TOLERANCE
                && is_int(&other.text)
        })
        .and_then(|other| other.text.parse::<i64>().ok())
}

/// The table's rows, top first; a row starts at each Qty value.
fn rows(runs: &[Run], columns: &[Column], header_y: f64, table_end: Option<f64>) -> Vec<Row> {
    let quantities = columns
        .iter()
        .find(|column| column.role == ColumnRole::Qty)
        .expect("Qty column");
    let mut result = Vec::new();
    for run in runs {
        if !(quantities.left <= run.x && run.x < quantities.right) {
            continue;
        }
        if run.y >= header_y - LINE_TOLERANCE {
            continue;
        }
        if let Some(end) = table_end
            && run.y <= end + LINE_TOLERANCE
        {
            continue;
        }
        // A number too long, or in full-width digits, is no quantity.
        if is_int(&run.text)
            && let Ok(quantity) = run.text.parse::<i64>()
        {
            result.push(Row { y: run.y, quantity });
        }
    }
    result.sort_by(|a, b| cmp_asc(b.y, a.y));
    result
}

/// Each row's cells, the last row reaching down to `lower_bound`.
fn cells(
    runs: &[Run],
    columns: &[Column],
    rows: &[Row],
    lower_bound: f64,
    wrap: Wrap,
) -> Vec<(Vec<String>, i64)> {
    let own = own_captions(runs);
    let mut out = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let low = if index + 1 < rows.len() {
            rows[index + 1].y
        } else {
            lower_bound
        };
        let mut result = Vec::new();
        for column in columns {
            let mut pieces: Vec<&Run> = runs
                .iter()
                .filter(|r| {
                    column.left <= r.x
                        && r.x < column.right
                        && low < r.y
                        && r.y <= row.y + LINE_TOLERANCE
                        && !own.iter().any(|caption| same_line(caption, r))
                })
                .collect();
            result.push(join(&mut pieces, wrap, column.right));
        }
        out.push((result, row.quantity));
    }
    out
}

/// One row's cells placed by their columns' roles; a variation cell of `Default` is stored as
/// no variation.
fn slip_line(columns: &[Column], cells: &[String], quantity: i64) -> SlipLine {
    let mut line = SlipLine {
        name: String::new(),
        variation: String::new(),
        seller_sku: String::new(),
        quantity,
    };
    for (column, cell) in columns.iter().zip(cells) {
        match column.role {
            ColumnRole::Name => line.name = cell.clone(),
            ColumnRole::Variation => {
                if cell != DEFAULT_VARIATION {
                    line.variation = cell.clone();
                }
            }
            ColumnRole::SellerSku => line.seller_sku = cell.clone(),
            // The quantity is the row's Qty cell, which `rows` already read as the row's key.
            ColumnRole::Qty => {}
        }
    }
    line
}

/// Top-to-bottom, left-to-right; between lines as `wrap` says, in a column whose next one starts
/// at `edge`.
fn join(pieces: &mut [&Run], wrap: Wrap, edge: f64) -> String {
    pieces.sort_by(|a, b| cmp_asc(b.y, a.y).then_with(|| cmp_asc(a.x, b.x)));
    let mut out = String::new();
    // Where the line being joined starts in `out`, and its right edge.
    let (mut line_start, mut line_right) = (0, f64::NEG_INFINITY);
    let mut last_y: Option<f64> = None;
    for run in pieces.iter() {
        let same_line = last_y.is_some_and(|y| (y - run.y).abs() < LINE_TOLERANCE);
        let glued = match wrap {
            Wrap::Word => {
                out.ends_with('-')
                    || (!same_line && cut_in_word(&out[line_start..], line_right, run, edge))
            }
            Wrap::Character => !same_line,
        };
        if !out.is_empty() && !glued {
            out.push(' ');
        }
        if !same_line {
            line_start = out.len();
            line_right = run.right;
        }
        line_right = line_right.max(run.right);
        last_y = Some(run.y);
        out.push_str(&run.text);
    }
    out
}

/// A word-wrapped `line` ending at `right` was cut inside a word too long for the column: it holds
/// no space, and the `next` line's first character would not have fit after it before `edge`.
fn cut_in_word(line: &str, right: f64, next: &Run, edge: f64) -> bool {
    let first = (next.right - next.x) / next.text.chars().count().max(1) as f64;
    !line.is_empty() && !line.contains(' ') && right + first > edge - EDGE_POINTS
}

fn customer_message(runs: &[Run]) -> String {
    for run in runs {
        if run.text == "Customer Message" {
            let mut pieces: Vec<&Run> = runs
                .iter()
                .filter(|p| {
                    (p.y - run.y).abs() < LINE_TOLERANCE
                        && p.x > run.x
                        && p.text != ":"
                        && p.text != "\u{FF1A}"
                })
                .collect();
            // By x first, then y, then the text.
            pieces.sort_by(|a, b| {
                cmp_asc(a.x, b.x)
                    .then_with(|| cmp_asc(a.y, b.y))
                    .then_with(|| a.text.cmp(&b.text))
            });
            return pieces
                .iter()
                .map(|p| p.text.clone())
                .collect::<Vec<_>>()
                .join(" ");
        }
    }
    String::new()
}
