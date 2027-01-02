//! A batch's record from its rows of `label-pages.csv` and its problems: its printed copies in printing
//! order, its copies left out with their reason, its pages in no copy, and its warnings and errors
//! with their words made again from their parts.

use std::collections::{BTreeMap, BTreeSet};

use packing_engine::ids::{BatchId, OrderId, PdfId};
use packing_engine::record::{
    BatchSaved, CopyRead, FindingKind, LeftOutCopy, LeftOutPages, LeftOutReason, Named,
    OrderContent, OtherOrderIds, PageReason, SavedFinding, SavedOrder, finding_text,
};

use super::LABEL_PAGES_CSV;
use super::label_pages_csv::{PageRow, RowValues};
use super::problems_toml::{Problem, VERIFIER_TYPES};
use super::read::{Damage, no_items};

/// What a batch is read from.
pub(super) struct BatchRows<'a> {
    pub batch: BatchId,
    /// Its inputs, rule and group PDFs, from `day.toml`.
    pub head: BatchSaved,
    pub rows: &'a [&'a (usize, PageRow)],
    pub contents: &'a BTreeMap<u16, OrderContent>,
    pub problems: &'a BTreeMap<(u8, u16), Vec<Problem>>,
    pub on_batch: &'a [Problem],
    /// The batches that printed each Order ID of the date.
    pub printed: &'a BTreeMap<OrderId, BTreeSet<BatchId>>,
}

/// A copy as its rows give it.
struct Copy<'a> {
    line: usize,
    pdf: PdfId,
    page_start: u16,
    page_end: u16,
    order_id: OrderId,
    other_ids: OtherOrderIds,
    /// Its group PDF and first output page; none: left out.
    printed: Option<(String, u16)>,
    values: &'a RowValues,
}

const COPY_REASONS: [&str; 3] = ["repeat", "changed_copies", "saved_earlier"];
const PAGE_REASONS: [&str; 4] = ["packing_list", "not_a_label", "no_order_id", "other_order"];

/// The batch's record, and the `OrderContentID` of each of its contents.
pub(super) fn batch_saved(facts: &BatchRows<'_>) -> Result<(BatchSaved, Vec<u16>), Damage> {
    let (copies, runs) = copies_of(facts)?;
    check_groups(facts)?;
    let mut saved = facts.head.clone();
    let mut content_ids: Vec<u16> = Vec::new();
    let mut printed: Vec<&Copy<'_>> = copies.iter().filter(|c| c.printed.is_some()).collect();
    let group_at = |code: &str| {
        (saved.outputs.iter()).position(|output| output.group.as_deref() == Some(code))
    };
    printed.sort_by_key(|copy| {
        let (code, page) = copy.printed.as_ref().expect("printed");
        (group_at(code), *page)
    });
    for copy in &printed {
        let content = content_of(facts, copy)?;
        let id = copy.values.content_id.unwrap_or(0);
        let at = match saved.contents.iter().position(|held| *held == content) {
            Some(at) => at,
            None => {
                saved.contents.push(content);
                content_ids.push(id);
                saved.contents.len() - 1
            }
        };
        let values = copy.values;
        saved.orders.push(SavedOrder {
            order_id: copy.order_id.clone(),
            other_ids: copy.other_ids.clone(),
            tracking_id: values.tracking_id.clone(),
            courier: values.courier.clone(),
            shop: values.shop.clone(),
            content: u16::try_from(at).expect("a batch holds under 65536 contents"),
            total_quantity: values.total_quantity,
            ship_by_date: values.ship_by_date,
            area: values.area.clone(),
            weight: values.weight(),
            pdf: copy.pdf,
            page_start: copy.page_start,
            page_end: copy.page_end,
            group: copy.printed.as_ref().expect("printed").0.clone(),
        });
    }
    for copy in copies.iter().filter(|copy| copy.printed.is_none()) {
        saved.left_out.push(left_out(facts, &printed, copy)?);
    }
    saved.left_out_pages = runs;
    findings(facts, &copies, &mut saved);
    Ok((saved, content_ids))
}

