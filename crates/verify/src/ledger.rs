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
        .map_or_else(|| format!("input {pdf}"), |input| input.filename.clone())
}

pub(crate) fn check_ledger(batch: &Batch, findings: &mut Findings) {
    let mut covered: BTreeMap<(u8, u16), Vec<&str>> = BTreeMap::new();
    let copies = batch
        .orders
        .iter()
        .map(|o| (o.pdf, o.page_start, o.page_end, o.order_id.as_str()))
        .chain(
            batch
                .left_out
                .iter()
                .map(|l| (l.pdf, l.page_start, l.page_end, l.order_id.as_str())),
        )
        .chain(
            batch
                .left_out_pages
                .iter()
                .map(|l| (l.pdf, l.page_start, l.page_end, "none")),
        );
    for (pdf, start, end, order) in copies {
        if !batch.inputs.iter().any(|input| input.pdf == pdf) {
            let text = format!("order {order} names input {pdf}, which the batch did not read");
            findings.error(NO_INPUT, About::Input(pdf), text);
            continue;
        }
        for page in start..=end {
            covered.entry((pdf, page)).or_default().push(order);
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
                        "page {page} of {} is in no copy: it is neither written nor left out",
                        input.filename
                    ),
                ),
                Some([_]) => {}
                Some(orders) => findings.error(
                    DOUBLED,
                    about,
                    format!(
                        "page {page} of {} is in {} copies (orders {})",
                        input.filename,
                        orders.len(),
                        orders.join(", ")
                    ),
                ),
            }
        }
        let beyond = covered
            .keys()
            .filter(|(pdf, page)| *pdf == input.pdf && *page > input.page_count)
            .count();
        if beyond > 0 {
            let text = format!(
                "{} pages past the end of {} are in a copy",
                beyond, input.filename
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
        let newest = newest.map_or("none".to_string(), |n| format!("batch {n}"));
        let text = format!(
            "batch {batch} does not follow the date's batches: the newest live one is {newest}"
        );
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
                "the shop {shop} stands under {} accounts: {}",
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

pub(crate) fn check_orders(batch: &Batch, live: &BTreeMap<u8, Batch>, findings: &mut Findings) {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for order in &batch.orders {
        if !seen.insert(&order.order_id) {
            let text = format!("order {} is written twice", order.order_id);
            findings.error(ORDER_ID_TWICE, About::Batch, text);
        }
        for (number, other) in live {
            let same = |o: &Order| o.order_id == order.order_id && o.same_label(order);
            if other.orders.iter().any(same) {
                let text = format!(
                    "order {} is saved in batch {number} already",
                    order.order_id
                );
                findings.error(ORDER_ID_TWICE, About::Batch, text);
            }
        }
    }
    for left in &batch.left_out {
        let id = &left.order_id;
        let printed = batch.orders.iter().any(|order| &order.order_id == id);
        let text = match left.reason {
            Some(Reason::Repeat) if !printed => {
                format!("order {id} is left out as a repeat, but no copy of it is written")
            }
            Some(Reason::ChangedCopies) if printed => {
                format!("order {id} is left out whole, but a copy of it is written")
            }
            Some(Reason::SavedEarlier) => {
                let holds = |other: &Batch| other.orders.iter().any(|o| &o.order_id == id);
                if live.values().any(holds) {
                    continue;
                }
                format!("order {id} is left out as saved in another batch, which none holds")
            }
            None => format!("order {id} is left out with no reason noted"),
            Some(_) => continue,
        };
        let kind = if printed { DOUBLED } else { MISSING };
        findings.error(kind, About::Input(left.pdf), text);
    }
}
