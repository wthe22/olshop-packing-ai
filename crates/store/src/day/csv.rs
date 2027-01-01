//! CSV as a date's files hold it: the field names as headers, an absent value as an empty cell, a
//! cell quoted (its quotes doubled) only when it holds a comma, a quote or a line break. The last
//! column's header is `schema:X.Y` and its cells are empty: a reader finds the columns by their
//! headers and passes over that one, so a file saved again by Excel (its own quoting, a BOM, CRLF)
//! reads the same.

/// A cell as CSV: quoted, with its quotes doubled, when it holds a comma, a quote or a line break.
pub(crate) fn quoted(cell: &str) -> String {
    if cell.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell.to_string()
    }
}

/// The text of a file: its header, `schema:{schema}` last, then each row, each followed by the
/// schema column's empty cell.
pub(crate) fn text(
    header: &[&str],
    schema: &str,
    rows: impl Iterator<Item = Vec<String>>,
) -> String {
    let mut out = format!("{},schema:{schema}\n", header.join(","));
    for cells in rows {
        let row: Vec<String> = cells.iter().map(|cell| quoted(cell)).collect();
        out.push_str(&row.join(","));
        out.push_str(",\n");
    }
    out
}

/// A file's rows, each with its line and a cell getter by header; blank rows are passed over. The
/// error names the line and what is wrong.
pub(crate) struct Table {
    /// The position of each header named, in the order asked for; none: an added column the file,
    /// saved before it, does not have.
    columns: Vec<Option<usize>>,
    records: Vec<(usize, Vec<String>)>,
}

impl Table {
    /// The columns of `header`, then those `added` since the file's first format, whose cells are
    /// empty in a file without them.
    pub(crate) fn read(
        text: &str,
        header: &[&str],
        added: &[&str],
    ) -> Result<Self, (usize, String)> {
        let mut records = records(text.strip_prefix('\u{feff}').unwrap_or(text)).into_iter();
        let Some((_, found)) = records.next() else {
            return Err((1, "the header line is missing".into()));
        };
        let place = |name: &str| found.iter().position(|cell| cell.trim() == name);
        let mut columns = header
            .iter()
            .map(|name| match place(name) {
                Some(at) => Ok(Some(at)),
                None => Err((1, format!("the column {name} is missing"))),
            })
            .collect::<Result<Vec<_>, _>>()?;
        columns.extend(added.iter().map(|name| place(name)));
        let records = records
            .filter(|(_, cells)| !cells.iter().all(|cell| cell.trim().is_empty()))
            .collect();
        Ok(Self { columns, records })
    }

    /// Each row: its line, and its cells in the order of the header asked for, trimmed.
    pub(crate) fn rows(&self) -> impl Iterator<Item = (usize, Vec<&str>)> {
        self.records.iter().map(|(line, cells)| {
            let row = (self.columns.iter())
                .map(|at| {
                    at.and_then(|at| cells.get(at))
                        .map_or("", |cell| cell.trim())
                })
                .collect();
            (*line, row)
        })
    }
}

/// The records of CSV text, each with the line it starts on: a quoted cell may hold commas,
/// doubled quotes and line breaks.
pub(crate) fn records(text: &str) -> Vec<(usize, Vec<String>)> {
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

/// A cell as a number; none when empty.
pub(crate) fn number<T: std::str::FromStr>(cell: &str, name: &str) -> Result<Option<T>, String> {
    if cell.is_empty() {
        return Ok(None);
    }
    cell.parse::<T>()
        .map(Some)
        .map_err(|_| format!("{name} {cell:?} is not a number"))
}

/// A cell as text; none when empty.
pub(crate) fn text_cell(cell: &str) -> Option<String> {
    Some(cell).filter(|c| !c.is_empty()).map(str::to_string)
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
