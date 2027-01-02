//! `order-contents.csv`: a row for each item of each order content, a content's rows together,
//! sorted by `content_id`. A content with no items has no rows: a row of `label-pages.csv` that names
//! none has no item lines read.

use std::collections::BTreeMap;

use packing_engine::record::{ItemPick, OrderContent};
use packing_engine::schema::Schema;

use super::ORDER_CONTENTS_CSV;
use super::csv::{Table, number, text, text_cell};
use crate::StoreError;
use crate::date::{DateFolder, read_text};

pub const ORDER_CONTENTS_CSV_SCHEMA: Schema = Schema::new(1, 0);

const HEADER: [&str; 5] = ["content_id", "name", "variant", "quantity", "sku"];

pub(super) fn text_of(contents: &BTreeMap<u16, OrderContent>) -> String {
    let rows = contents.iter().flat_map(|(id, content)| {
        content.items.iter().map(move |item| {
            vec![
                id.to_string(),
                item.name.clone(),
                item.variant.clone(),
                item.quantity.to_string(),
                item.sku.clone().unwrap_or_default(),
            ]
        })
    });
    text(&HEADER, &ORDER_CONTENTS_CSV_SCHEMA.to_string(), rows)
}

/// The contents by ID, each item in the file's order; the error names the line and what is wrong.
pub(super) fn contents_of(text: &str) -> Result<BTreeMap<u16, OrderContent>, (usize, String)> {
    let table = Table::read(text, &HEADER, &[])?;
    let mut contents: BTreeMap<u16, OrderContent> = BTreeMap::new();
    for (line, cell) in table.rows() {
        let needed = |at: usize| -> Result<u16, (usize, String)> {
            number::<u16>(cell[at], HEADER[at])
                .map_err(|why| (line, why))?
                .ok_or_else(|| (line, format!("the {} cell is empty", HEADER[at])))
        };
        let id = needed(0)?;
        let item = ItemPick {
            name: cell[1].to_string(),
            variant: cell[2].to_string(),
            quantity: needed(3)?,
            sku: text_cell(cell[4]),
        };
        contents
            .entry(id)
            .or_insert_with(|| OrderContent { items: Vec::new() })
            .items
            .push(item);
    }
    Ok(contents)
}

/// A date's order contents by ID as its `order-contents.csv` holds them; none when the file is
/// missing or does not read.
pub fn read_date_contents(
    folder: &DateFolder,
) -> Result<Option<BTreeMap<u16, OrderContent>>, StoreError> {
    let text = read_text(&folder.dir().join(ORDER_CONTENTS_CSV))?;
    Ok(text.as_deref().and_then(|text| contents_of(text).ok()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contents_read_back_as_written() {
        let item = |name: &str, variant: &str, quantity: u16, sku: Option<&str>| ItemPick {
            name: name.into(),
            variant: variant.into(),
            quantity,
            sku: sku.map(str::to_string),
        };
        let contents = BTreeMap::from([
            (
                1,
                OrderContent {
                    items: vec![item("Sepatu Lari", "42", 1, None)],
                },
            ),
            (
                2,
                OrderContent {
                    items: vec![
                        item("Kaos Polos, Hitam", "L", 2, Some("KP-HT-L")),
                        item("Kaus Kaki", "", 3, None),
                    ],
                },
            ),
        ]);
        let text = text_of(&contents);
        assert_eq!(
            text,
            "content_id,name,variant,quantity,sku,schema:1.0\n1,Sepatu Lari,42,1,,\n\
             2,\"Kaos Polos, Hitam\",L,2,KP-HT-L,\n2,Kaus Kaki,,3,,\n"
        );
        assert_eq!(contents_of(&text).unwrap(), contents);
    }
}
