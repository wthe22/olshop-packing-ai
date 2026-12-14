//! What a read found, for the owner to check the chosen files on the Plan screen before saving
//! (plan.md): the batch's orders by shop, and each input PDF with its pages, its orders and their
//! shops.

use std::collections::{BTreeMap, BTreeSet};

use packing_batch::Draft;
use packing_engine::copies::Copy;
use packing_engine::ids::OrderId;
use serde::Serialize;

/// A shop of the batch and its orders; `shop` none for the orders whose label names no shop.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ShopOrdersView {
    shop: Option<String>,
    orders: usize,
}

/// One input PDF as read, in reading order: the path it was chosen from (a repeat's file number
/// counts in this list), its name and pages, the orders it holds a label of, and their shops.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InputView {
    path: String,
    name: String,
    pages: u16,
    orders: usize,
    shops: Vec<String>,
}

/// The shop a copy's account names; none when its label names none.
fn shop(copy: &Copy) -> Option<&str> {
    copy.account
        .as_ref()
        .and_then(|account| account.shop.as_deref())
        .filter(|shop| !shop.is_empty())
}

/// The batch's orders (those it saves, one copy each) by shop, the most first, then by name; the
/// orders with no shop last.
pub(super) fn shop_orders(draft: &Draft) -> Vec<ShopOrdersView> {
    let mut counts: BTreeMap<Option<&str>, usize> = BTreeMap::new();
    for &copy in &draft.orders.kept {
        *counts.entry(shop(&draft.copies[copy])).or_default() += 1;
    }
    let mut shops: Vec<ShopOrdersView> = counts
        .into_iter()
        .map(|(shop, orders)| ShopOrdersView {
            shop: shop.map(str::to_string),
            orders,
        })
        .collect();
    shops.sort_by(|a, b| (a.shop.is_none(), b.orders).cmp(&(b.shop.is_none(), a.orders)));
    shops
}

/// Each input PDF with the orders it holds a label of (saved earlier or a repeat's copy left out
/// included) and their shops, each name once, sorted.
pub(super) fn inputs(draft: &Draft) -> Vec<InputView> {
    draft
        .files
        .iter()
        .enumerate()
        .map(|(input, file)| {
            let copies: Vec<&Copy> = draft.copies.iter().filter(|c| c.input == input).collect();
            let orders: BTreeSet<&OrderId> = copies.iter().map(|copy| &copy.order_id).collect();
            let shops: BTreeSet<&str> = copies.iter().filter_map(|copy| shop(copy)).collect();
            InputView {
                path: file.path.display().to_string(),
                name: file.filename.clone(),
                pages: file.page_count,
                orders: orders.len(),
                shops: shops.into_iter().map(str::to_string).collect(),
            }
        })
        .collect()
}
