//! The three files of a [`Day`], `day.toml` last: it holds the SHA-256 of the two others.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use packing_engine::ids::{CourierCode, PdfId};
use packing_engine::orders::display_name;
use packing_engine::record::{ItemPick, OrderContent, SavedFinding, SavedOrder};

use super::day_toml::{
    DAY_TOML_SCHEMA, LabelBatch, LabelGroup, LabelPdf, OrderContentSummary, Reprint, Root, sealed,
};
use super::numbered::Numbered;
use super::{DAY_TOML, Day, LiveBatch, ORDER_CONTENTS_TOML, ORDERS_CSV, contents_toml, orders_csv};
use crate::files::sha256_of_bytes;

/// Each file's name and text, `day.toml` last.
pub(crate) fn texts(day: &Day) -> [(&'static str, String); 3] {
    let orders = orders_csv::text(day.live.iter().flat_map(|(batch, live)| {
        live.saved
            .orders
            .iter()
            .map(move |order| (*batch, live.content_ids[order.content as usize], order))
    }));
    let contents = contents_toml::text(contents(day), day.next_content);
    let root = Root {
        schema: DAY_TOML_SCHEMA.to_string(),
        date: day.date,
        orders_csv_sha256: sha256_of_bytes(orders.as_bytes()),
        order_contents_sha256: sha256_of_bytes(contents.as_bytes()),
        input_pdfs: input_pdfs(day),
        label_sort_rules: Numbered(
            day.live
                .values()
                .map(|live| (live.rule_id, live.saved.sort_rule.clone()))
                .collect::<BTreeMap<_, _>>()
                .into_iter()
                .collect(),
        ),
        label_batches: day.live.values().map(label_batch).collect(),
        reprints: day
            .reprints
            .iter()
            .map(|reprint| Reprint {
                number: reprint.number,
                output_path: reprint.file.clone(),
                order_ids: reprint.order_ids.clone(),
            })
            .collect(),
    };
    let text = toml::to_string(&root).expect("plain TOML");
    let seal = sha256_of_bytes(text.as_bytes());
    [
        (ORDERS_CSV, orders),
        (ORDER_CONTENTS_TOML, contents),
        (DAY_TOML, sealed(text, &seal)),
    ]
}

/// Each content a live batch names, by its ID.
fn contents(day: &Day) -> Vec<(u16, OrderContent)> {
    let mut by_id: BTreeMap<u16, OrderContent> = BTreeMap::new();
    for live in day.live.values() {
        for (id, content) in live.content_ids.iter().zip(&live.saved.contents) {
            by_id.entry(*id).or_insert_with(|| content.clone());
        }
    }
    by_id.into_iter().collect()
}

/// Every input of the date, with what the live batches' written orders and findings say of it.
fn input_pdfs(day: &Day) -> Numbered<LabelPdf> {
    let lives: Vec<&LiveBatch> = day.live.values().collect();
    let entries = day
        .inputs
        .values()
        .map(|input| {
            let orders: Vec<&SavedOrder> = lives
                .iter()
                .flat_map(|live| &live.saved.orders)
                .filter(|order| order.pdf == input.pdf)
                .collect();
            let (earliest, latest) = ship_by_range(&orders);
            let named = |findings: fn(&LiveBatch) -> &Vec<SavedFinding>| {
                naming(lives.iter().flat_map(|live| findings(live)), input.pdf)
            };
            let entry = LabelPdf {
                filename: input.filename.clone(),
                size: input.size,
                hash_sha256: input.sha256.clone(),
                create_time: input.create_time.clone(),
                modify_time: input.modify_time.clone(),
                order_count: orders.len() as u16,
                page_count: input.page_count,
                earliest_ship_by_date: earliest,
                latest_ship_by_date: latest,
                couriers: couriers(&orders),
                shops: day.input_shops.get(&input.pdf).cloned().unwrap_or_default(),
                warnings: named(|live| &live.saved.warnings),
                errors: named(|live| &live.saved.errors),
            };
            (input.pdf.get() as u16, entry)
        })
        .collect();
    Numbered(entries)
}

fn naming<'a>(findings: impl Iterator<Item = &'a SavedFinding>, pdf: PdfId) -> Vec<String> {
    findings
        .filter(|finding| finding.pdf == Some(pdf))
        .map(|finding| finding.text.clone())
        .collect()
}

