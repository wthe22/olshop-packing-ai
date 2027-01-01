//! A batch as its date's files will hold it, from what the read and the plan decided: its
//! inputs, the plan as used, the distinct contents, the orders in printing order, the copies and
//! pages left out and the read's findings. The outputs come from whoever wrote them.

use crate::copies::{Copy, CourierProblem, LeftOutPage, PageLeftOut};
use crate::ids::{BatchId, OrderId};
use crate::record::{
    BatchSaved, CopyRead, Finding, FindingKind, InputPdf, LeftOutCopy, LeftOutPages, LeftOutReason,
    Named, OrderContent, OutputFile, PageReason, SavedFinding, SavedOrder, finding_text,
};
use crate::repeats::{LeftOutBecause, Orders, SavedCopy};
use crate::sorting::{Plan, SortedBatch, content_of, plan_snapshot};

/// What a batch's record is built from.
pub struct BatchFacts<'a> {
    pub batch: BatchId,
    /// In reading order: a copy's `input` is its index here.
    pub inputs: &'a [InputPdf],
    pub rule_name: &'a str,
    pub plan: &'a Plan,
    pub copies: &'a [Copy],
    /// The pages in no copy, in reading order.
    pub left_out_pages: &'a [LeftOutPage],
    pub orders: &'a Orders,
    pub sorted: &'a SortedBatch,
    /// The group PDFs in group order, then the summary PDF.
    pub outputs: Vec<OutputFile>,
}

pub fn batch_saved(facts: BatchFacts<'_>) -> BatchSaved {
    let mut contents: Vec<OrderContent> = Vec::new();
    let mut orders = Vec::new();
    for (group, at) in facts.sorted.printing_order() {
        let copy = &facts.copies[at];
        let content = content_of(copy);
        let index = match contents.iter().position(|known| *known == content) {
            Some(index) => index,
            None => {
                contents.push(content);
                contents.len() - 1
            }
        };
        let shop = copy.saved_shop().map(str::to_string);
        orders.push(SavedOrder {
            order_id: copy.order_id.clone(),
            other_ids: copy.other_ids.clone(),
            tracking_id: copy.tracking_id.clone(),
            courier: copy.courier.clone(),
            shop,
            content: index as u16,
            total_quantity: copy
                .total_quantity
                .map(|n| u16::try_from(n).unwrap_or(u16::MAX)),
            ship_by_date: copy.ship_by_date,
            area: copy.area.clone(),
            weight: copy.weight,
            pdf: facts.inputs[copy.input].pdf,
            page_start: copy.page_start,
            page_end: copy.page_end,
            group: facts.sorted.groups[group].code.clone(),
        });
    }
    let left_out = facts
        .orders
        .left_out
        .iter()
        .map(|left| {
            let copy = &facts.copies[left.copy];
            let reason = match left.because {
                LeftOutBecause::Repeat { kept: Some(kept) } => LeftOutReason::Repeat {
                    pdf: facts.inputs[facts.copies[kept].input].pdf,
                    page_start: facts.copies[kept].page_start,
                },
                LeftOutBecause::Repeat { kept: None } => LeftOutReason::RepeatNoneKept,
                LeftOutBecause::SavedEarlier { batch } => LeftOutReason::SavedEarlier { batch },
            };
            LeftOutCopy {
                order_id: copy.order_id.clone(),
                pdf: facts.inputs[copy.input].pdf,
                page_start: copy.page_start,
                page_end: copy.page_end,
                reason,
                read: copy_read(copy),
            }
        })
        .collect();
    BatchSaved {
        batch: facts.batch,
        inputs: facts.inputs.to_vec(),
        sort_rule: plan_snapshot(facts.rule_name, facts.plan),
        contents,
        orders,
        left_out,
        left_out_pages: page_runs(facts.left_out_pages, facts.inputs),
        outputs: facts.outputs,
        warnings: read_findings(facts.copies, &facts.orders.kept, facts.inputs)
            .iter()
            .map(SavedFinding::from)
            .collect(),
        errors: Vec::new(),
    }
}

/// What a copy left out read as.
fn copy_read(copy: &Copy) -> CopyRead {
    CopyRead {
        other_ids: copy.other_ids.clone(),
        tracking_id: copy.tracking_id.clone(),
        courier: copy.courier.clone(),
        shop: copy.saved_shop().map(str::to_string),
        content: content_of(copy),
        total_quantity: copy
            .total_quantity
            .map(|n| u16::try_from(n).unwrap_or(u16::MAX)),
        ship_by_date: copy.ship_by_date,
        area: copy.area.clone(),
        weight: copy.weight,
    }
}

