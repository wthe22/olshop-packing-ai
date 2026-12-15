//! A [`Day`] from its three files' text, with the checks of save.md, *When a date opens*, step 3:
//! a file that does not read, a `date` that is not the folder's, or an order, group or content
//! one file names and another lacks is damage, named by file and line.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use jiff::civil::Date;
use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{
    BatchSaved, InputPdf, OrderContent, OutputFile, SavedFinding, SavedOrder,
};
use packing_engine::schema::{Schema, SchemaFit};

use super::day_toml::{DAY_TOML_SCHEMA, LabelBatch, LabelPdf, Root, unseal};
use super::numbered::Numbered;
use super::orders_csv::{Row, rows};
use super::{DAY_TOML, Day, LiveBatch, ORDER_CONTENTS_TOML, ORDERS_CSV, Reprint, contents_toml};
use crate::files::sha256_of_bytes;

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

/// The text of a date's files. Without `orders` and `contents` the date shows its batches with
/// no orders: a file missing, or changed and not accepted yet, that does not read.
pub struct DateText<'a> {
    pub day: &'a str,
    pub orders_and_contents: Option<(&'a str, &'a str)>,
}

pub fn read_day(date: Date, text: &DateText<'_>) -> Result<Day, Damage> {
    let root = read_day_toml(date, text.day)?;
    let (rows, contents, auto_increment) = match text.orders_and_contents {
        Some((orders, contents)) => {
            let rows = rows(orders).map_err(|(line, reason)| Damage {
                file: ORDERS_CSV,
                line: Some(line),
                reason,
            })?;
            let contents: contents_toml::Root = toml::from_str(contents)
                .map_err(|error| toml_damage(ORDER_CONTENTS_TOML, contents, &error))?;
            (rows, contents.order_content, contents.auto_increment)
        }
        None => (Vec::new(), Numbered::default(), 1),
    };
    assemble(
        date,
        Files {
            root,
            rows,
            contents,
            auto_increment,
            with_orders: text.orders_and_contents.is_some(),
        },
    )
}

/// `day.toml` alone: the date's batches without their orders, and how many orders they hold.
pub fn read_day_head(date: Date, day: &str) -> Result<(Day, usize), Damage> {
    let root = read_day_toml(date, day)?;
    let orders = root
        .label_batches
        .iter()
        .map(|batch| usize::from(batch.order_count))
        .sum();
    let files = Files {
        root,
        rows: Vec::new(),
        contents: Numbered::default(),
        auto_increment: 1,
        with_orders: false,
    };
    Ok((assemble(date, files)?, orders))
}

/// The three files as read, before they are checked against each other.
struct Files {
    root: Root,
    rows: Vec<Row>,
    contents: Numbered<OrderContent>,
    auto_increment: u16,
    /// False: `orders.csv` and `order-contents.toml` were not read; the batches have no orders.
    with_orders: bool,
}

fn read_day_toml(date: Date, text: &str) -> Result<Root, Damage> {
    let damage = |reason: String| Damage {
        file: DAY_TOML,
        line: None,
        reason,
    };
    let (body, seal) =
        unseal(text).ok_or_else(|| damage("its last line is not its seal".into()))?;
    if sha256_of_bytes(body.as_bytes()).as_str() != seal {
        return Err(damage("it was changed outside the program".into()));
    }
    let root: Root = toml::from_str(body).map_err(|error| toml_damage(DAY_TOML, body, &error))?;
    match Schema::parse(&root.schema).map(|found| DAY_TOML_SCHEMA.fit(found)) {
        Some(SchemaFit::Reads) => {}
        Some(SchemaFit::Newer) => {
            return Err(damage(format!(
                "it is of a newer format (schema {}): this copy reads {}",
                root.schema,
                DAY_TOML_SCHEMA.family()
            )));
        }
        Some(SchemaFit::Older) | None => {
            return Err(damage(format!(
                "schema {} is not one this copy reads ({})",
                root.schema,
                DAY_TOML_SCHEMA.family()
            )));
        }
    }
    if root.date != date {
        return Err(damage(format!("it names the date {}", root.date)));
    }
    Ok(root)
}

fn assemble(date: Date, files: Files) -> Result<Day, Damage> {
    let (root, rows) = (&files.root, &files.rows);
    let day_damage = |reason: String| Damage {
        file: DAY_TOML,
        line: None,
        reason,
    };
    let mut inputs: BTreeMap<PdfId, InputPdf> = BTreeMap::new();
    for (pdf, input) in &root.input_pdfs.0 {
        let pdf =
            u8::try_from(*pdf).map_err(|_| day_damage(format!("input PDF {pdf} is above 255")))?;
        inputs.insert(PdfId::new(pdf), input_pdf(pdf, input));
    }
    let mut seen: BTreeSet<(BatchId, &OrderId)> = BTreeSet::new();
    for row in rows {
        if !seen.insert((row.batch, &row.order.order_id)) {
            return Err(row_damage(
                row,
                format!(
                    "{} is there twice in batch {}",
                    row.order.order_id, row.batch
                ),
            ));
        }
        if !root.label_batches.iter().any(|batch| batch.id == row.batch) {
            return Err(row_damage(
                row,
                format!("batch {} is not in day.toml", row.batch),
            ));
        }
    }
    let mut live = BTreeMap::new();
    for batch in &root.label_batches {
        let mine: Vec<&Row> = rows.iter().filter(|row| row.batch == batch.id).collect();
        let saved = batch_saved(batch, &files, &inputs, &mine).map_err(day_damage)?;
        let content_ids = content_ids(&mine);
        live.insert(
            batch.id,
            LiveBatch {
                saved,
                rule_id: batch.sort_rule_id,
                content_ids,
                create_time: batch.create_time.clone(),
                modify_time: batch.modify_time.clone(),
                sent: batch
                    .result_groups
                    .iter()
                    .filter_map(|g| Some((g.code.clone(), g.press_print_time.clone()?)))
                    .collect(),
                printed: batch
                    .result_groups
                    .iter()
                    .filter(|g| g.is_printed)
                    .map(|g| g.code.clone())
                    .collect(),
            },
        );
    }
    let highest = files
        .contents
        .0
        .iter()
        .map(|(id, _)| *id)
        .max()
        .unwrap_or(0);
    let stored_shops = root
        .input_pdfs
        .0
        .iter()
        .filter(|(_, input)| !input.shops.is_empty())
        .filter_map(|(pdf, input)| {
            Some((PdfId::new(u8::try_from(*pdf).ok()?), input.shops.clone()))
        })
        .collect();
    let mut day = Day {
        date,
        live,
        inputs,
        input_shops: stored_shops,
        reprints: root
            .reprints
            .iter()
            .map(|reprint| Reprint {
                number: reprint.number,
                file: reprint.output_path.clone(),
                order_ids: reprint.order_ids.clone(),
            })
            .collect(),
        next_content: files.auto_increment.max(highest + 1),
    };
    // The orders say it best when they are read; `day.toml`'s own words stand without them, and
    // a date saved before `shops`, as schema 3.0, has none until its orders are read.
    if files.with_orders {
        day.refresh_input_shops();
    }
    Ok(day)
}

