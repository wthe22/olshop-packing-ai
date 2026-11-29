//! `orders.csv`: one row per order of a live batch, in printing order, the field names as headers,
//! an absent value as an empty cell. The last column's header is `schema:X.Y` and its cells are
//! empty: a reader finds the columns by their headers and passes over that one, so a file saved
//! again by Excel (its own quoting, a BOM, CRLF) reads the same.

use jiff::civil::Date;
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::record::{Area, SavedOrder, Weight};
use packing_engine::schema::Schema;

/// The shape of a row has not changed since 2.1.
pub const ORDERS_CSV_SCHEMA: Schema = Schema::new(2, 1);

const HEADER: [&str; 16] = [
    "pdf_num",
    "page_start",
    "page_end",
    "order_id",
    "tracking_id",
    "courier_code",
    "shop",
    "province",
    "city",
    "district",
    "weight_grams",
    "content_id",
    "total_quantity",
    "ship_by_date",
    "batch_id",
    "group_code",
];

/// An order as a row holds it: its batch and its content by `OrderContentID`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    /// The row's line in the file, counted from 1.
    pub line: usize,
    pub batch: BatchId,
    pub content_id: u16,
    /// `content` is 0 until the batch's contents are numbered.
    pub order: SavedOrder,
}

/// The file's text: `rows` as (batch, content ID, order), in their order.
pub(super) fn text<'a>(rows: impl Iterator<Item = (BatchId, u16, &'a SavedOrder)>) -> String {
    let mut out = format!("{},schema:{ORDERS_CSV_SCHEMA}\n", HEADER.join(","));
    for (batch, content_id, order) in rows {
        let some = |value: Option<String>| value.unwrap_or_default();
        let cells = [
            order.pdf.to_string(),
            order.page_start.to_string(),
            order.page_end.to_string(),
            order.order_id.to_string(),
            some(order.tracking_id.as_ref().map(ToString::to_string)),
            some(order.courier.as_ref().map(ToString::to_string)),
            some(order.shop.clone()),
            some(order.area.province.clone()),
            some(order.area.city.clone()),
            some(order.area.district.clone()),
            match order.weight {
                Weight::Grams(grams) => grams.to_string(),
                Weight::NotPrinted => String::new(),
            },
            content_id.to_string(),
            some(order.total_quantity.map(|n| n.to_string())),
            some(order.ship_by_date.map(|d| d.to_string())),
            batch.to_string(),
            order.group.clone(),
        ];
        let row: Vec<String> = cells.iter().map(|cell| quoted(cell)).collect();
        out.push_str(&row.join(","));
        // The schema column's empty cell.
        out.push_str(",\n");
    }
    out
}

/// Every row of the file; the error names the line and what is wrong.
pub(super) fn rows(text: &str) -> Result<Vec<Row>, (usize, String)> {
    let mut records = records(text.strip_prefix('\u{feff}').unwrap_or(text)).into_iter();
    let Some((_, header)) = records.next() else {
        return Err((1, "it has no header".into()));
    };
    let mut columns = [0usize; HEADER.len()];
    for (at, name) in HEADER.iter().enumerate() {
        columns[at] = header
            .iter()
            .position(|cell| cell.trim() == *name)
            .ok_or_else(|| (1, format!("it has no column {name}")))?;
    }
    let mut rows = Vec::new();
    for (line, cells) in records {
        if cells.iter().all(|cell| cell.trim().is_empty()) {
            continue;
        }
        let cell = |name: usize| cells.get(columns[name]).map_or("", |c| c.trim());
        let row = read_row(&cell).map_err(|why| (line, why))?;
        rows.push(Row { line, ..row });
    }
    Ok(rows)
}

