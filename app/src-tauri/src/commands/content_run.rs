//! An order content of a group PDF as the window lists it, in printing order: on the Sort screen
//! under a group, on the Day screen under a group PDF. The TypeScript interface in
//! `app/src/lib/api/summary.ts` mirrors it by hand.

use packing_engine::names::NameSeparators;
use packing_engine::record::OrderContent;
use packing_pdf::summary_view::ItemLine;
use serde::Serialize;

/// One order content and how many orders in a row carry it.
#[derive(Debug, PartialEq, Serialize)]
pub struct ContentRun {
    /// Empty for orders with no packing list.
    items: Vec<ItemLine>,
    orders: usize,
}

impl ContentRun {
    pub(crate) fn new(content: &OrderContent, orders: usize, separators: &NameSeparators) -> Self {
        Self {
            items: ItemLine::all(content, separators),
            orders,
        }
    }
}