/// The batch's copies, and its pages in no copy as runs of one input and one reason.
fn copies_of<'a>(facts: &BatchRows<'a>) -> Result<(Vec<Copy<'a>>, Vec<LeftOutPages>), Damage> {
    let mut copies: Vec<Copy<'a>> = Vec::new();
    let mut runs: Vec<LeftOutPages> = Vec::new();
    for (line, row) in facts.rows.iter().map(|entry| (&entry.0, &entry.1)) {
        let damage = |reason: String| Damage::of(LABEL_PAGES_CSV, Some(*line), reason);
        match &row.copy {
            None if row.printed.is_some() => {
                return Err(damage(
                    "the page is in an output PDF but has no order_id".into(),
                ));
            }
            None => {
                let Some(reason) = reason_of(facts, row.pdf, row.page, &PAGE_REASONS) else {
                    continue;
                };
                let reason = page_reason(reason);
                match runs.last_mut() {
                    Some(run)
                        if run.pdf == row.pdf
                            && run.reason == reason
                            && run.page_end + 1 == row.page =>
                    {
                        run.page_end = row.page;
                    }
                    _ => runs.push(LeftOutPages {
                        pdf: row.pdf,
                        page_start: row.page,
                        page_end: row.page,
                        reason,
                    }),
                }
            }
            Some((order_id, 1)) => copies.push(Copy {
                line: *line,
                pdf: row.pdf,
                page_start: row.page,
                page_end: row.page,
                order_id: order_id.clone(),
                other_ids: OtherOrderIds {
                    ids: row.values.other_order_ids.clone(),
                    ..OtherOrderIds::default()
                },
                printed: row.printed.clone(),
                values: &row.values,
            }),
            Some((order_id, part)) => {
                let follows = copies.last_mut().filter(|copy| {
                    (copy.order_id == *order_id || copy.other_ids.ids.contains(order_id))
                        && copy.pdf == row.pdf
                        && copy.page_end + 1 == row.page
                        && u16::from(*part) == row.page - copy.page_start + 1
                        && next_output_page(copy, &row.printed)
                });
                match follows {
                    Some(copy) => {
                        copy.page_end = row.page;
                        if copy.order_id != *order_id {
                            copy.other_ids.pages.insert(row.page, order_id.clone());
                        }
                    }
                    None => {
                        return Err(damage(format!(
                            "part {part} of order {order_id} does not come right after its part {}",
                            part - 1
                        )));
                    }
                }
            }
        }
    }
    Ok((copies, runs))
}

/// Whether a part's group PDF and output page follow its copy's previous page.
fn next_output_page(copy: &Copy<'_>, printed: &Option<(String, u16)>) -> bool {
    let pages = copy.page_end - copy.page_start + 1;
    match (&copy.printed, printed) {
        (None, None) => true,
        (Some((code, first)), Some((at, page))) => code == at && first + pages == *page,
        _ => false,
    }
}

/// Each row's group PDF is the batch's, each group PDF has rows, and its output pages run from 1
/// with no gap.
fn check_groups(facts: &BatchRows<'_>) -> Result<(), Damage> {
    let mut pages: BTreeMap<&str, Vec<u16>> = BTreeMap::new();
    for (line, row) in facts.rows.iter().map(|entry| (&entry.0, &entry.1)) {
        let Some((code, page)) = &row.printed else {
            continue;
        };
        let known = (facts.head.outputs.iter()).any(|output| output.group.as_deref() == Some(code));
        if !known {
            let reason = format!("batch {} has no group PDF {code}", facts.batch);
            return Err(Damage::of(LABEL_PAGES_CSV, Some(*line), reason));
        }
        pages.entry(code).or_default().push(*page);
    }
    for output in &facts.head.outputs {
        let code = output.group.as_deref().unwrap_or_default();
        let mut held = pages.remove(code).unwrap_or_default();
        held.sort_unstable();
        let runs = held
            .iter()
            .enumerate()
            .all(|(at, page)| usize::from(*page) == at + 1);
        if held.is_empty() || !runs {
            let reason = format!(
                "the output_page numbers of {} do not run from 1 without a gap",
                output.file
            );
            return Err(Damage::of(LABEL_PAGES_CSV, None, reason));
        }
    }
    Ok(())
}

fn content_of(facts: &BatchRows<'_>, copy: &Copy<'_>) -> Result<OrderContent, Damage> {
    match copy.values.content_id {
        None => Ok(no_items()),
        Some(id) => facts.contents.get(&id).cloned().ok_or_else(|| {
            let reason = format!("content_id {id} is not in order-contents.csv");
            Damage::of(LABEL_PAGES_CSV, Some(copy.line), reason)
        }),
    }
}

fn left_out(
    facts: &BatchRows<'_>,
    printed: &[&Copy<'_>],
    copy: &Copy<'_>,
) -> Result<LeftOutCopy, Damage> {
    let damage = |reason: String| Damage::of(LABEL_PAGES_CSV, Some(copy.line), reason);
    let id = &copy.order_id;
    let reason = match reason_of(facts, copy.pdf, copy.page_start, &COPY_REASONS) {
        Some("repeat") => {
            let kept = (printed.iter())
                .find(|kept| kept.order_id == *id)
                .ok_or_else(|| {
                    damage(format!(
                        "order {id} is left out as a repeat, but no other copy of it is in an output PDF"
                    ))
                })?;
            LeftOutReason::Repeat {
                pdf: kept.pdf,
                page_start: kept.page_start,
            }
        }
        Some("saved_earlier") => {
            let batch = (facts.printed.get(id).into_iter().flatten())
                .find(|batch| **batch != facts.batch)
                .ok_or_else(|| {
                    damage(format!(
                        "order {id} is left out as already saved, but no other batch has it"
                    ))
                })?;
            LeftOutReason::SavedEarlier { batch: *batch }
        }
        Some(_) => LeftOutReason::RepeatNoneKept,
        None => {
            return Err(damage(format!(
                "order {id} is left out with no reason saved"
            )));
        }
    };
    let values = copy.values;
    Ok(LeftOutCopy {
        order_id: id.clone(),
        pdf: copy.pdf,
        page_start: copy.page_start,
        page_end: copy.page_end,
        reason,
        read: CopyRead {
            other_ids: copy.other_ids.clone(),
            tracking_id: values.tracking_id.clone(),
            courier: values.courier.clone(),
            shop: values.shop.clone(),
            content: content_of(facts, copy)?,
            total_quantity: values.total_quantity,
            ship_by_date: values.ship_by_date,
            area: values.area.clone(),
            weight: values.weight(),
        },
    })
}

/// The first of `reasons` among a page's problems.
fn reason_of<'a>(
    facts: &BatchRows<'a>,
    pdf: PdfId,
    page: u16,
    reasons: &[&str],
) -> Option<&'a str> {
    let problems = facts.problems.get(&(pdf.get(), page))?;
    (problems.iter())
        .map(|problem| problem.kind.as_str())
        .find(|kind| reasons.contains(kind))
}

