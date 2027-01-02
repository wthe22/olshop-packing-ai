//! `label-pages.csv` and `order-contents.csv` read into the verifier's rows: their cells (a cell is
//! quoted, with doubled quotes, only when it holds a comma, a quote or a line break), their columns
//! found by their headers.

use std::collections::BTreeMap;
use std::str::FromStr;

use crate::record::{Content, Item};

/// A row of `label-pages.csv`: one page of an input.
#[derive(Clone, Debug)]
pub(crate) struct PageRow {
    pub pdf: u8,
    pub page: u16,
    pub batch: u8,
    /// Empty when the page was not printed.
    pub group: String,
    pub output_page: Option<u16>,
    /// The one the page prints; empty on a page in no copy.
    pub order_id: String,
    pub part: Option<u8>,
    /// The label as printed, on part 1 only: its other Order IDs, its shop, tracking ID, courier code
    /// and content.
    pub other_order_ids: Vec<String>,
    pub shop: Option<String>,
    pub tracking_id: String,
    pub courier: String,
    pub content: Option<u16>,
}

/// The rows of `label-pages.csv`, in file order; an error names the line and what is wrong there.
pub(crate) fn read_pages(text: &str) -> Result<Vec<PageRow>, String> {
    let (header, rows) = table(text)?;
    let column = |name: &str| {
        header
            .iter()
            .position(|cell| cell == name)
            .ok_or_else(|| format!("the column {name} is missing"))
    };
    let at = [
        "pdf_id",
        "page",
        "batch_id",
        "group_code",
        "output_page",
        "order_id",
        "part",
        "shop",
        "tracking_id",
        "courier_code",
        "content_id",
    ]
    .map(column);
    let [
        pdf,
        page,
        batch,
        group,
        output_page,
        order_id,
        part,
        shop,
        tracking,
        courier,
        content,
    ] = at;
    let (pdf, page, batch, group, output_page, order_id) =
        (pdf?, page?, batch?, group?, output_page?, order_id?);
    let (part, shop, tracking, courier, content) = (part?, shop?, tracking?, courier?, content?);
    // A date saved before the column has none.
    let others = column("other_order_ids").ok();
    rows.map(|(line, row)| {
        let cell = |at: usize| row.get(at).map_or("", String::as_str);
        let read = || -> Result<PageRow, String> {
            Ok(PageRow {
                pdf: parse(cell(pdf), "pdf_id")?,
                page: parse(cell(page), "page")?,
                batch: parse(cell(batch), "batch_id")?,
                group: cell(group).to_string(),
                output_page: optional(cell(output_page), "output_page")?,
                order_id: cell(order_id).to_string(),
                part: optional(cell(part), "part")?,
                other_order_ids: (others.map_or("", &cell).split('+'))
                    .filter(|id| !id.is_empty())
                    .map(str::to_string)
                    .collect(),
                shop: (!cell(shop).is_empty()).then(|| cell(shop).to_string()),
                tracking_id: cell(tracking).to_string(),
                courier: cell(courier).to_string(),
                content: optional(cell(content), "content_id")?,
            })
        };
        read().map_err(|what| format!("line {line}: {what}"))
    })
    .collect()
}

/// The contents of `order-contents.csv` by ID, each item's quantity in file order.
pub(crate) fn read_contents(text: &str) -> Result<BTreeMap<u16, Content>, String> {
    let (header, rows) = table(text)?;
    let column = |name: &str| {
        header
            .iter()
            .position(|cell| cell == name)
            .ok_or_else(|| format!("the column {name} is missing"))
    };
    let (id, quantity) = (column("content_id")?, column("quantity")?);
    let mut contents: BTreeMap<u16, Content> = BTreeMap::new();
    for (line, row) in rows {
        let cell = |at: usize| row.get(at).map_or("", String::as_str);
        let read = || -> Result<(u16, u16), String> {
            Ok((
                parse(cell(id), "content_id")?,
                parse(cell(quantity), "quantity")?,
            ))
        };
        let (id, quantity) = read().map_err(|what| format!("line {line}: {what}"))?;
        let content = contents
            .entry(id)
            .or_insert_with(|| Content { items: Vec::new() });
        content.items.push(Item { quantity });
    }
    Ok(contents)
}

type Rows = std::vec::IntoIter<(usize, Vec<String>)>;

/// The header and the rows after it.
fn table(text: &str) -> Result<(Vec<String>, Rows), String> {
    let mut rows = rows(text)?.into_iter();
    let Some((_, header)) = rows.next() else {
        return Err("the header line is missing".to_string());
    };
    Ok((header, rows))
}

fn parse<T: FromStr>(cell: &str, name: &str) -> Result<T, String> {
    cell.parse()
        .map_err(|_| format!("{name} {cell:?} is not a number"))
}

fn optional<T: FromStr>(cell: &str, name: &str) -> Result<Option<T>, String> {
    if cell.is_empty() {
        return Ok(None);
    }
    parse(cell, name).map(Some)
}

/// The rows of `text`, each with the line it starts on.
fn rows(text: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut line = 1;
    let mut start = 1;
    let mut quoted = false;
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            (true, '"') => quoted = false,
            (true, c) => {
                if c == '\n' {
                    line += 1;
                }
                cell.push(c);
            }
            (false, '"') if cell.is_empty() => quoted = true,
            (false, ',') => row.push(std::mem::take(&mut cell)),
            (false, '\r') if chars.peek() == Some(&'\n') => {}
            (false, '\n') => {
                row.push(std::mem::take(&mut cell));
                rows.push((start, std::mem::take(&mut row)));
                line += 1;
                start = line;
            }
            (false, c) => cell.push(c),
        }
    }
    if quoted {
        return Err(format!("line {start}: a quoted cell is not closed"));
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push((start, row));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "pdf_id,page,batch_id,group_code,output_page,order_id,part,shop,\
                          courier_code,tracking_id,content_id,schema:1.0\n";

    #[test]
    fn a_quoted_cell_keeps_its_comma_quote_and_line_break() {
        let text = "a,b,c\n1,\"x, \"\"y\"\"\nz\",\n2,,last";
        let rows = rows(text).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].1, ["1", "x, \"y\"\nz", ""]);
        assert_eq!(rows[2], (4, vec!["2".into(), "".into(), "last".into()]));
    }

    #[test]
    fn a_page_not_printed_has_no_group_and_a_page_in_no_copy_no_order() {
        let text = format!(
            "{HEADER}1,1,1,A,1,580000000000000001,1,Toko,jnt,JY0000000001,1,\n\
             1,2,1,,,580000000000000001,1,,,,,\n1,3,1,,,,,,,,,\n"
        );
        let rows = read_pages(&text).unwrap();
        assert_eq!((rows[0].output_page, rows[0].content), (Some(1), Some(1)));
        assert!(rows[1].group.is_empty() && rows[1].part == Some(1));
        assert!(rows[2].order_id.is_empty() && rows[2].part.is_none());
    }

    #[test]
    fn an_unclosed_quote_or_a_bad_number_names_its_line() {
        assert!(rows("a\n\"open").unwrap_err().contains("line 2"));
        let err = read_pages(&format!("{HEADER}1,x,1,,,,,,,,,\n")).unwrap_err();
        assert!(err.contains("line 2") && err.contains("page"), "{err}");
        assert!(
            read_pages("pdf_id\n")
                .unwrap_err()
                .contains("the column page is missing")
        );
        let contents = "content_id,name,variant,quantity,sku,schema:1.0\n1,A,,2,,\n1,B,,1,,\n";
        let read = read_contents(contents).unwrap();
        assert_eq!(read[&1].items.len(), 2);
    }
}
