//! A folder's `day.toml`, `label-pages.csv`, `order-contents.csv` and `problems.toml` read into the
//! verifier's own types, only the keys it needs; and each live batch as they say it.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::csv::{PageRow, read_contents, read_pages};
use crate::record::{Batch, Content, Group, Input, LeftOut, LeftOutPages, Order, Reason};

pub(crate) const DAY: &str = "day.toml";
const PAGES: &str = "label-pages.csv";
/// The pages of a date whose `day.toml` is of [`OLDER`].
const OLDER_PAGES: &str = "pages.csv";
const OLDER: &str = "4.0";
const CONTENTS: &str = "order-contents.csv";
const PROBLEMS: &str = "problems.toml";

pub(crate) struct DateFiles {
    pub inputs: BTreeMap<u8, Input>,
    batches: BTreeMap<u8, BatchToml>,
    rows: Vec<PageRow>,
    /// The types `problems.toml` notes on each page, by input and page.
    problems: BTreeMap<(u8, u16), Vec<String>>,
    contents: BTreeMap<u16, Content>,
}

#[derive(Deserialize)]
struct DayToml {
    #[serde(default)]
    schema: String,
    #[serde(default)]
    input_pdfs: BTreeMap<String, InputToml>,
    #[serde(default)]
    print_batches: BTreeMap<String, BatchToml>,
}

#[derive(Deserialize)]
struct InputToml {
    file_name: String,
    sha256: String,
    page_count: u16,
}

#[derive(Deserialize)]
struct BatchToml {
    input_pdfs: Vec<u8>,
    #[serde(default)]
    group_pdfs: Vec<GroupToml>,
}

#[derive(Deserialize)]
struct GroupToml {
    code: String,
    file_name: String,
}

#[derive(Deserialize)]
struct ProblemsToml {
    #[serde(default)]
    pages: Vec<PageProblems>,
}

#[derive(Deserialize)]
struct PageProblems {
    pdf_id: u8,
    page: u16,
    problems: Vec<ProblemToml>,
}

#[derive(Deserialize)]
struct ProblemToml {
    #[serde(rename = "type")]
    kind: String,
}

impl DateFiles {
    /// The four files of `dir`; `None` when it has no `day.toml` (an empty date). An error names
    /// the file that does not read and why.
    pub fn read(dir: &Path) -> Result<Option<Self>, String> {
        let Some(day) = text(dir, DAY)? else {
            return Ok(None);
        };
        let day: DayToml = toml::from_str(&day).map_err(|e| unread(dir, DAY, e))?;
        let needed = |name: &str| text(dir, name)?.ok_or_else(|| missing(dir, name));
        let pages = match day.schema.as_str() {
            OLDER => OLDER_PAGES,
            _ => PAGES,
        };
        let rows = read_pages(&needed(pages)?).map_err(|e| unread(dir, pages, e))?;
        let contents = read_contents(&needed(CONTENTS)?).map_err(|e| unread(dir, CONTENTS, e))?;
        let problems: ProblemsToml =
            toml::from_str(&needed(PROBLEMS)?).map_err(|e| unread(dir, PROBLEMS, e))?;
        let number = |key: &str, what: &str| -> Result<u8, String> {
            key.parse()
                .map_err(|_| unread(dir, DAY, format!("{what} key {key:?} is not a number")))
        };
        let mut inputs = BTreeMap::new();
        for (key, input) in day.input_pdfs {
            let pdf = number(&key, "input_pdfs")?;
            let input = Input {
                pdf,
                sha256: input.sha256,
                filename: input.file_name,
                page_count: input.page_count,
            };
            inputs.insert(pdf, input);
        }
        let mut batches = BTreeMap::new();
        for (key, batch) in day.print_batches {
            batches.insert(number(&key, "print_batches")?, batch);
        }
        let problems = (problems.pages.into_iter())
            .map(|page| {
                let kinds = page.problems.into_iter().map(|p| p.kind).collect();
                ((page.pdf_id, page.page), kinds)
            })
            .collect();
        Ok(Some(Self {
            inputs,
            batches,
            rows,
            problems,
            contents,
        }))
    }

