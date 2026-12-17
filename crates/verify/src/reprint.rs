//! A reprint (reprint.md): the new `day.toml` names exactly its orders, in printing order; V2 for
//! every input it copies from, in its own date's folder; and V5 for its file — page *k* has the
//! digest of the source page its orders put at *k*, and the page count adds up.

use std::collections::BTreeMap;
use std::path::Path;

use crate::date_files::DateFiles;
use crate::files::{InputPages, InputProblem, input_pages, output_pages};
use crate::{Findings, ReprintCheck, ReprintSource};

pub(crate) fn check_reprint(check: &ReprintCheck<'_>, today: &DateFiles, findings: &mut Findings) {
    let Some(reprint) = today.reprints.iter().find(|r| r.number == check.number) else {
        findings.error(format!(
            "the new day.toml holds no reprint {}",
            check.number
        ));
        return;
    };
    let ids: Vec<&str> = check.orders.iter().map(|o| o.order_id.as_str()).collect();
    if reprint.order_ids != ids {
        findings.error(format!(
            "the new day.toml names the orders {:?} for reprint {}, it is of {ids:?}",
            reprint.order_ids, check.number
        ));
    }
    let mut dates: BTreeMap<&str, Option<DateFiles>> = BTreeMap::new();
    let mut inputs: BTreeMap<(&str, String), Option<Vec<u64>>> = BTreeMap::new();
    let mut due: Vec<(Option<u64>, String)> = Vec::new();
    for order in check.orders {
        let date = dates
            .entry(order.date.as_str())
            .or_insert_with(|| date_files(check.data_dir, &order.date, findings));
        let Some(source) = date.as_ref().and_then(|date| source(date, order, findings)) else {
            continue;
        };
        let pages = inputs
            .entry((order.date.as_str(), source.sha256.clone()))
            .or_insert_with(|| order_input(check.data_dir, order, &source.sha256, findings));
        for page in source.page_start..=source.page_end {
            let digest = pages
                .as_ref()
                .and_then(|pages| pages.get((page as usize).checked_sub(1)?))
                .copied();
            let what = format!(
                "page {page} of the input of order {} ({})",
                order.order_id, order.date
            );
            due.push((digest, what));
        }
    }
    let file = &reprint.output_path;
    let found = output_pages(file, due.len(), check.work_dir, findings);
    for (at, (digest, what)) in due.iter().enumerate() {
        match (digest, found.get(at)) {
            (None, _) => {}
            (Some(_), None) => findings.error(format!("{what} is not in {file}")),
            (Some(due), Some(found)) if due == found => {}
            (Some(_), Some(_)) => {
                findings.error(format!("page {} of {file} is not {what}", at + 1))
            }
        }
    }
}

/// Where an order's pages are: its input's SHA-256 and its page range.
struct Source {
    sha256: String,
    page_start: u16,
    page_end: u16,
}

fn date_files(data_dir: &Path, date: &str, findings: &mut Findings) -> Option<DateFiles> {
    match DateFiles::read(&data_dir.join(date)) {
        Ok(Some(files)) => Some(files),
        Ok(None) => {
            findings.error(format!("{date} has no saved batch"));
            None
        }
        Err(why) => {
            findings.error(why);
            None
        }
    }
}

/// The order's row in its date's `orders.csv`, the newest batch's when it was saved again, and its
/// input in that date's `day.toml`.
fn source(date: &DateFiles, order: &ReprintSource, findings: &mut Findings) -> Option<Source> {
    let Some(row) = date
        .orders
        .iter()
        .filter(|row| row.order_id == order.order_id)
        .max_by_key(|row| row.batch)
    else {
        findings.error(format!(
            "order {} is not in the orders of {}",
            order.order_id, order.date
        ));
        return None;
    };
    let Some(input) = date.inputs.get(&row.pdf) else {
        findings.error(format!(
            "order {} names input {} of {}, which its day.toml does not hold",
            order.order_id, row.pdf, order.date
        ));
        return None;
    };
    Some(Source {
        sha256: input.sha256.clone(),
        page_start: row.page_start,
        page_end: row.page_end,
    })
}

/// The page digests of an order's input, after V2.
fn order_input(
    data_dir: &Path,
    order: &ReprintSource,
    sha256: &str,
    findings: &mut Findings,
) -> Option<Vec<u64>> {
    let input = format!("the input of order {} ({})", order.order_id, order.date);
    match input_pages(&[&data_dir.join(&order.date)], sha256) {
        Ok(InputPages { digests, changed }) => {
            if changed {
                findings.warning(format!(
                    "{input} has changed since it was saved; it is used as it is"
                ));
            }
            Some(digests)
        }
        Err(problem) => {
            let why = match problem {
                InputProblem::Missing => "is not in its date's inputs",
                InputProblem::NotPdf => "cannot be read as a PDF",
            };
            findings.error(format!("{input} {why}"));
            None
        }
    }
}
