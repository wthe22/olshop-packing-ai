//! `label-pages.csv`: a row for every page of every input, sorted by input and page. Where the page was
//! printed (`batch_id`, `group_code`, `output_page`), and what it reads as: its copy's Order ID (the
//! one the page prints, when its label is for two orders) and its part, and on part 1 the order's
//! values, with the values the owner typed.

use jiff::civil::Date;
use packing_engine::ids::{BatchId, CourierCode, OrderId, PdfId, TrackingId};
use packing_engine::record::{Area, Weight};
use packing_engine::schema::Schema;

use super::csv::{Table, number, text, text_cell};

pub const LABEL_PAGES_CSV_SCHEMA: Schema = Schema::new(1, 1);

const HEADER: [&str; 17] = [
    "pdf_id",
    "page",
    "batch_id",
    "group_code",
    "output_page",
    "order_id",
    "part",
    "shop",
    "courier_code",
    "tracking_id",
    "content_id",
    "total_quantity",
    "ship_by_date",
    "weight_grams",
    "province",
    "city",
    "district",
];

/// The columns a file of schema 1.0 does not have.
const ADDED: [&str; 1] = ["other_order_ids"];

/// Between the IDs of a cell of several.
const ID_SEPARATOR: &str = "+";

/// A page as its row holds it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PageRow {
    pub pdf: PdfId,
    pub page: u16,
    pub batch: BatchId,
    /// The group PDF it is printed in, and its page there; none: not printed.
    pub printed: Option<(String, u16)>,
    /// Its copy's Order ID, a later page's the one it prints, and its place in the copy; none: a page
    /// in no copy.
    pub copy: Option<(OrderId, u8)>,
    /// Part 1 only; empty on another part and on a page in no copy.
    pub values: RowValues,
}

/// An order's values, as its part 1 row holds them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct RowValues {
    pub shop: Option<String>,
    pub courier: Option<CourierCode>,
    pub tracking_id: Option<TrackingId>,
    pub content_id: Option<u16>,
    pub total_quantity: Option<u16>,
    pub ship_by_date: Option<Date>,
    pub weight: Option<u32>,
    pub area: Area,
    /// Its label's Order IDs besides the main one.
    pub other_order_ids: Vec<OrderId>,
}

impl RowValues {
    pub fn weight(&self) -> Weight {
        self.weight.map_or(Weight::NotPrinted, Weight::Grams)
    }
}

impl PageRow {
    /// A page of an input of `batch`, in no copy and not printed.
    pub fn blank(pdf: PdfId, page: u16, batch: BatchId) -> Self {
        PageRow {
            pdf,
            page,
            batch,
            printed: None,
            copy: None,
            values: RowValues::default(),
        }
    }
}

pub(super) fn text_of<'a>(rows: impl Iterator<Item = &'a PageRow>) -> String {
    text(
        &[HEADER.as_slice(), &ADDED].concat(),
        &LABEL_PAGES_CSV_SCHEMA.to_string(),
        rows.map(|row| {
            let some = |value: Option<String>| value.unwrap_or_default();
            let values = &row.values;
            vec![
                row.pdf.to_string(),
                row.page.to_string(),
                row.batch.to_string(),
                some(row.printed.as_ref().map(|(code, _)| code.clone())),
                some(row.printed.as_ref().map(|(_, page)| page.to_string())),
                some(row.copy.as_ref().map(|(id, _)| id.to_string())),
                some(row.copy.as_ref().map(|(_, part)| part.to_string())),
                some(values.shop.clone()),
                some(values.courier.as_ref().map(ToString::to_string)),
                some(values.tracking_id.as_ref().map(ToString::to_string)),
                some(values.content_id.map(|id| id.to_string())),
                some(values.total_quantity.map(|n| n.to_string())),
                some(values.ship_by_date.map(|d| d.to_string())),
                some(values.weight.map(|g| g.to_string())),
                some(values.area.province.clone()),
                some(values.area.city.clone()),
                some(values.area.district.clone()),
                ids_text(&values.other_order_ids),
            ]
        }),
    )
}

fn ids_text(ids: &[OrderId]) -> String {
    let ids: Vec<&str> = ids.iter().map(OrderId::as_str).collect();
    ids.join(ID_SEPARATOR)
}

fn ids_of(cell: &str) -> Vec<OrderId> {
    (cell.split(ID_SEPARATOR).map(str::trim))
        .filter(|id| !id.is_empty())
        .map(OrderId::new)
        .collect()
}

/// Every row of the file, each with its line; the error names the line and what is wrong.
pub(super) fn rows_of(text: &str) -> Result<Vec<(usize, PageRow)>, (usize, String)> {
    let table = Table::read(text, &HEADER, &ADDED)?;
    table
        .rows()
        .map(|(line, cells)| {
            read_row(&cells)
                .map(|row| (line, row))
                .map_err(|why| (line, why))
        })
        .collect()
}