fn label_batch(live: &LiveBatch) -> LabelBatch {
    let saved = &live.saved;
    let orders: Vec<&SavedOrder> = saved.orders.iter().collect();
    let (earliest, latest) = ship_by_range(&orders);
    let result_groups = saved
        .outputs
        .iter()
        .filter_map(|output| {
            let code = output.group.as_deref()?;
            Some(LabelGroup {
                code: code.to_string(),
                output_path: output.file.clone(),
                press_print_time: live.sent.get(code).cloned(),
                is_printed: live.printed.contains(code),
                order_contents: order_contents(live, code),
            })
        })
        .collect();
    let texts = |findings: &[SavedFinding]| findings.iter().map(|f| f.text.clone()).collect();
    LabelBatch {
        id: saved.batch,
        create_time: live.create_time.clone(),
        modify_time: live.modify_time.clone(),
        input_pdfs: saved.inputs.iter().map(|input| input.pdf).collect(),
        sort_rule_id: live.rule_id,
        result_groups,
        picking_list: picking_list(live),
        earliest_ship_by_date: earliest,
        latest_ship_by_date: latest,
        couriers: couriers(&orders),
        warnings: texts(&saved.warnings),
        errors: texts(&saved.errors),
        left_out: saved.left_out.clone(),
        left_out_pages: saved.left_out_pages.clone(),
        order_count: orders.len() as u16,
        summary_pdf_path: saved
            .outputs
            .iter()
            .find(|output| output.group.is_none())
            .map_or_else(String::new, |output| output.file.clone()),
    }
}

/// A group's order contents, each once in the order it is first printed, with its number of orders.
fn order_contents(live: &LiveBatch, group: &str) -> Vec<OrderContentSummary> {
    let mut summaries: Vec<OrderContentSummary> = Vec::new();
    for order in live
        .saved
        .orders
        .iter()
        .filter(|order| order.group == group)
    {
        let id = live.content_ids[order.content as usize];
        match summaries
            .iter_mut()
            .find(|summary| summary.content_id == id)
        {
            Some(summary) => summary.order_count += 1,
            None => summaries.push(OrderContentSummary {
                content_id: id,
                order_count: 1,
            }),
        }
    }
    summaries
}

/// The units of each item over the batch, sorted by display name as the summary PDF prints them.
fn picking_list(live: &LiveBatch) -> Vec<ItemPick> {
    let mut units: BTreeMap<(String, String), u16> = BTreeMap::new();
    for order in &live.saved.orders {
        let content = &live.saved.contents[order.content as usize];
        for item in &content.items {
            let total = units
                .entry((item.name.clone(), item.variant.clone()))
                .or_default();
            *total = total.saturating_add(item.quantity);
        }
    }
    let mut list: Vec<ItemPick> = units
        .into_iter()
        .map(|((name, variant), quantity)| ItemPick {
            name,
            variant,
            quantity,
            sku: None,
        })
        .collect();
    list.sort_by_cached_key(|item| {
        (
            display_name(&item.name, &item.variant),
            item.name.clone(),
            item.variant.clone(),
        )
    });
    list
}

fn couriers(orders: &[&SavedOrder]) -> Vec<CourierCode> {
    let set: BTreeSet<&CourierCode> = orders.iter().filter_map(|o| o.courier.as_ref()).collect();
    set.into_iter().cloned().collect()
}

fn ship_by_range(orders: &[&SavedOrder]) -> (Option<Date>, Option<Date>) {
    let dates = orders.iter().filter_map(|order| order.ship_by_date);
    (dates.clone().min(), dates.max())
}
