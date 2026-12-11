//! Orders a reprint holds stay in their batch: a reprint is made again from its orders' input PDFs,
//! which an undo takes away. So an undo, or an amend that leaves such an order out, is refused,
//! naming the reprint. A reprint is made on its orders' date or later.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use packing_engine::ids::OrderId;
use packing_store::{DAY_TOML, Day, StoreError, dates, read_day_head};

use crate::BatchError;

/// Refuse when a reprint of `day`'s date or a later one holds one of `orders`.
pub(crate) fn refuse_reprinted(
    data_dir: &Path,
    day: &Day,
    orders: &BTreeSet<OrderId>,
) -> Result<(), BatchError> {
    if orders.is_empty() {
        return Ok(());
    }
    for date in dates(data_dir)?
        .into_iter()
        .filter(|&date| date >= day.date)
    {
        let later;
        let reprints = match date == day.date {
            true => &day.reprints,
            false => {
                let path = data_dir.join(date.to_string()).join(DAY_TOML);
                let text = match fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(StoreError::Io { path, error }.into()),
                };
                later = read_day_head(date, &text).map_err(StoreError::Damaged)?.0;
                &later.reprints
            }
        };
        let holding = reprints
            .iter()
            .find(|reprint| reprint.order_ids.iter().any(|id| orders.contains(id)));
        if let Some(reprint) = holding {
            return Err(BatchError::Reprinted {
                number: reprint.number,
                date,
            });
        }
    }
    Ok(())
}