fn read_row(cell: &[&str]) -> Result<PageRow, String> {
    let needed = |at: usize| -> Result<u32, String> {
        number::<u32>(cell[at], HEADER[at])?
            .ok_or_else(|| format!("the {} cell is empty", HEADER[at]))
    };
    let small = |at: usize| -> Result<Option<u16>, String> { number::<u16>(cell[at], HEADER[at]) };
    let id = |at: usize| -> Result<u8, String> {
        let value = needed(at)?;
        u8::try_from(value).map_err(|_| format!("{} {value} is too large", HEADER[at]))
    };
    let page = needed(1)?;
    let page = u16::try_from(page).map_err(|_| format!("page {page} is too large"))?;
    let printed = match (text_cell(cell[3]), small(4)?) {
        (Some(code), Some(page)) => Some((code, page)),
        (None, None) => None,
        _ => return Err("group_code and output_page must both be filled, or both be empty".into()),
    };
    let copy = match (text_cell(cell[5]), number::<u8>(cell[6], HEADER[6])?) {
        (Some(order_id), Some(part)) if part > 0 => Some((OrderId::new(order_id), part)),
        (None, None) => None,
        _ => {
            return Err(
                "order_id and part must both be filled, or both be empty, and part starts at 1"
                    .into(),
            );
        }
    };
    let ship_by_date = match text_cell(cell[12]) {
        None => None,
        Some(date) => Some(date.parse::<Date>().map_err(|_| {
            format!("ship_by_date {date:?} is not a date: write it like 2026-12-31")
        })?),
    };
    Ok(PageRow {
        pdf: PdfId::new(id(0)?),
        page,
        batch: BatchId::new(id(2)?),
        printed,
        copy,
        values: RowValues {
            shop: text_cell(cell[7]),
            courier: text_cell(cell[8]).map(CourierCode::new),
            tracking_id: text_cell(cell[9]).map(TrackingId::new),
            content_id: small(10)?,
            total_quantity: small(11)?,
            ship_by_date,
            weight: number::<u32>(cell[13], HEADER[13])?,
            area: Area {
                province: text_cell(cell[14]),
                city: text_cell(cell[15]),
                district: text_cell(cell[16]),
            },
            other_order_ids: ids_of(cell[17]),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_reads_back_as_written() {
        let mut first = PageRow::blank(PdfId::new(1), 1, BatchId::FIRST);
        first.printed = Some(("A".into(), 1));
        first.copy = Some((OrderId::new("580000000000000001"), 1));
        first.values = RowValues {
            shop: Some("Toko, Alfa".into()),
            courier: Some(CourierCode::new("jnt-express")),
            tracking_id: Some(TrackingId::new("JY0000001234")),
            content_id: Some(3),
            total_quantity: Some(2),
            ship_by_date: Some(jiff::civil::date(2026, 10, 8)),
            weight: Some(250),
            area: Area {
                province: Some("Jawa Timur".into()),
                city: None,
                district: Some("Wonokromo".into()),
            },
            other_order_ids: ["580000000000000002", "580000000000000003"]
                .map(OrderId::new)
                .to_vec(),
        };
        let second = PageRow::blank(PdfId::new(1), 2, BatchId::FIRST);
        let text = text_of([&first, &second].into_iter());
        assert!(text.starts_with("pdf_id,page,batch_id,group_code,"));
        assert!(
            text.lines()
                .next()
                .unwrap()
                .ends_with(",district,other_order_ids,schema:1.1")
        );
        assert!(text.contains(",Wonokromo,580000000000000002+580000000000000003,\n"));
        let read = rows_of(&text).unwrap();
        assert_eq!(read, [(2, first), (3, second)]);
    }

    #[test]
    fn a_file_saved_before_the_other_order_ids_reads_with_none() {
        let text = "pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,\
                    tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,\
                    district,schema:1.0\n1,1,1,A,1,580000000000000001,1,,,,,,,,,,,\n";
        let read = rows_of(text).unwrap();
        assert!(read[0].1.copy.is_some() && read[0].1.values.other_order_ids.is_empty());
    }

    #[test]
    fn a_bad_cell_names_its_line() {
        let text = "pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,courier_code,\
                    tracking_id,content_id,total_quantity,ship_by_date,weight_grams,province,city,\
                    district,schema:1.0\n1,1,1,A,,,,,,,,,,,,,,\n";
        assert_eq!(
            rows_of(text).unwrap_err(),
            (
                2,
                "group_code and output_page must both be filled, or both be empty".to_string()
            )
        );
    }
}
