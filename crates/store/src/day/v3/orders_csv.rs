//! `orders.csv` before 4.0: one row per order of a live batch, in printing order, the field names
//! as headers, read by the migration.

use jiff::civil::Date;
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::record::{Area, OtherOrderIds, SavedOrder, Weight};

use super::super::csv::records;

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

/// Every row of the file; the error names the line and what is wrong.
pub(super) fn rows(text: &str) -> Result<Vec<Row>, (usize, String)> {
    let mut records = records(text.strip_prefix('\u{feff}').unwrap_or(text)).into_iter();
    let Some((_, header)) = records.next() else {
        return Err((1, "the header line is missing".into()));
    };
    let mut columns = [0usize; HEADER.len()];
    for (at, name) in HEADER.iter().enumerate() {
        columns[at] = header
            .iter()
            .position(|cell| cell.trim() == *name)
            .ok_or_else(|| (1, format!("the column {name} is missing")))?;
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
        number(at)?.ok_or_else(|| format!("the {} cell is empty", HEADER[at]))
    };
    let small = |at: usize, value: u32| -> Result<u16, String> {
        u16::try_from(value).map_err(|_| format!("{} {value} is too large", HEADER[at]))
    };
    let id = |at: usize| -> Result<u8, String> {
        let value = needed(at)?;
        u8::try_from(value).map_err(|_| format!("{} {value} is too large", HEADER[at]))
    };
    let order_id = text(3).ok_or("the order_id cell is empty")?;
    let ship_by_date = match text(13) {
        None => None,
        Some(date) => Some(date.parse::<Date>().map_err(|_| {
            format!("ship_by_date {date:?} is not a date: write it like 2026-12-31")
        })?),
    };
    let batch = id(14)?;
    let pdf = id(0)?;
    Ok(Row {
        line: 0,
        batch: BatchId::new(batch),
        content_id: small(11, needed(11)?)?,
        order: SavedOrder {
            order_id: OrderId::new(order_id),
            other_ids: OtherOrderIds::default(),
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
            group: text(15).ok_or("the group_code cell is empty")?,
        },
    })
}
