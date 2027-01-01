//! V3, the ledger — every page of every input in exactly one written or left-out copy, or left out
//! as a page that could not be read as a label — and V4,
//! the orders: unique in the batch and in the date's other live batches, each left-out copy
//! naming what it was left out for, no shop under two accounts; and the batch's number.

use std::collections::{BTreeMap, BTreeSet};

use crate::record::{Batch, Order, Reason};
use crate::{About, Account, DOUBLED, Findings, MISSING, NO_ACCOUNT, NO_INPUT, ORDER_ID_TWICE};

/// The input's file name in a message, by its `PdfID`.
pub(crate) fn input_name(batch: &Batch, pdf: u8) -> String {
    batch
        .inputs
        .iter()
        .find(|input| input.pdf == pdf)
        .map_or_else(
            || format!("input PDF {pdf}"),
            |input| input.filename.clone(),
        )
}

pub(crate) fn check_ledger(batch: &Batch, findings: &mut Findings) {
    let mut covered: BTreeMap<(u8, u16), Vec<&str>> = BTreeMap::new();
    let copies = batch
        .orders
        .iter()
        .map(|o| (o.pdf, o.page_start, o.page_end, Some(o.order_id.as_str())))
        .chain(
            batch
                .left_out
                .iter()
                .map(|l| (l.pdf, l.page_start, l.page_end, Some(l.order_id.as_str()))),
        )
        .chain(
            batch
                .left_out_pages
                .iter()
                .map(|l| (l.pdf, l.page_start, l.page_end, None)),
        );
    for (pdf, start, end, order) in copies {
        if !batch.inputs.iter().any(|input| input.pdf == pdf) {
            let what = order.map_or("a page left out".to_string(), |id| format!("order {id}"));
            let text = format!("{what} is from input PDF {pdf}, which is not in this batch");
            findings.error(NO_INPUT, About::Input(pdf), text);
            continue;
        }
        for page in start..=end {
            covered
                .entry((pdf, page))
                .or_default()
                .push(order.unwrap_or("none"));
        }
    }
    for input in &batch.inputs {
        let about = About::Input(input.pdf);
        for page in 1..=input.page_count {
            match covered.get(&(input.pdf, page)).map(Vec::as_slice) {
                None | Some([]) => findings.error(
                    MISSING,
                    about,
                    format!(
                        "page {page} of {} is in no output PDF, and was not left out",
                        input.filename
                    ),
                ),
                Some([_]) => {}
                Some(orders) => findings.error(
                    DOUBLED,
                    about,
                    format!(
                        "page {page} of {} belongs to {} orders: {}",
                        input.filename,
                        orders.len(),
                        orders.join(", ")
                    ),
                ),
            }
        }
        let beyond = covered
            .keys()
            .any(|(pdf, page)| *pdf == input.pdf && *page > input.page_count);
        if beyond {
            let last = input.page_count;
            let text = format!(
                "{} ends at page {last}, but this batch uses pages after page {last}",
                input.filename
            );
            findings.error(NO_INPUT, about, text);
        }
    }
}

/// A new batch is the one after the date's newest live batch (1 on a new date); an amend redoes the
/// newest. A number below the newest is one taken twice; one past the next leaves a gap.
pub(crate) fn check_number(batch: u8, newest: Option<u8>, findings: &mut Findings) {
    let next = newest.map_or(Some(1), |newest| newest.checked_add(1));
    if Some(batch) != newest && Some(batch) != next {
        let kind = if newest.is_some_and(|newest| batch < newest) {
            DOUBLED
        } else {
            MISSING
        };
        let newest = newest.map_or("this date has no batch".to_string(), |n| {
            format!("the newest batch of this date is batch {n}")
        });
        let text = format!("batch {batch} is not the next batch: {newest}");
        findings.error(kind, About::Batch, text);
    }
}

/// No shop (spaces and case ignored) stands under two accounts of `config.toml`.
pub(crate) fn check_accounts(accounts: &[Account], findings: &mut Findings) {
    let mut shops: BTreeMap<String, (&str, BTreeSet<&str>)> = BTreeMap::new();
    for account in accounts {
        for shop in &account.shops {
            let entry = shops.entry(squash(shop)).or_insert((shop, BTreeSet::new()));
            entry.1.insert(&account.name);
        }
    }
    for (shop, accounts) in shops.values() {
        if accounts.len() > 1 {
            let names: Vec<&str> = accounts.iter().copied().collect();
            let text = format!(
                "the shop {shop} is in {} accounts: {}",
                names.len(),
                names.join(", ")
            );
            findings.error(DOUBLED, About::Batch, text);
        }
    }
}

/// The account that lists `shop` in `accounts`; [`NO_ACCOUNT`] when none does or there is no shop.
pub(crate) fn account_of<'a>(shop: Option<&str>, accounts: &'a [Account]) -> &'a str {
    shop.and_then(|shop| {
        accounts.iter().find(|account| {
            account
                .shops
                .iter()
                .any(|listed| squash(listed) == squash(shop))
        })
    })
    .map_or(NO_ACCOUNT, |account| account.name.as_str())
}

/// A shop name with spaces and upper and lower case taken out.
fn squash(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

/// The Order ID that `saved`, of another batch, and `order` must not both print: that of the same
/// label printed again, or one on two labels of different main orders. An order whose label changed
/// may be saved again.
fn saved_twice<'a>(saved: &Order, order: &'a Order) -> Option<&'a String> {
    if saved.order_id == order.order_id {
        return saved.same_label(order).then_some(&order.order_id);
    }
    order
        .order_ids()
        .find(|id| saved.order_ids().any(|other| other == *id))
}

pub(crate) fn check_orders(batch: &Batch, live: &BTreeMap<u8, Batch>, findings: &mut Findings) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for order in &batch.orders {
        for id in order.order_ids() {
            if !seen.insert(id) {
                let text = format!("order {id} is in the output PDFs twice");
                findings.error(ORDER_ID_TWICE, About::Batch, text);
            }
        }
        for (number, other) in live {
            if let Some(id) = other.orders.iter().find_map(|o| saved_twice(o, order)) {
                let text = format!("order {id} is saved in batch {number} already");
                findings.error(ORDER_ID_TWICE, About::Batch, text);
            }
        }
    }
    for left in &batch.left_out {
        let id = &left.order_id;
        let printed = batch.orders.iter().any(|order| &order.order_id == id);
        let text = match left.reason {
            Some(Reason::Repeat) if !printed => {
                format!(
                    "order {id} is left out as a repeat, but no other copy of it is in an output PDF"
                )
            }
            Some(Reason::ChangedCopies) if printed => {
                format!("order {id} is left out, but it is in an output PDF")
            }
            Some(Reason::SavedEarlier) => {
                let holds = |other: &Batch| other.orders.iter().any(|o| &o.order_id == id);
                if live.values().any(holds) {
                    continue;
                }
                format!("order {id} is left out as already saved, but no other batch has it")
            }
            None => format!("order {id} is left out with no reason saved"),
            Some(_) => continue,
        };
        let kind = if printed { DOUBLED } else { MISSING };
        findings.error(kind, About::Input(left.pdf), text);
    }
}
