//! A [`Day`] from a date's files before 4.0, for the migration: `day.toml` 3.x, `orders.csv` and
//! `order-contents.toml`. Every value saved is kept; what 3.x never held is empty. A file that does
//! not read, or an order, group or content one file names and another lacks, is damage.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::label_order::LabelOrder;
use packing_engine::record::{
    BatchSaved, InputPdf, LabelGroupRule, LabelSortRule, OutputFile, SavedOrder,
};
use packing_engine::schema::{Schema, SchemaFit};

use super::super::read::{Damage, toml_damage};
use super::super::seal::body_of;
use super::super::sort_rules::filter_now;
use super::super::{DAY_TOML, Day, LiveBatch, ORDER_CONTENTS_TOML, ORDERS_CSV};
use super::contents_toml;
use super::day_toml::{DAY_TOML_SCHEMA, LabelBatch, Root, SortRule};
use super::orders_csv::{Row, rows};

/// The date as its 3.x files hold it. A rule saved with no label order takes the legacy order.
pub fn read_v3(date: Date, day: &str, orders: &str, contents: &str) -> Result<Day, Damage> {
    let root = read_day_toml(date, day)?;
    let rows = rows(orders).map_err(|(line, reason)| Damage::of(ORDERS_CSV, Some(line), reason))?;
    let contents: contents_toml::Root = toml::from_str(contents)
        .map_err(|error| toml_damage(ORDER_CONTENTS_TOML, contents, &error))?;
    let damage = |reason: String| Damage::of(DAY_TOML, None, reason);
    let mut inputs: BTreeMap<PdfId, InputPdf> = BTreeMap::new();
    for (pdf, input) in &root.input_pdfs.0 {
        let pdf =
            u8::try_from(*pdf).map_err(|_| damage(format!("input PDF {pdf} is above 255")))?;
        let pdf = PdfId::new(pdf);
        inputs.insert(
            pdf,
            InputPdf {
                pdf,
                sha256: input.hash_sha256.clone(),
                filename: input.filename.clone(),
                page_count: input.page_count,
            },
        );
    }
    let mut seen: BTreeSet<(BatchId, &OrderId)> = BTreeSet::new();
    for row in &rows {
        let row_damage = |reason: String| Damage::of(ORDERS_CSV, Some(row.line), reason);
        if !seen.insert((row.batch, &row.order.order_id)) {
            let id = &row.order.order_id;
            return Err(row_damage(format!(
                "order {id} is listed twice in batch {}",
                row.batch
            )));
        }
        if !root.label_batches.iter().any(|batch| batch.id == row.batch) {
            return Err(row_damage(format!(
                "batch {} is not in day.toml",
                row.batch
            )));
        }
    }
    let mut live = BTreeMap::new();
    for batch in &root.label_batches {
        let mine: Vec<&Row> = rows.iter().filter(|row| row.batch == batch.id).collect();
        let (saved, content_ids) =
            batch_saved(batch, &root, &inputs, &mine, &contents).map_err(damage)?;
        live.insert(
            batch.id,
            LiveBatch {
                saved,
                rule_id: batch.sort_rule_id,
                content_ids,
                create_time: batch.create_time.clone(),
                modify_time: batch.modify_time.clone(),
                sent: (batch.result_groups.iter())
                    .filter_map(|g| Some((g.code.clone(), g.press_print_time.clone()?)))
                    .collect(),
                printed: (batch.result_groups.iter())
                    .filter(|g| g.is_printed)
                    .map(|g| g.code.clone())
                    .collect(),
            },
        );
    }
    let highest = (contents.order_content.0.iter())
        .map(|(id, _)| *id)
        .max()
        .unwrap_or(0);
    let mut day = Day {
        date,
        live,
        inputs,
        input_shops: BTreeMap::new(),
        next_content: highest + 1,
    };
    day.refresh_input_shops();
    Ok(day)
}

