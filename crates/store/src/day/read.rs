//! A [`Day`] from its files' text, with the checks of save.md, *When a date opens*: a file that does
//! not read, a `date` that is not the folder's, a gap in `label-pages.csv`, or a batch, group, content or
//! copy one file names and another lacks is damage, named by file and line.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use jiff::civil::Date;
use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{BatchSaved, InputPdf, LabelSortRule, OrderContent, OutputFile};
use packing_engine::rules::SORT_RULE_SYNTAX;
use packing_engine::schema::{Schema, SchemaFit};

use super::batch_read::{BatchRows, batch_saved};
use super::day_toml::{DAY_TOML_SCHEMA, PrintBatch, Root};
use super::label_pages_csv::PageRow;
use super::problems_toml::{self, Problem};
use super::seal::body_of;
use super::sort_rules::filter_now;
use super::{
    CHECKSUM_TOML, DAY_TOML, Day, LABEL_PAGES_CSV, LiveBatch, ORDER_CONTENTS_CSV, PAGES_CSV,
    PROBLEMS_TOML, SUMMARY_TOML, contents_csv, label_pages_csv,
};

/// The first format whose pages are in `label-pages.csv` and whose sort rules name their syntax.
const LABEL_PAGES_SINCE: Schema = Schema::new(4, 1);

/// What is wrong with a date's files: the file, the line when one is to blame, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Damage {
    pub file: &'static str,
    pub line: Option<usize>,
    pub reason: String,
}

impl fmt::Display for Damage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}, line {line}: {}", self.file, self.reason),
            None => write!(f, "{}: {}", self.file, self.reason),
        }
    }
}

impl Damage {
    pub(super) fn of(file: &'static str, line: Option<usize>, reason: String) -> Self {
        Damage { file, line, reason }
    }
}

/// The text of a date's four files a [`Day`] is read from.
pub struct DateText<'a> {
    pub day: &'a str,
    pub pages: &'a str,
    pub contents: &'a str,
    pub problems: &'a str,
}

/// The files beside `day.toml` of a date whose `day.toml` is `day`: the pages of 4.0 are in
/// `pages.csv`.
pub(crate) fn data_files(day: &str) -> [&'static str; 5] {
    let pages = match schema_of(day) {
        Some(schema) if schema < LABEL_PAGES_SINCE => PAGES_CSV,
        _ => LABEL_PAGES_CSV,
    };
    [
        pages,
        ORDER_CONTENTS_CSV,
        PROBLEMS_TOML,
        SUMMARY_TOML,
        CHECKSUM_TOML,
    ]
}

/// The version a file's text says it is of: a TOML file's `schema` key, or the last column of a CSV
/// file's header.
pub(crate) fn schema_of(text: &str) -> Option<Schema> {
    let named = head_lines(text).find_map(|line| {
        (line.strip_prefix("schema = ")).or_else(|| Some(line.rsplit_once(",schema:")?.1))
    })?;
    Schema::parse(named.trim().trim_matches('"'))
}

/// Whether `day.toml` is of a newer minor version, or its sort rules of a newer syntax, than this
/// copy writes.
pub(crate) fn is_newer(day: &str) -> bool {
    let syntax = head_lines(day)
        .find_map(|line| line.strip_prefix("sort_rule_syntax = "))
        .and_then(|syntax| syntax.trim().parse::<i64>().ok());
    schema_of(day).is_some_and(|schema| DAY_TOML_SCHEMA.is_ahead(schema))
        || syntax.is_some_and(|syntax| syntax > SORT_RULE_SYNTAX)
}

/// The lines the versions of a file are named in.
fn head_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().take(10)
}

pub fn read_day(date: Date, text: &DateText<'_>) -> Result<Day, Damage> {
    let [pages, ..] = data_files(text.day);
    read_files(date, text).map_err(|damage| match damage.file {
        LABEL_PAGES_CSV => Damage {
            file: pages,
            ..damage
        },
        _ => damage,
    })
}