/// The pages in no copy as runs of one input and one reason, in reading order.
fn page_runs(pages: &[LeftOutPage], inputs: &[InputPdf]) -> Vec<LeftOutPages> {
    let mut runs: Vec<LeftOutPages> = Vec::new();
    for left in pages {
        let pdf = inputs[left.at.input].pdf;
        let reason = page_reason(&left.reason);
        match runs.last_mut() {
            Some(run)
                if run.pdf == pdf && run.reason == reason && run.page_end + 1 == left.at.page =>
            {
                run.page_end = left.at.page;
            }
            _ => runs.push(LeftOutPages {
                pdf,
                page_start: left.at.page,
                page_end: left.at.page,
                reason,
            }),
        }
    }
    runs
}

pub fn page_reason(reason: &PageLeftOut) -> PageReason {
    match reason {
        PageLeftOut::PackingList => PageReason::PackingList,
        PageLeftOut::NotLabel => PageReason::NotALabel,
        PageLeftOut::NoOrderId => PageReason::NoOrderId,
        PageLeftOut::OtherOrder { .. } => PageReason::OtherOrder,
    }
}

/// The read's warnings of the orders kept, one per order and kind, in reading order: a printed
/// total that differs from the lines, a logo the rules do not know or a courier not named, no
/// tracking ID (an instant-service label prints none and is not warned), no packing slip, a split
/// label, a value the owner gave, and a ship-by date or area not read; then each page kept with an
/// order that shows no label.
pub fn read_findings(copies: &[Copy], kept: &[usize], inputs: &[InputPdf]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for &at in kept {
        let copy = &copies[at];
        let label = copy
            .tracking_id
            .as_ref()
            .map_or_else(|| copy.order_id.to_string(), ToString::to_string);
        let mut finding = |(kind, answer): (&str, Option<String>), page: u16| {
            let named = Named {
                label: &label,
                order_id: &copy.order_id,
                page: Some(page),
                totals: copy.total_differs(),
            };
            findings.push(Finding {
                kind: FindingKind::new(kind),
                pdf: Some(inputs[copy.input].pdf),
                page: Some(page),
                order_id: Some(copy.order_id.clone()),
                answer,
                text: finding_text(kind, &named),
            });
        };
        for found in kinds_of(copy) {
            finding(found, copy.page_start);
        }
        for &page in &copy.unknown_pages {
            finding(("unknown_page", None), page);
        }
    }
    findings
}

/// The kinds of problem and warning an order's label gives, each with the owner's answer: the
/// value typed or picked. The weight is not warned: an instant label prints none. Every label
/// prints a ship-by date, so none read means its rule did not fit.
fn kinds_of(copy: &Copy) -> Vec<(&'static str, Option<String>)> {
    let given = copy.given;
    let answer = |typed: bool, value: Option<String>| if typed { value } else { None };
    let mut found = Vec::new();
    if copy.total_differs().is_some() {
        found.push(("qty_total_differs", None));
    }
    if let Some(problem) = copy.courier_problem(&[]) {
        let picked = answer(
            given.courier,
            copy.courier.as_ref().map(ToString::to_string),
        );
        found.push(match problem {
            CourierProblem::UnknownLogo => ("unknown_logo", None),
            CourierProblem::Unknown => ("unknown_courier", picked),
            CourierProblem::Conflict => ("courier_conflict", picked),
        });
    }
    if copy.tracking_id.is_none() || given.tracking_id {
        let tracking_id = copy.tracking_id.as_ref().map(ToString::to_string);
        found.push(("no_tracking_id", answer(given.tracking_id, tracking_id)));
    }
    if given.order_id {
        found.push(("no_order_id", Some(copy.order_id.to_string())));
    }
    let plain = [
        ("no_packing_slip", copy.slip_missing),
        ("slip_next_page", copy.split),
        ("no_area", copy.area.is_empty()),
        ("no_ship_by", copy.ship_by_date.is_none()),
    ];
    found.extend(
        plain
            .into_iter()
            .filter(|(_, is)| *is)
            .map(|(kind, _)| (kind, None)),
    );
    found
}

/// The orders a date's live batches saved, for the already-saved guard; an order two batches
/// hold, as the newer saved it.
pub fn saved_orders<'a>(
    batches: impl IntoIterator<Item = &'a BatchSaved>,
) -> std::collections::BTreeMap<OrderId, SavedCopy> {
    batches
        .into_iter()
        .flat_map(|saved| {
            saved
                .orders
                .iter()
                .map(move |order| (order.order_id.clone(), SavedCopy::of(saved.batch, order)))
        })
        .collect()
}