fn read_day_toml(date: Date, text: &str) -> Result<Root, Damage> {
    let damage = |reason: String| Damage::of(DAY_TOML, None, reason);
    let body = body_of(text);
    let root: Root = toml::from_str(body).map_err(|error| toml_damage(DAY_TOML, body, &error))?;
    match Schema::parse(&root.schema).map(|found| DAY_TOML_SCHEMA.fit(found)) {
        Some(SchemaFit::Reads) => {}
        _ => {
            let reason = format!("it is in format {}, which cannot be migrated", root.schema);
            return Err(damage(reason));
        }
    }
    if root.date != date {
        return Err(damage(format!(
            "it belongs to another date, {}",
            root.date.strftime("%a, %-d %b %Y")
        )));
    }
    Ok(root)
}

/// A rule as this copy holds it, in the words of today and with a label order.
fn rule_now(rule: &SortRule) -> LabelSortRule {
    let order = (rule.label_order.clone()).unwrap_or_else(LabelOrder::legacy);
    LabelSortRule {
        name: rule.name.clone(),
        label_order: Some(order),
        label_groups: (rule.label_groups.iter())
            .map(|group| LabelGroupRule {
                code: group.code.clone(),
                name: group.name.clone(),
                filter: group.filter.as_deref().map(filter_now),
                label_order: group.label_order.clone(),
            })
            .collect(),
    }
}

/// The batch as its `[[label_batches]]` entry and its rows of `orders.csv` hold it, with the
/// `OrderContentID` of each of its contents.
fn batch_saved(
    batch: &LabelBatch,
    root: &Root,
    inputs: &BTreeMap<PdfId, InputPdf>,
    rows: &[&Row],
    contents: &contents_toml::Root,
) -> Result<(BatchSaved, Vec<u16>), String> {
    let id = batch.id;
    let sort_rule = (root.label_sort_rules.get(batch.sort_rule_id))
        .map(rule_now)
        .ok_or_else(|| {
            format!(
                "batch {id} uses sort rule {}, which is not in this file",
                batch.sort_rule_id
            )
        })?;
    let batch_inputs = (batch.input_pdfs.iter())
        .map(|pdf| {
            (inputs.get(pdf).cloned()).ok_or_else(|| {
                format!("batch {id} uses input PDF {pdf}, which is not in this file")
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut ids: Vec<u16> = Vec::new();
    for row in rows {
        if !ids.contains(&row.content_id) {
            ids.push(row.content_id);
        }
    }
    let mut batch_contents = Vec::with_capacity(ids.len());
    for content_id in &ids {
        let content = contents.order_content.get(*content_id).ok_or_else(|| {
            format!("batch {id} uses content {content_id}, which is not in order-contents.toml")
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
            let group = &row.order.group;
            return Err(format!(
                "batch {id} has no group {group}, which orders.csv uses in line {}",
                row.line
            ));
        }
        let content = ids
            .iter()
            .position(|c| *c == row.content_id)
            .expect("numbered");
        orders.push(SavedOrder {
            content: u16::try_from(content).expect("a batch holds under 65536 contents"),
            ..row.order.clone()
        });
    }
    if usize::from(batch.order_count) != orders.len() {
        let (want, has) = (batch.order_count, orders.len());
        return Err(format!(
            "batch {id} has {want} orders in day.toml, but {has} in orders.csv"
        ));
    }
    let outputs = (batch.result_groups.iter())
        .map(|group| OutputFile {
            file: group.output_path.clone(),
            group: Some(group.code.clone()),
        })
        .collect();
    let saved = BatchSaved {
        batch: id,
        inputs: batch_inputs,
        sort_rule,
        contents: batch_contents,
        orders,
        left_out: batch.left_out.clone(),
        left_out_pages: batch.left_out_pages.clone(),
        outputs,
        warnings: Vec::new(),
        errors: Vec::new(),
    };
    Ok((saved, ids))
}