fn read_files(date: Date, text: &DateText<'_>) -> Result<Day, Damage> {
    let root = read_day_toml(date, text.day)?;
    let rows = label_pages_csv::rows_of(text.pages)
        .map_err(|(line, reason)| Damage::of(LABEL_PAGES_CSV, Some(line), reason))?;
    let contents = contents_csv::contents_of(text.contents)
        .map_err(|(line, reason)| Damage::of(ORDER_CONTENTS_CSV, Some(line), reason))?;
    let problems = problems_toml::read(text.problems)
        .map_err(|error| toml_damage(PROBLEMS_TOML, text.problems, &error))?;
    if let Some(kind) = problems_toml::unknown_type(&problems) {
        let reason = format!("this version of the app does not know the problem type {kind:?}");
        return Err(Damage::of(PROBLEMS_TOML, None, reason));
    }
    let head = Head::of(&root)?;
    check_pages(&head, &rows)?;
    let mut by_page: BTreeMap<(u8, u16), Vec<Problem>> = BTreeMap::new();
    for page in problems.pages {
        by_page.insert((page.pdf_id.get(), page.page), page.problems);
    }
    let printed = printed_copies(&rows);
    let mut live = BTreeMap::new();
    for (&batch, print) in &head.batches {
        let mine: Vec<&(usize, PageRow)> =
            rows.iter().filter(|(_, row)| row.batch == batch).collect();
        let on_batch = (problems.batch.0.iter())
            .find(|(id, _)| *id == u16::from(batch.get()))
            .map(|(_, list)| list.as_slice())
            .unwrap_or_default();
        let facts = BatchRows {
            batch,
            head: head.saved(batch, print)?,
            rows: &mine,
            contents: &contents,
            problems: &by_page,
            on_batch,
            printed: &printed,
        };
        let (saved, content_ids) = batch_saved(&facts)?;
        live.insert(batch, head.live(saved, content_ids, print));
    }
    let next_content = contents.keys().next_back().map_or(1, |id| id + 1);
    let mut day = Day {
        date,
        live,
        inputs: head.inputs,
        input_shops: BTreeMap::new(),
        next_content,
    };
    day.keep_content_ids_from(highest_content_id(&day) + 1);
    day.refresh_input_shops();
    Ok(day)
}

/// `day.toml` alone: the date's batches, their inputs, group PDFs and marks, without their orders.
pub fn read_day_head(date: Date, day: &str) -> Result<Day, Damage> {
    let root = read_day_toml(date, day)?;
    let head = Head::of(&root)?;
    let mut live = BTreeMap::new();
    for (&batch, print) in &head.batches {
        let saved = head.saved(batch, print)?;
        live.insert(batch, head.live(saved, Vec::new(), print));
    }
    Ok(Day {
        date,
        live,
        inputs: head.inputs,
        input_shops: BTreeMap::new(),
        next_content: 1,
    })
}

fn highest_content_id(day: &Day) -> u16 {
    (day.live.values())
        .flat_map(|live| live.content_ids.iter().copied())
        .max()
        .unwrap_or(0)
}

/// What `day.toml` holds, numbered: each input with its batch, each sort rule, each batch.
struct Head {
    inputs: BTreeMap<PdfId, InputPdf>,
    input_batch: BTreeMap<PdfId, BatchId>,
    rules: BTreeMap<u16, LabelSortRule>,
    batches: BTreeMap<BatchId, PrintBatch>,
}

impl Head {
    fn of(root: &Root) -> Result<Head, Damage> {
        let damage = |reason: String| Damage::of(DAY_TOML, None, reason);
        let mut inputs = BTreeMap::new();
        for (pdf, input) in &root.input_pdfs.0 {
            let pdf =
                u8::try_from(*pdf).map_err(|_| damage(format!("input PDF {pdf} is above 255")))?;
            let pdf = PdfId::new(pdf);
            inputs.insert(
                pdf,
                InputPdf {
                    pdf,
                    sha256: input.sha256.clone(),
                    filename: input.file_name.clone(),
                    page_count: input.page_count,
                },
            );
        }
        let rules = (root.sort_rules.0.iter())
            .map(|(id, rule)| (*id, LabelSortRule::from(rule.clone())))
            .collect();
        let mut batches = BTreeMap::new();
        let mut input_batch = BTreeMap::new();
        for (id, print) in &root.print_batches.0 {
            let batch = u8::try_from(*id)
                .map(BatchId::new)
                .map_err(|_| damage(format!("batch {id} is above 255")))?;
            for pdf in &print.input_pdfs {
                if !inputs.contains_key(pdf) {
                    return Err(damage(format!(
                        "batch {batch} uses input PDF {pdf}, which is not in this file"
                    )));
                }
                if input_batch.insert(*pdf, batch).is_some() {
                    return Err(damage(format!("input PDF {pdf} is in two batches")));
                }
            }
            batches.insert(batch, print.clone());
        }
        Ok(Head {
            inputs,
            input_batch,
            rules,
            batches,
        })
    }

    /// A batch's record without its pages: its inputs, rule and group PDFs.
    fn saved(&self, batch: BatchId, print: &PrintBatch) -> Result<BatchSaved, Damage> {
        let rule = self.rules.get(&print.sort_rule_id).ok_or_else(|| {
            let reason = format!(
                "batch {batch} uses sort rule {}, which is not in this file",
                print.sort_rule_id
            );
            Damage::of(DAY_TOML, None, reason)
        })?;
        Ok(BatchSaved {
            batch,
            inputs: print
                .input_pdfs
                .iter()
                .map(|pdf| self.inputs[pdf].clone())
                .collect(),
            sort_rule: rule.clone(),
            contents: Vec::new(),
            orders: Vec::new(),
            left_out: Vec::new(),
            left_out_pages: Vec::new(),
            outputs: (print.group_pdfs.iter())
                .map(|group| OutputFile {
                    file: group.file_name.clone(),
                    group: Some(group.code.clone()),
                })
                .collect(),
            warnings: Vec::new(),
            errors: Vec::new(),
        })
    }