fn page_reason(kind: &str) -> PageReason {
    match kind {
        "packing_list" => PageReason::PackingList,
        "not_a_label" => PageReason::NotALabel,
        "no_order_id" => PageReason::NoOrderId,
        _ => PageReason::OtherOrder,
    }
}

/// The batch's warnings, page by page, past each page's reason for being left out; then its
/// findings on no page: the verifier's are errors, but for the right pages in another order.
fn findings(facts: &BatchRows<'_>, copies: &[Copy<'_>], saved: &mut BatchSaved) {
    for (_, row) in facts.rows.iter().map(|entry| (&entry.0, &entry.1)) {
        let Some(problems) = facts.problems.get(&(row.pdf.get(), row.page)) else {
            continue;
        };
        let copy = (copies.iter()).find(|copy| {
            copy.pdf == row.pdf && (copy.page_start..=copy.page_end).contains(&row.page)
        });
        let reasons: &[&str] = match (copy, &row.printed) {
            (_, Some(_)) => &[],
            (Some(copy), None) if copy.page_start == row.page => &COPY_REASONS,
            (Some(_), None) => &[],
            (None, None) => &PAGE_REASONS,
        };
        let mut reason_taken = false;
        for problem in problems {
            if !reason_taken && reasons.contains(&problem.kind.as_str()) {
                reason_taken = true;
                continue;
            }
            let label = copy.map_or_else(
                || format!("input PDF {}, page {}", row.pdf, row.page),
                |copy| label_of(copy),
            );
            let place = Place {
                pdf: Some(row.pdf),
                page: Some(row.page),
                order_id: copy.map(|copy| copy.order_id.clone()),
            };
            let totals = copy.and_then(|copy| totals(facts, copy));
            saved.warnings.push(finding(problem, &label, place, totals));
        }
    }
    for problem in facts.on_batch {
        let label = match (&problem.group_code, problem.pdf_id) {
            (Some(code), _) => format!("Group PDF {code}"),
            (None, Some(pdf)) => (saved.inputs.iter())
                .find(|input| input.pdf == pdf)
                .map_or_else(
                    || format!("Input PDF {pdf}"),
                    |input| input.filename.clone(),
                ),
            (None, None) => format!("Batch {}", facts.batch),
        };
        let place = Place {
            pdf: problem.pdf_id,
            ..Place::default()
        };
        let found = finding(problem, &label, place, None);
        let kind = problem.kind.as_str();
        if VERIFIER_TYPES.contains(&kind) && kind != "other_order_of_pages" {
            saved.errors.push(found);
        } else {
            saved.warnings.push(found);
        }
    }
}

/// Where a finding is, as far as it is known.
#[derive(Default)]
struct Place {
    pdf: Option<PdfId>,
    page: Option<u16>,
    order_id: Option<OrderId>,
}

fn finding(
    problem: &Problem,
    label: &str,
    place: Place,
    totals: Option<(i64, i64)>,
) -> SavedFinding {
    let Place {
        pdf,
        page,
        order_id,
    } = place;
    let none = OrderId::new("");
    let named = Named {
        label,
        order_id: order_id.as_ref().unwrap_or(&none),
        page,
        totals,
    };
    SavedFinding {
        kind: FindingKind::new(problem.kind.clone()),
        text: finding_text(&problem.kind, &named),
        pdf,
        page,
        order_id,
        group: problem.group_code.clone(),
        answer: problem.answer.clone(),
    }
}

/// A copy as a finding names it: by its tracking ID, else its Order ID.
fn label_of(copy: &Copy<'_>) -> String {
    copy.values
        .tracking_id
        .as_ref()
        .map_or_else(|| copy.order_id.to_string(), ToString::to_string)
}

/// The printed total and the sum of the copy's items, for a total that differs.
fn totals(facts: &BatchRows<'_>, copy: &Copy<'_>) -> Option<(i64, i64)> {
    let printed = i64::from(copy.values.total_quantity?);
    let content = facts.contents.get(&copy.values.content_id?)?;
    let sum = content
        .items
        .iter()
        .map(|item| i64::from(item.quantity))
        .sum();
    Some((printed, sum))
}
