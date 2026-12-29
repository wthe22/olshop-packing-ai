//! What a read found, for the owner to check the chosen files on the Plan screen before saving
//! (03-plan.md): the batch's shops, and each input PDF with its pages, its orders and their
//! shops.

use std::collections::BTreeSet;

use packing_batch::Draft;
use packing_engine::copies::Copy;
use packing_engine::ids::OrderId;
use serde::Serialize;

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

/// The shop its order keeps; none when its label names none.
fn shop(copy: &Copy) -> Option<&str> {
    copy.saved_shop()
}

/// The shops of the batch's orders (those it saves), by name; none, last, when a label names no shop.
pub(super) fn batch_shops(draft: &Draft) -> Vec<Option<String>> {
    let kept = draft.orders.kept.iter();
    let named: BTreeSet<Option<&str>> = kept.map(|&copy| shop(&draft.copies[copy])).collect();
    let mut shops: Vec<Option<String>> = named
        .into_iter()
        .map(|one| one.map(str::to_string))
        .collect();
    shops.sort_by_key(Option::is_none);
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
