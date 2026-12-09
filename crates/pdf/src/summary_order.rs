//! The order the Summary screen shows the picks and the order contents in, which its PDF follows
//! (ui/summary.md). An order content keeps its number whatever the order; rows that compare the same
//! stay in printing order.

use std::cmp::Ordering;

use serde::Deserialize;

use crate::summary_view::{ContentRow, Part, Pick, SummaryView};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    #[default]
    Ascending,
    Descending,
}

/// What the picks are sorted by: the units to take, or the item's name and then its variation
/// (the PDF's own order).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PickKey {
    Units,
    #[default]
    Item,
}

/// What the order contents are sorted by: their number (printing order), their items, or their
/// orders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentKey {
    #[default]
    Number,
    Items,
    Orders,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Sort<K> {
    pub key: K,
    pub direction: Direction,
}

/// The default is the PDF's own order: the picks by item, the contents by number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct SummaryOrder {
    pub picks: Sort<PickKey>,
    pub contents: Sort<ContentKey>,
}

impl SummaryView {
    /// The view with its picks and every part's order contents in `order`.
    pub fn sorted(mut self, order: SummaryOrder) -> SummaryView {
        for part in &mut self.parts {
            match part {
                Part::Picks { rows, .. } => sort(rows, order.picks.direction, |a, b| {
                    pick_cmp(order.picks.key, a, b)
                }),
                Part::Contents { rows, .. } => sort(rows, order.contents.direction, |a, b| {
                    content_cmp(order.contents.key, a, b)
                }),
                Part::Facts(_)
                | Part::Counts(_)
                | Part::Rule { .. }
                | Part::Days { .. }
                | Part::Inputs { .. } => {}
            }
        }
        self
    }
}

/// Each row with its place in printing order.
type Placed<'r, T> = (usize, &'r T);

fn pick_cmp(key: PickKey, (_, a): Placed<'_, Pick>, (_, b): Placed<'_, Pick>) -> Ordering {
    match key {
        PickKey::Units => a.units.cmp(&b.units),
        PickKey::Item => {
            let lower = |pick: &Pick| (pick.name.to_lowercase(), pick.variant.to_lowercase());
            lower(a).cmp(&lower(b))
        }
    }
}

fn content_cmp(
    key: ContentKey,
    (i, a): Placed<'_, ContentRow>,
    (j, b): Placed<'_, ContentRow>,
) -> Ordering {
    match key {
        ContentKey::Number => i.cmp(&j),
        ContentKey::Items => {
            let lower = |row: &ContentRow| -> Vec<String> {
                row.items
                    .iter()
                    .map(|item| item.text().to_lowercase())
                    .collect()
            };
            lower(a).cmp(&lower(b))
        }
        ContentKey::Orders => a.orders.cmp(&b.orders),
    }
}

/// Sort `rows` by `cmp` in `direction`; rows it finds the same keep their printing order.
fn sort<T>(
    rows: &mut Vec<T>,
    direction: Direction,
    cmp: impl Fn(Placed<'_, T>, Placed<'_, T>) -> Ordering,
) {
    let mut placed: Vec<(usize, T)> = rows.drain(..).enumerate().collect();
    placed.sort_by(|(i, a), (j, b)| {
        let by_key = cmp((*i, a), (*j, b));
        match direction {
            Direction::Ascending => by_key,
            Direction::Descending => by_key.reverse(),
        }
        .then(i.cmp(j))
    });
    rows.extend(placed.into_iter().map(|(_, row)| row));
}

#[cfg(test)]
mod tests;