    /// The live batch `id` as the files say it: its printed copies in printing order (by group,
    /// then output page), its copies not printed and its pages in no copy.
    pub fn batch(&self, id: u8) -> Option<Batch> {
        let batch = self.batches.get(&id)?;
        let groups: Vec<Group> = (batch.group_pdfs.iter())
            .map(|group| Group {
                code: group.code.clone(),
                file: group.file_name.clone(),
            })
            .collect();
        let mut printed: Vec<(usize, u16, Order)> = Vec::new();
        let mut left_out: Vec<LeftOut> = Vec::new();
        let mut left_out_pages: Vec<LeftOutPages> = Vec::new();
        for row in self.rows.iter().filter(|row| row.batch == id) {
            if row.order_id.is_empty() {
                match left_out_pages.last_mut() {
                    Some(run) if run.pdf == row.pdf && run.page_end + 1 == row.page => {
                        run.page_end = row.page;
                    }
                    _ => left_out_pages.push(LeftOutPages {
                        pdf: row.pdf,
                        page_start: row.page,
                        page_end: row.page,
                    }),
                }
                continue;
            }
            let follows = |order_id: &str, others: &[String], pdf: u8, page_end: u16| {
                row.part.unwrap_or(1) > 1
                    && (order_id == row.order_id || others.contains(&row.order_id))
                    && pdf == row.pdf
                    && page_end + 1 == row.page
            };
            if row.group.is_empty() {
                match left_out.last_mut() {
                    Some(left)
                        if follows(
                            &left.order_id,
                            &left.other_order_ids,
                            left.pdf,
                            left.page_end,
                        ) =>
                    {
                        left.page_end = row.page;
                    }
                    _ => left_out.push(LeftOut {
                        order_id: row.order_id.clone(),
                        other_order_ids: row.other_order_ids.clone(),
                        pdf: row.pdf,
                        page_start: row.page,
                        page_end: row.page,
                        reason: self.reason_of(row.pdf, row.page),
                    }),
                }
                continue;
            }
            match printed.last_mut() {
                Some((_, _, order))
                    if follows(
                        &order.order_id,
                        &order.other_order_ids,
                        order.pdf,
                        order.page_end,
                    ) =>
                {
                    order.page_end = row.page;
                    order.output_pages.push(row.output_page.unwrap_or(0));
                }
                _ => {
                    let at = (groups.iter().position(|group| group.code == row.group))
                        .unwrap_or(groups.len());
                    printed.push((at, row.output_page.unwrap_or(0), order_of(row)));
                }
            }
        }
        printed.sort_by_key(|(group, output_page, _)| (*group, *output_page));
        Some(Batch {
            id,
            inputs: (batch.input_pdfs.iter())
                .filter_map(|pdf| self.inputs.get(pdf).cloned())
                .collect(),
            inputs_unknown: (batch.input_pdfs.iter().copied())
                .filter(|pdf| !self.inputs.contains_key(pdf))
                .collect(),
            orders: printed.into_iter().map(|(_, _, order)| order).collect(),
            left_out,
            left_out_pages,
            groups,
            contents: self.contents.clone(),
        })
    }

    /// Every live batch, by number.
    pub fn live(&self) -> BTreeMap<u8, Batch> {
        (self.batches.keys())
            .filter_map(|id| Some((*id, self.batch(*id)?)))
            .collect()
    }

    /// Why the copy whose part 1 is `page` of `pdf` was left out: the first reason noted there.
    fn reason_of(&self, pdf: u8, page: u16) -> Option<Reason> {
        let kinds = self.problems.get(&(pdf, page))?;
        kinds.iter().find_map(|kind| Reason::of(kind))
    }
}

/// The printed copy whose part 1 is `row`.
fn order_of(row: &PageRow) -> Order {
    Order {
        order_id: row.order_id.clone(),
        other_order_ids: row.other_order_ids.clone(),
        tracking_id: row.tracking_id.clone(),
        courier: row.courier.clone(),
        content: row.content.unwrap_or(0),
        pdf: row.pdf,
        page_start: row.page,
        page_end: row.page,
        group: row.group.clone(),
        output_pages: vec![row.output_page.unwrap_or(0)],
        shop: row.shop.clone(),
    }
}

/// The text of `dir/name`; `None` when there is no such file.
fn text(dir: &Path, name: &str) -> Result<Option<String>, String> {
    match fs::read_to_string(dir.join(name)) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(unread(dir, name, e)),
    }
}

fn unread(dir: &Path, name: &str, why: impl std::fmt::Display) -> String {
    format!("{} cannot be read: {why}", dir.join(name).display())
}

fn missing(dir: &Path, name: &str) -> String {
    format!("{} is missing", dir.join(name).display())
}
