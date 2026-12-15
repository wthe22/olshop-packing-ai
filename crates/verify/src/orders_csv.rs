//! `orders.csv` read into the verifier's orders: its cells (a cell is quoted, with doubled quotes,
//! only when it holds a comma, a quote or a line break), its columns found by their headers.

use std::str::FromStr;

use crate::record::Order;

/// The orders of `text`, in row order; an error names the line and what is wrong there.
pub(crate) fn read(text: &str) -> Result<Vec<Order>, String> {
    let mut rows = rows(text)?.into_iter();
    let Some((_, header)) = rows.next() else {
        return Err("it has no header line".to_string());
    };
    let column = |name: &str| {
        header
            .iter()
            .position(|cell| cell == name)
            .ok_or_else(|| format!("it has no column {name}"))
    };
    let at = Columns {
        pdf: column("pdf_num")?,
        page_start: column("page_start")?,
        page_end: column("page_end")?,
        order_id: column("order_id")?,
        tracking_id: column("tracking_id")?,
        courier: column("courier_code")?,
        content: column("content_id")?,
        batch: column("batch_id")?,
        group: column("group_code")?,
        shop: column("shop")?,
    };
    rows.map(|(line, row)| {
        at.order(&row)
            .map_err(|what| format!("line {line}: {what}"))
    })
    .collect()
}

struct Columns {
    pdf: usize,
    page_start: usize,
    page_end: usize,
    order_id: usize,
    tracking_id: usize,
    courier: usize,
    content: usize,
    batch: usize,
    group: usize,
    shop: usize,
}

impl Columns {
    fn order(&self, row: &[String]) -> Result<Order, String> {
        let cell = |at: usize, name: &str| {
            row.get(at)
                .map(String::as_str)
                .ok_or_else(|| format!("it has no {name}"))
        };
        let number =
            |at: usize, name: &str| -> Result<u16, String> { parse(cell(at, name)?, name) };
        let shop = cell(self.shop, "shop")?;
        Ok(Order {
            order_id: cell(self.order_id, "order_id")?.to_string(),
            tracking_id: cell(self.tracking_id, "tracking_id")?.to_string(),
            courier: cell(self.courier, "courier_code")?.to_string(),
            content: number(self.content, "content_id")?,
            pdf: parse(cell(self.pdf, "pdf_num")?, "pdf_num")?,
            page_start: number(self.page_start, "page_start")?,
            page_end: number(self.page_end, "page_end")?,
            batch: parse(cell(self.batch, "batch_id")?, "batch_id")?,
            group: cell(self.group, "group_code")?.to_string(),
            shop: (!shop.is_empty()).then(|| shop.to_string()),
        })
    }
}

fn parse<T: FromStr>(cell: &str, name: &str) -> Result<T, String> {
    cell.parse()
        .map_err(|_| format!("{name} {cell:?} is not a number"))
}

/// The rows of `text`, each with the line it starts on.
fn rows(text: &str) -> Result<Vec<(usize, Vec<String>)>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut line = 1;
    let mut start = 1;
    let mut quoted = false;
    let mut chars = text.chars().peekable();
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

    #[test]
    fn a_quoted_cell_keeps_its_comma_quote_and_line_break() {
        let text = "a,b,c\n1,\"x, \"\"y\"\"\nz\",\n2,,last";
        let rows = rows(text).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].1, ["1", "x, \"y\"\nz", ""]);
        assert_eq!(rows[2], (4, vec!["2".into(), "".into(), "last".into()]));
    }

    #[test]
    fn an_unclosed_quote_or_a_bad_number_names_its_line() {
        assert!(rows("a\n\"open").unwrap_err().contains("line 2"));
        let header = "pdf_num,page_start,page_end,order_id,tracking_id,courier_code,content_id,batch_id,group_code,shop,schema:3.0\n";
        let err = read(&format!("{header}1,1,x,580000000000000001,,,1,1,A,,\n")).unwrap_err();
        assert!(err.contains("line 2") && err.contains("page_end"), "{err}");
        assert!(
            read("pdf_num\n")
                .unwrap_err()
                .contains("no column page_start")
        );
    }
}