    fn live(&self, saved: BatchSaved, content_ids: Vec<u16>, print: &PrintBatch) -> LiveBatch {
        LiveBatch {
            saved,
            rule_id: print.sort_rule_id,
            content_ids,
            create_time: print.create_time.clone(),
            modify_time: print.modify_time.clone(),
            sent: (print.group_pdfs.iter())
                .filter_map(|g| Some((g.code.clone(), g.press_print_time.clone()?)))
                .collect(),
            printed: (print.group_pdfs.iter())
                .filter(|g| g.is_printed)
                .map(|g| g.code.clone())
                .collect(),
        }
    }
}

/// Every page of every input once, in order, each of its input's batch: a gap is damage.
fn check_pages(head: &Head, rows: &[(usize, PageRow)]) -> Result<(), Damage> {
    let mut expected = (head.inputs.values())
        .flat_map(|input| (1..=input.page_count).map(move |page| (input.pdf, page)));
    for (line, row) in rows {
        let damage = |reason: String| Damage::of(LABEL_PAGES_CSV, Some(*line), reason);
        let Some(&batch) = head.input_batch.get(&row.pdf) else {
            return Err(damage(format!(
                "input PDF {} is in no batch of day.toml",
                row.pdf
            )));
        };
        match expected.next() {
            Some(want) if want == (row.pdf, row.page) => {}
            Some((pdf, page)) => {
                return Err(damage(format!(
                    "the row of input PDF {pdf}, page {page} is missing"
                )));
            }
            None => {
                return Err(damage(
                    "this row is for a page the input PDFs do not have".into(),
                ));
            }
        }
        if row.batch != batch {
            return Err(damage(format!(
                "input PDF {} belongs to batch {batch}, not to batch {}",
                row.pdf, row.batch
            )));
        }
    }
    match expected.next() {
        Some((pdf, page)) => Err(Damage::of(
            LABEL_PAGES_CSV,
            None,
            format!("the row of input PDF {pdf}, page {page} is missing"),
        )),
        None => Ok(()),
    }
}

/// The batch that printed each Order ID, for a copy left out as saved earlier.
fn printed_copies(rows: &[(usize, PageRow)]) -> BTreeMap<OrderId, BTreeSet<BatchId>> {
    let mut printed: BTreeMap<OrderId, BTreeSet<BatchId>> = BTreeMap::new();
    for (_, row) in rows {
        if let (Some(_), Some((order_id, 1))) = (&row.printed, &row.copy) {
            printed
                .entry(order_id.clone())
                .or_default()
                .insert(row.batch);
        }
    }
    printed
}

/// `day.toml` with its sort rules in the words of today.
fn read_day_toml(date: Date, text: &str) -> Result<Root, Damage> {
    let damage = |reason: String| Damage::of(DAY_TOML, None, reason);
    let body = body_of(text);
    let mut root: Root =
        toml::from_str(body).map_err(|error| toml_damage(DAY_TOML, body, &error))?;
    match Schema::parse(&root.schema).map(|found| DAY_TOML_SCHEMA.fit(found)) {
        Some(SchemaFit::Reads) => {}
        Some(SchemaFit::Newer) => {
            return Err(damage(
                "it was saved by a newer version of the app, so update the app".into(),
            ));
        }
        Some(SchemaFit::Older) | None => {
            return Err(damage(format!(
                "it is in format {}, but this version of the app only reads {}",
                root.schema,
                DAY_TOML_SCHEMA.family()
            )));
        }
    }
    if root.date != date {
        return Err(damage(format!(
            "it belongs to another date, {}",
            root.date.strftime("%a, %-d %b %Y")
        )));
    }
    if Schema::parse(&root.schema).is_some_and(|found| found < LABEL_PAGES_SINCE) {
        let groups = (root.sort_rules.0.iter_mut()).flat_map(|(_, rule)| &mut rule.groups);
        for filter in groups.filter_map(|group| group.filter.as_mut()) {
            *filter = filter_now(filter);
        }
        return Ok(root);
    }
    match root.sort_rule_syntax {
        None => Err(damage("sort_rule_syntax is missing".into())),
        Some(syntax) if syntax < SORT_RULE_SYNTAX => Err(damage(format!(
            "sort_rule_syntax must be {SORT_RULE_SYNTAX}"
        ))),
        Some(_) => Ok(root),
    }
}

pub(super) fn toml_damage(file: &'static str, text: &str, error: &toml::de::Error) -> Damage {
    Damage {
        file,
        line: error
            .span()
            .map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1),
        reason: error.message().to_string(),
    }
}

/// An empty content: a row that names none has no item lines read.
pub(super) fn no_items() -> OrderContent {
    OrderContent { items: Vec::new() }
}
