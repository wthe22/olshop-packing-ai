//! The day summary (day-summary.md): the open date of every account or of one on A4, from its live
//! batches (an account's day summary: its orders, and the batches that hold one) —
//! each batch as its Day card shows it, its groups with their labels and order contents; the
//! couriers' counts; each batch's inputs with its ledger; then from a new page the pick pages of
//! the whole day, and from another the day's order contents with their labels, most labels first.
//! Drawn in the summary PDF's layout. A view of the date's files: nothing reads it back, so its counts
//! read singular where they should.

pub(crate) mod content;

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};

use jiff::civil::Date;
use packing_engine::accounts::Account;
use packing_engine::ids::{OrderId, PdfId};
use packing_engine::names::Names;
use packing_engine::record::{BatchSaved, SavedOrder, of_account};

use crate::summary_view::{PICKS_HEADING, Part, SummaryView};

/// One live batch of the date.
pub struct DayBatch<'a> {
    pub record: &'a BatchSaved,
    /// `hh:mm` of its newest save.
    pub time: String,
}

pub struct DayFacts<'a> {
    pub date: Date,
    /// Newest first, as on the Day screen.
    pub batches: Vec<DayBatch<'a>>,
    /// What the couriers and the items are called.
    pub names: Names<'a>,
    /// The account whose day summary this is; none: all accounts.
    pub account: Option<&'a str>,
    /// The accounts of `config.toml`, which give each order its account by its shop.
    pub accounts: &'a [Account],
    /// The shops of each input of the date, as `day.toml` keeps them.
    pub input_shops: &'a BTreeMap<PdfId, Vec<String>>,
}

/// The day summary as its parts: each batch, the accounts, couriers and inputs; the day's picks;
/// the day's order contents.
pub fn day_summary_view(facts: &DayFacts<'_>) -> SummaryView {
    let mine: Vec<BatchSaved> = match facts.account {
        Some(account) => facts
            .batches
            .iter()
            .map(|batch| of_account(batch.record, account, facts.accounts))
            .collect(),
        None => Vec::new(),
    };
    let account_facts;
    let shown = match facts.account {
        None => facts,
        Some(account) => {
            account_facts = DayFacts {
                batches: facts
                    .batches
                    .iter()
                    .zip(&mine)
                    .filter(|(_, mine)| !mine.orders.is_empty())
                    .map(|(batch, mine)| DayBatch {
                        record: mine,
                        time: batch.time.clone(),
                    })
                    .collect(),
                account: Some(account),
                ..*facts
            };
            &account_facts
        }
    };
    let once: Vec<Cow<'_, BatchSaved>> = (counted_once(&facts.batches).into_iter())
        .map(|record| match facts.account {
            Some(account) => Cow::Owned(of_account(&record, account, facts.accounts)),
            None => record,
        })
        .collect();
    let contents = content::contents_part(content::order_contents(shown, &once));
    SummaryView {
        title: format!(
            "Day summary · {} · {}",
            facts.account.unwrap_or("All accounts"),
            facts.date
        ),
        counts: content::header_counts(shown, &once),
        totals: content::totals(shown, &once),
        parts: content::parts(shown, facts, &once)
            .into_iter()
            .chain(Part::picks(PICKS_HEADING, content::picks(shown, &once)))
            .chain(contents)
            .collect(),
        shares: false,
    }
}

/// The batches' records for the day's own counts: an order a newer batch saved again counts there
/// alone, and a label every order of which did is not counted.
fn counted_once<'a>(newest_first: &[DayBatch<'a>]) -> Vec<Cow<'a, BatchSaved>> {
    let mut seen: HashSet<OrderId> = HashSet::new();
    (newest_first.iter())
        .map(|batch| {
            let record = batch.record;
            let ids = || record.orders.iter().flat_map(SavedOrder::order_ids);
            let shown = match ids().any(|id| seen.contains(&id)) {
                false => Cow::Borrowed(record),
                true => {
                    let mut left = record.clone();
                    left.orders.retain_mut(|order| keep_unseen(order, &seen));
                    Cow::Owned(left)
                }
            };
            seen.extend(ids());
            shown
        })
        .collect()
}

/// Leave the label the orders not in `seen`; whether it has any.
fn keep_unseen(order: &mut SavedOrder, seen: &HashSet<OrderId>) -> bool {
    let mut ids = order
        .order_ids()
        .into_iter()
        .filter(|id| !seen.contains(id));
    let Some(first) = ids.next() else {
        return false;
    };
    order.order_id = first;
    order.other_ids.ids = ids.collect();
    true
}

#[cfg(test)]
mod tests;