fn input_pdf(pdf: u8, input: &LabelPdf) -> InputPdf {
    InputPdf {
        pdf: PdfId::new(pdf),
        sha256: input.hash_sha256.clone(),
        filename: input.filename.clone(),
        size: input.size,
        page_count: input.page_count,
        create_time: input.create_time.clone(),
        modify_time: input.modify_time.clone(),
    }
}

/// The batch as its `[[label_batches]]` entry and its rows of `orders.csv` hold it.
fn batch_saved(
    batch: &LabelBatch,
    files: &Files,
    inputs: &BTreeMap<PdfId, InputPdf>,
    rows: &[&Row],
) -> Result<BatchSaved, String> {
    let (root, id) = (&files.root, batch.id);
    let sort_rule = root
        .label_sort_rules
        .get(batch.sort_rule_id)
        .ok_or_else(|| {
            format!(
                "batch {id} names sort rule {}, which it lacks",
                batch.sort_rule_id
            )
        })?
        .clone();
    let batch_inputs = batch
        .input_pdfs
        .iter()
        .map(|pdf| {
            inputs
                .get(pdf)
                .cloned()
                .ok_or_else(|| format!("batch {id} names input {pdf}, which it lacks"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ids = content_ids(rows);
    let mut batch_contents = Vec::with_capacity(ids.len());
    for content_id in &ids {
        let content = files.contents.get(*content_id).ok_or_else(|| {
            format!("batch {id} names content {content_id}, which order-contents.toml lacks")
        })?;
        batch_contents.push(content.clone());
    }
    let mut orders = Vec::with_capacity(rows.len());
    for row in rows {
        if !batch
            .result_groups
            .iter()
            .any(|g| g.code == row.order.group)
        {
            return Err(format!(
                "batch {id} has no group {}, which orders.csv line {} names",
                row.order.group, row.line
            ));
        }
        let content = ids
            .iter()
            .position(|c| *c == row.content_id)
            .expect("numbered");
        orders.push(SavedOrder {
            content: content as u16,
            ..row.order.clone()
        });
    }
    if files.with_orders && usize::from(batch.order_count) != orders.len() {
        return Err(format!(
            "batch {id} has {} orders, and orders.csv {}",
            batch.order_count,
            orders.len()
        ));
    }
    let mut outputs: Vec<OutputFile> = batch
        .result_groups
        .iter()
        .map(|group| OutputFile {
            file: group.output_path.clone(),
            group: Some(group.code.clone()),
        })
        .collect();
    // A summary PDF an older save wrote: kept in the record as it was, never an output.
    if !batch.summary_pdf_path.is_empty() {
        outputs.push(OutputFile {
            file: batch.summary_pdf_path.clone(),
            group: None,
        });
    }
    let findings = |texts: &[String], of_input: fn(&LabelPdf) -> &Vec<String>| {
        texts
            .iter()
            .map(|text| SavedFinding {
                pdf: batch.input_pdfs.iter().copied().find(|pdf| {
                    root.input_pdfs
                        .get(pdf.get() as u16)
                        .is_some_and(|input| of_input(input).contains(text))
                }),
                text: text.clone(),
            })
            .collect()
    };
    Ok(BatchSaved {
        batch: id,
        inputs: batch_inputs,
        sort_rule,
        contents: batch_contents,
        orders,
        left_out: batch.left_out.clone(),
        left_out_pages: batch.left_out_pages.clone(),
        outputs,
        warnings: findings(&batch.warnings, |input| &input.warnings),
        errors: findings(&batch.errors, |input| &input.errors),
    })
}

/// The content IDs of a batch's rows in order of first appearance: the batch's contents.
fn content_ids(rows: &[&Row]) -> Vec<u16> {
    let mut ids = Vec::new();
    for row in rows {
        if !ids.contains(&row.content_id) {
            ids.push(row.content_id);
        }
    }
    ids
}

fn row_damage(row: &Row, reason: String) -> Damage {
    Damage {
        file: ORDERS_CSV,
        line: Some(row.line),
        reason,
    }
}

fn toml_damage(file: &'static str, text: &str, error: &toml::de::Error) -> Damage {
    Damage {
        file,
        line: error
            .span()
            .map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1),
        reason: error.message().to_string(),
    }
}