fn read_row<'a>(cell: &dyn Fn(usize) -> &'a str) -> Result<Row, String> {
    let text = |at: usize| Some(cell(at)).filter(|c| !c.is_empty()).map(str::to_string);
    let number = |at: usize| -> Result<Option<u32>, String> {
        let value = cell(at);
        if value.is_empty() {
            return Ok(None);
        }
        value
            .parse::<u32>()
            .map(Some)
            .map_err(|_| format!("{} {value:?} is not a number", HEADER[at]))
    };
    let needed = |at: usize| -> Result<u32, String> {
        number(at)?.ok_or_else(|| format!("its {} is empty", HEADER[at]))
    };
    let small = |at: usize, value: u32| -> Result<u16, String> {
        u16::try_from(value).map_err(|_| format!("{} {value} is too large", HEADER[at]))
    };
    let order_id = text(3).ok_or("its order_id is empty")?;
    let ship_by_date = match text(13) {
        None => None,
        Some(date) => Some(
            date.parse::<Date>()
                .map_err(|_| format!("ship_by_date {date:?} is not a date"))?,
        ),
    };
    let batch = u8::try_from(needed(14)?).map_err(|_| "its batch_id is too large".to_string())?;
    let pdf = u8::try_from(needed(0)?).map_err(|_| "its pdf_num is too large".to_string())?;
    Ok(Row {
        line: 0,
        batch: BatchId::new(batch),
        content_id: small(11, needed(11)?)?,
        order: SavedOrder {
            order_id: OrderId::new(order_id),
            tracking_id: text(4).map(TrackingId::new),
            courier: text(5).map(CourierCode::new),
            shop: text(6),
            content: 0,
            total_quantity: number(12)?.map(|n| small(12, n)).transpose()?,
            ship_by_date,
            area: Area {
                province: text(7),
                city: text(8),
                district: text(9),
            },
            weight: number(10)?.map_or(Weight::NotPrinted, Weight::Grams),
            pdf: PdfId::new(pdf),
            page_start: small(1, needed(1)?)?,
            page_end: small(2, needed(2)?)?,
            group: text(15).ok_or("its group_code is empty")?,
        },
    })
}

/// A cell as CSV: quoted, with its quotes doubled, when it holds a comma, a quote or a line break.
fn quoted(cell: &str) -> String {
    if cell.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_string()
    }
}

/// The records of CSV text, each with the line it starts on: a quoted cell may hold commas,
/// doubled quotes and line breaks.
fn records(text: &str) -> Vec<(usize, Vec<String>)> {
    let mut records = Vec::new();
    let mut cells = vec![String::new()];
    let (mut line, mut start, mut in_quotes) = (1, 1, false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let cell = cells.last_mut().expect("one cell at least");
        match (c, in_quotes) {
            ('"', true) if chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            ('"', _) => in_quotes = !in_quotes,
            (',', false) => cells.push(String::new()),
            ('\r', false) if chars.peek() == Some(&'\n') => {}
            ('\n', false) => {
                records.push((start, std::mem::replace(&mut cells, vec![String::new()])));
                line += 1;
                start = line;
            }
            _ => {
                if c == '\n' {
                    line += 1;
                }
                cell.push(c);
            }
        }
    }
    if cells.len() > 1 || !cells[0].is_empty() {
        records.push((start, cells));
    }
    records
}

#[cfg(test)]
mod tests {
    use super::{quoted, records};

    #[test]
    fn records_read_back_what_quoted_writes() {
        let row = ["JY0000001234", "", "A, B", "say \"hi\"", "two\nlines"];
        let line: Vec<String> = row.iter().map(|cell| quoted(cell)).collect();
        let text = format!("{}\r\nnext\n", line.join(","));
        let read = records(&text);
        assert_eq!(read[0], (1, row.map(String::from).to_vec()));
        assert_eq!(read[1], (3, vec!["next".to_string()]));
    }

    #[test]
    fn a_cell_is_quoted_only_when_it_must_be() {
        let cases = [
            ("JY0000001234", "JY0000001234"),
            ("", ""),
            ("A, B", "\"A, B\""),
            ("say \"hi\"", "\"say \"\"hi\"\"\""),
            ("two\nlines", "\"two\nlines\""),
        ];
        for (cell, want) in cases {
            assert_eq!(quoted(cell), want, "{cell:?}");
        }
    }
}
