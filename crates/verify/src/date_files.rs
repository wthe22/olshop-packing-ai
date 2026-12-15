//! A folder's `day.toml`, `orders.csv` and `order-contents.toml` read into the verifier's own
//! types, only the keys it needs; and each live batch as they say it.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::Deserialize;

use crate::orders_csv;
use crate::record::{Batch, Content, Group, Input, LeftOut, LeftOutPages, Order};

pub(crate) const DAY: &str = "day.toml";
const ORDERS: &str = "orders.csv";
const CONTENTS: &str = "order-contents.toml";

pub(crate) struct DateFiles {
    pub inputs: BTreeMap<u8, Input>,
    batches: Vec<BatchToml>,
    pub reprints: Vec<Reprint>,
    pub orders: Vec<Order>,
    contents: BTreeMap<u16, Content>,
}

#[derive(Deserialize)]
struct DayToml {
    #[serde(default)]
    input_pdfs: BTreeMap<String, InputToml>,
    #[serde(default)]
    label_batches: Vec<BatchToml>,
    #[serde(default)]
    reprints: Vec<Reprint>,
}

#[derive(Deserialize)]
struct InputToml {
    filename: String,
    hash_sha256: String,
    page_count: u16,
}

#[derive(Deserialize)]
struct BatchToml {
    id: u8,
    input_pdfs: Vec<u8>,
    #[serde(default)]
    result_groups: Vec<GroupToml>,
    #[serde(default)]
    left_out: Vec<LeftOut>,
    #[serde(default)]
    left_out_pages: Vec<LeftOutPages>,
}

#[derive(Deserialize)]
struct GroupToml {
    code: String,
    output_path: String,
}

#[derive(Deserialize)]
pub(crate) struct Reprint {
    pub number: u8,
    pub output_path: String,
    pub order_ids: Vec<String>,
}

#[derive(Deserialize)]
struct ContentsToml {
    #[serde(default)]
    order_content: BTreeMap<String, Content>,
}

impl DateFiles {
    /// The three files of `dir`; `None` when it has no `day.toml` (an empty date). An error names
    /// the file that does not read and why.
    pub fn read(dir: &Path) -> Result<Option<Self>, String> {
        let Some(day) = text(dir, DAY)? else {
            return Ok(None);
        };
        let day: DayToml = toml::from_str(&day).map_err(|e| unread(dir, DAY, e))?;
        let orders = text(dir, ORDERS)?.ok_or_else(|| missing(dir, ORDERS))?;
        let orders = orders_csv::read(&orders).map_err(|e| unread(dir, ORDERS, e))?;
        let contents = text(dir, CONTENTS)?.ok_or_else(|| missing(dir, CONTENTS))?;
        let contents: ContentsToml =
            toml::from_str(&contents).map_err(|e| unread(dir, CONTENTS, e))?;
        let mut inputs = BTreeMap::new();
        for (key, input) in day.input_pdfs {
            let pdf: u8 = key
                .parse()
                .map_err(|_| unread(dir, DAY, format!("input_pdfs key {key:?} is no PdfID")))?;
            let input = Input {
                pdf,
                sha256: input.hash_sha256,
                filename: input.filename,
                page_count: input.page_count,
            };
            inputs.insert(pdf, input);
        }
        let mut by_id = BTreeMap::new();
        for (key, content) in contents.order_content {
            let id: u16 = key.parse().map_err(|_| {
                unread(dir, CONTENTS, format!("order_content key {key:?} is no ID"))
            })?;
            by_id.insert(id, content);
        }
        Ok(Some(Self {
            inputs,
            batches: day.label_batches,
            reprints: day.reprints,
            orders,
            contents: by_id,
        }))
    }

    /// The live batch `id` as the files say it.
    pub fn batch(&self, id: u8) -> Option<Batch> {
        let batch = self.batches.iter().find(|batch| batch.id == id)?;
        Some(Batch {
            id,
            inputs: (batch.input_pdfs.iter())
                .filter_map(|pdf| self.inputs.get(pdf).cloned())
                .collect(),
            orders: (self.orders.iter())
                .filter(|order| order.batch == id)
                .cloned()
                .collect(),
            left_out: batch.left_out.clone(),
            left_out_pages: batch.left_out_pages.clone(),
            groups: (batch.result_groups.iter())
                .map(|group| Group {
                    code: group.code.clone(),
                    file: group.output_path.clone(),
                })
                .collect(),
            contents: self.contents.clone(),
        })
    }

    /// Every live batch, by number.
    pub fn live(&self) -> BTreeMap<u8, Batch> {
        (self.batches.iter())
            .filter_map(|batch| Some((batch.id, self.batch(batch.id)?)))
            .collect()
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
    format!("{} does not read: {why}", dir.join(name).display())
}

fn missing(dir: &Path, name: &str) -> String {
    format!("{} is missing beside {DAY}", dir.join(name).display())
}
