//! Search's **Export** (search.md, *Export*): every order the search finds, in the order shown,
//! written into a CSV file date by date as the walk reads them, one line per item line of an order;
//! the order's own columns are on its first line only and blank on the rest.

use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use packing_engine::record::{ItemPick, Weight};
use packing_engine::text::windows_sentence;
use packing_engine::workflows::{Courier, courier_name};
use packing_store::{FoundOrder, StoreError};

use super::walk::Query;
use crate::summaries::Progress;

/// A column of the order, or of one item line.
enum Column {
    Order(&'static str, fn(&FoundOrder, &[Courier]) -> String),
    Item(&'static str, fn(&ItemPick) -> String),
}

const COLUMNS: [Column; 18] = [
    Column::Order("Read Time", |found, _| {
        let time = found.batch_time.zoned().strftime("%H:%M");
        format!("{} {time}", found.date)
    }),
    Column::Order("Batch", |found, _| found.batch.to_string()),
    Column::Order("Input Hash", |found, _| found.input_hash.clone()),
    Column::Order("Input Page", |found, _| {
        pages(found.order.page_start, found.order.page_end)
    }),
    Column::Order("Shop", |found, _| {
        found.order.shop.clone().unwrap_or_default()
    }),
    Column::Order("Order ID", |found, _| found.order.order_id.to_string()),
    Column::Order("Other Order IDs", |found, _| {
        found.order.other_ids.joined("+").unwrap_or_default()
    }),
    Column::Order("Courier", |found, couriers| {
        let code = found.order.courier.as_ref();
        code.map_or_else(String::new, |code| {
            courier_name(couriers, code.as_str()).to_string()
        })
    }),
    Column::Order("Tracking ID", |found, _| {
        let id = found.order.tracking_id.as_ref();
        id.map_or_else(String::new, ToString::to_string)
    }),
    Column::Item("Qty", |item| item.quantity.to_string()),
    Column::Item("Product Name", |item| item.name.clone()),
    Column::Item("Variant", |item| item.variant.clone()),
    Column::Item("SKU", |item| item.sku.clone().unwrap_or_default()),
    Column::Order("Weight (g)", |found, _| match found.order.weight {
        Weight::Grams(grams) => grams.to_string(),
        Weight::NotPrinted => String::new(),
    }),
    Column::Order("Ship By", |found, _| {
        let date = found.order.ship_by_date;
        date.map_or_else(String::new, |date| date.to_string())
    }),
    Column::Order("Province", |found, _| {
        found.order.area.province.clone().unwrap_or_default()
    }),
    Column::Order("City", |found, _| {
        found.order.area.city.clone().unwrap_or_default()
    }),
    Column::Order("District", |found, _| {
        found.order.area.district.clone().unwrap_or_default()
    }),
];

/// An order of several label pages: "3..4". Excel reads "3-4" as a date and "3:4" as a time.
fn pages(first: u16, last: u16) -> String {
    match first == last {
        true => first.to_string(),
        false => format!("{first}..{last}"),
    }
}

/// A cell as CSV writes it: quoted when it holds a comma, a quote or a line break.
fn cell(text: &str) -> String {
    match text.contains([',', '"', '\r', '\n']) {
        true => format!("\"{}\"", text.replace('"', "\"\"")),
        false => text.to_string(),
    }
}

fn line(cells: impl Iterator<Item = String>) -> String {
    let cells: Vec<String> = cells.map(|text| cell(&text)).collect();
    format!("{}\r\n", cells.join(","))
}

/// The lines of one order: one per item line, or one for an order without items.
fn order_lines(found: &FoundOrder, couriers: &[Courier]) -> String {
    let items: Vec<Option<&ItemPick>> = match found.items.is_empty() {
        true => vec![None],
        false => found.items.iter().map(Some).collect(),
    };
    items
        .iter()
        .enumerate()
        .map(|(at, item)| {
            line(COLUMNS.iter().map(|column| match (column, item) {
                (Column::Order(_, value), _) if at == 0 => value(found, couriers),
                (Column::Item(_, value), Some(item)) => value(item),
                _ => String::new(),
            }))
        })
        .collect()
}

/// Why Windows does not let the file at `path` be written: Excel most often has it open (32, a sharing
/// violation). Access denied is another reason here, such as a folder that takes no new file.
fn unwritten(path: &Path, error: &std::io::Error) -> String {
    match error.raw_os_error() {
        Some(32) => StoreError::FileInUse {
            path: path.to_path_buf(),
        }
        .to_string(),
        _ => format!(
            "Cannot write {}: {}.",
            path.display(),
            windows_sentence(error)
        ),
    }
}

/// Write every order `query` finds into `path`, after a byte-order mark so Excel reads it as UTF-8;
/// `read` is told after each date. The orders go into `{path}.tmp`, moved over `path` once all are written: a
/// stopped or failed export leaves the file that was there as it was.
pub(crate) fn export(
    query: &Query,
    path: &Path,
    stop: &AtomicBool,
    mut read: impl FnMut(Progress),
) -> Result<(), String> {
    let cannot = |error: std::io::Error| unwritten(path, &error);
    // Said before the dates are read, not after: the file may be open in Excel.
    if path.is_file() {
        OpenOptions::new().write(true).open(path).map_err(cannot)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let written = (|| {
        let mut file = BufWriter::new(File::create(&temporary).map_err(cannot)?);
        let heads = COLUMNS.iter().map(|column| match column {
            Column::Order(head, _) | Column::Item(head, _) => head.to_string(),
        });
        let head = [b"\xEF\xBB\xBF".as_slice(), line(heads).as_bytes()].concat();
        file.write_all(&head).map_err(cannot)?;
        query.each(stop, |found, progress| {
            for order in &found.orders {
                let lines = order_lines(order, &query.couriers);
                file.write_all(lines.as_bytes()).map_err(cannot)?;
            }
            read(progress);
            Ok(())
        })?;
        file.flush().map_err(cannot)
    })()
    .and_then(|()| fs::rename(&temporary, path).map_err(cannot));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_is_quoted_only_when_it_must_be() {
        assert_eq!(cell("Sepatu"), "Sepatu");
        assert_eq!(cell("Sepatu, kiri"), "\"Sepatu, kiri\"");
        assert_eq!(cell("12\" rim"), "\"12\"\" rim\"");
        assert_eq!(cell("two\nlines"), "\"two\nlines\"");
    }

    #[test]
    fn an_order_of_several_pages_reads_as_neither_date_nor_time() {
        assert_eq!(pages(4, 4), "4");
        assert_eq!(pages(4, 5), "4..5");
    }

    #[test]
    fn a_file_that_cannot_be_written_says_why_without_the_error_number() {
        let path = Path::new(r"D:\Search 2026-12-30.csv");
        let said = |code: i32| unwritten(path, &std::io::Error::from_raw_os_error(code));
        assert_eq!(
            said(32),
            r"D:\Search 2026-12-30.csv is open in another program. Close it and try again."
        );
        assert_eq!(
            said(5),
            r"Cannot write D:\Search 2026-12-30.csv: Access is denied."
        );
    }
}
