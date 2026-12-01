//! Search and Reprint (search.md, reprint.md): saved orders of every date found by a
//! filter on the search index, each with where it came from and the reprints that printed it again;
//! one PDF of the chosen orders' pages written into today's date; and a reprint's orders as Search
//! shows them.

use std::collections::BTreeSet;
use std::fs;
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use jiff::civil::Date;
use packing_batch::{ReprintOutcome, ReprintRequest, reprint as write_reprint};
use packing_engine::accounts::Account;
use packing_engine::ids::{BatchId, OrderId};
use packing_engine::record::Weight;
use packing_engine::rules::parse_filter;
use packing_engine::workflows::{Courier, courier_name};
use packing_store::{IndexedOrder, SearchIndex};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::commands::day::date_of;
use crate::index::Progress;
use crate::settings;
use crate::{ARCHIVED, AppState, today};

/// The event that tells how many of the dates searched are done.
const SEARCH_PROGRESS: &str = "search-progress";
/// What a search stopped by **Cancel**, or by a newer search, returns; the window drops it.
pub(crate) const STOPPED: &str = "The search was stopped.";

/// The dates a search covers, both ends included, as `2026-10-07`.
#[derive(Deserialize)]
pub struct DateRange {
    pub(crate) from: String,
    pub(crate) to: String,
}

impl DateRange {
    fn dates(&self) -> Result<RangeInclusive<Date>, String> {
        let (from, to) = (date_of(&self.from)?, date_of(&self.to)?);
        if from > to {
            return Err(format!(
                "The dates run backwards: {} is after {}.",
                self.from, self.to
            ));
        }
        Ok(from..=to)
    }
}

#[derive(Serialize)]
pub struct SearchView {
    /// The search index is still being built, this far: no rows yet. None once it is built.
    loading: Option<Progress>,
    orders: usize,
    batches: usize,
    rows: Vec<OrderRow>,
}

#[derive(Serialize)]
pub struct OrderRow {
    day: String,
    order_id: String,
    account: String,
    /// The listed shop its label shows; none when the label printed no sender.
    shop: Option<String>,
    tracking_id: Option<String>,
    /// The courier's name; none when no courier was named.
    courier: Option<String>,
    items: Vec<ItemView>,
    /// The date the slip says to ship by, `2026-10-08`.
    ship_by: Option<String>,
    /// The `Qty Total` the slip prints; none on the Shopee-style slip.
    total_quantity: Option<u16>,
    area: AreaView,
    weight: Weight,
    batch: BatchId,
    /// `<batch>-<code>`.
    group: String,
    /// The group's name in the batch's sort rule, `Sepatu`.
    group_name: String,
    /// The group PDF's file name, for *Open*.
    file: String,
    /// The pages the order fills in that group PDF, counted from 1.
    first_page: u16,
    last_page: u16,
    /// The batch's last save, `09:12`.
    batch_time: String,
    /// The input PDF it was read from, by the name it had when it was chosen, its short hash, and its
    /// pages there.
    input: String,
    input_hash: String,
    input_first_page: u16,
    input_last_page: u16,
    /// The reprints that printed it again, oldest first.
    reprints: Vec<ReprintMarkView>,
    /// Its date is archived: it is not reprinted and its group PDF is not opened.
    archived: bool,
}

#[derive(Serialize)]
pub struct ReprintMarkView {
    /// The date the reprint was made on.
    day: String,
    number: u8,
}

#[derive(Serialize)]
pub struct ItemView {
    name: String,
    /// Empty for none.
    variant: String,
    quantity: u16,
    sku: Option<String>,
}

/// The receiver's province, city and district as the label prints them; none where it prints none.
#[derive(Serialize)]
pub struct AreaView {
    province: Option<String>,
    city: Option<String>,
    district: Option<String>,
}

/// The saved orders `filter` matches on the dates of `range`; none searches every date. One date at a
/// time: `searched` is told after each, and the search ends with an error once `stop` is set.
pub(crate) fn search(
    state: &AppState,
    filter: &str,
    range: Option<&DateRange>,
    stop: &AtomicBool,
    mut searched: impl FnMut(Progress),
) -> Result<SearchView, String> {
    let filter = parse_filter(filter).map_err(|error| error.to_string())?;
    let (_, workflows) = settings::workflows(state.program())?;
    let (couriers, accounts) = (&workflows.couriers, &workflows.accounts);
    let dates = match range {
        Some(range) => range.dates()?,
        None => Date::MIN..=Date::MAX,
    };
    let data_dir = data_dir(state)?;
    let rows = state.index().with(|index| {
        let archived = index.archived_dates(&data_dir);
        let wanted: Vec<Date> = index.counts().range(dates).map(|(date, _)| *date).collect();
        let mut rows = Vec::new();
        for (done, date) in wanted.iter().enumerate() {
            if stop.load(Ordering::Relaxed) {
                return Err(STOPPED.to_string());
            }
            rows.extend(
                index
                    .search(&filter, *date..=*date, couriers, accounts)
                    .into_iter()
                    .map(|order| {
                        let archived = archived.contains(&order.date);
                        row(index, order, couriers, accounts, archived)
                    }),
            );
            searched(Progress {
                done: done + 1,
                all: wanted.len(),
            });
        }
        Ok(rows)
    })?;
    let Some(rows) = rows else {
        return Ok(SearchView {
            loading: Some(state.index().building().unwrap_or_default()),
            orders: 0,
            batches: 0,
            rows: Vec::new(),
        });
    };
    let rows = rows?;
    let batches: BTreeSet<(&str, BatchId)> = rows
        .iter()
        .map(|row| (row.day.as_str(), row.batch))
        .collect();
    Ok(SearchView {
        loading: None,
        orders: rows.len(),
        batches: batches.len(),
        rows,
    })
}

fn data_dir(state: &AppState) -> Result<std::path::PathBuf, String> {
    state.with_data(|data| Ok(data.dir.clone()))
}

fn row(
    index: &SearchIndex,
    order: &IndexedOrder,
    couriers: &[Courier],
    accounts: &[Account],
    archived: bool,
) -> OrderRow {
    let saved = &order.order;
    OrderRow {
        day: order.date.to_string(),
        order_id: saved.order_id.to_string(),
        account: order.account(accounts).to_string(),
        shop: saved.shop.clone(),
        tracking_id: saved.tracking_id.as_ref().map(ToString::to_string),
        courier: saved
            .courier
            .as_ref()
            .map(|code| courier_name(couriers, code.as_str()).to_string()),
        items: order
            .items
            .iter()
            .map(|item| ItemView {
                name: item.name.clone(),
                variant: item.variant.clone(),
                quantity: item.quantity,
                sku: item.sku.clone(),
            })
            .collect(),
        ship_by: saved.ship_by_date.map(|date| date.to_string()),
        total_quantity: saved.total_quantity,
        area: AreaView {
            province: saved.area.province.clone(),
            city: saved.area.city.clone(),
            district: saved.area.district.clone(),
        },
        weight: saved.weight,
        batch: order.batch,
        group: format!("{}-{}", order.batch, saved.group),
        group_name: order.group_name.clone(),
        file: order.file.clone(),
        first_page: *order.file_pages.start(),
        last_page: *order.file_pages.end(),
        batch_time: order.batch_time.zoned().strftime("%H:%M").to_string(),
        input: order.input.clone(),
        input_hash: order.input_hash.clone(),
        input_first_page: saved.page_start,
        input_last_page: saved.page_end,
        reprints: index
            .reprints_of(order)
            .into_iter()
            .map(|mark| ReprintMarkView {
                day: mark.date.to_string(),
                number: mark.number,
            })
            .collect(),
        archived,
    }
}

/// Refuse a reprint of an order of an archived date: its input is gone.
fn refuse_archived(
    state: &AppState,
    data_dir: &Path,
    orders: &[(Date, OrderId)],
) -> Result<(), String> {
    let archived = state
        .index()
        .with(|index| index.archived_dates(data_dir))?
        .unwrap_or_default();
    match orders.iter().any(|(date, _)| archived.contains(date)) {
        true => Err(ARCHIVED.to_string()),
        false => Ok(()),
    }
}

/// **Export**: the CSV text the window made of the results, written to the file the owner chose,
/// after a byte-order mark so Excel reads it as UTF-8.
pub(crate) fn write_export(path: &Path, text: &str) -> Result<(), String> {
    let bytes = [b"\xEF\xBB\xBF".as_slice(), text.as_bytes()].concat();
    fs::write(path, bytes).map_err(|error| format!("Cannot write {}: {error}.", path.display()))
}

#[tauri::command]
pub fn search_export(path: String, text: String) -> Result<(), String> {
    write_export(Path::new(&path), &text)
}

/// **Search**, on its own thread so the window can show its progress and **Cancel** it.
#[tauri::command]
pub async fn search_orders(
    app: AppHandle,
    filter: String,
    range: Option<DateRange>,
) -> Result<SearchView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let stop = state.start_search();
        search(&state, &filter, range.as_ref(), &stop, |progress| {
            let _ = app.emit(SEARCH_PROGRESS, progress);
        })
    })
    .await
    .map_err(|error| format!("the search task stopped: {error}"))?
}

/// **Cancel** while searching.
#[tauri::command]
pub fn search_cancel(state: State<'_, AppState>) {
    state.stop_search();
}

/// One ticked row: the order and the date it was saved on.
#[derive(Deserialize)]
pub struct ReprintChoice {
    pub(crate) day: String,
    pub(crate) order_id: String,
}

#[derive(Serialize)]
pub struct ReprintView {
    made: Option<MadeView>,
    /// The verifier's findings: nothing was kept.
    errors: Vec<String>,
}

#[derive(Serialize)]
pub struct MadeView {
    number: u8,
    file: String,
    path: String,
    orders: usize,
}

pub(crate) fn reprint_orders(
    state: &AppState,
    choices: &[ReprintChoice],
) -> Result<ReprintView, String> {
    let orders = choices
        .iter()
        .map(|choice| Ok((date_of(&choice.day)?, OrderId::new(&choice.order_id))))
        .collect::<Result<Vec<_>, String>>()?;
    state.write_data(|data, lock| {
        let data_dir = data.dir.clone();
        refuse_archived(state, &data_dir, &orders)?;
        let day = data.day_to_write(today(), lock)?;
        let outcome = state
            .with_worker(|worker| {
                write_reprint(
                    &ReprintRequest {
                        worker,
                        data_dir: &data_dir,
                        orders: &orders,
                    },
                    &mut day.files,
                )
            })?
            .map_err(|error| error.to_string())?;
        state.index().refresh(day.files.day());
        Ok(match outcome {
            ReprintOutcome::Made(made) => ReprintView {
                made: Some(MadeView {
                    number: made.number,
                    path: day.folder.dir().join(&made.file).display().to_string(),
                    file: made.file,
                    orders: made.order_ids.len(),
                }),
                errors: Vec::new(),
            },
            ReprintOutcome::Findings(findings) => ReprintView {
                made: None,
                errors: findings
                    .errors
                    .into_iter()
                    .chain(findings.warnings)
                    .collect(),
            },
        })
    })
}

/// **Reprint `<n>` orders**, on its own thread.
#[tauri::command]
pub async fn reprint(app: AppHandle, orders: Vec<ReprintChoice>) -> Result<ReprintView, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        reprint_orders(&state, &orders)
    })
    .await
    .map_err(|error| format!("the reprint task stopped: {error}"))?
}

/// One order of a reprint: where it was saved, and the order as Search shows it.
#[derive(Serialize)]
pub struct ReprintedView {
    order_id: String,
    /// The newest live order of that ID on the reprint's date or before; none once no live batch
    /// holds it (its batch was reverted since).
    found: Option<OrderRow>,
}

#[derive(Serialize)]
pub struct ReprintedOrdersView {
    /// The search index is still being built: no orders yet.
    loading: bool,
    /// In printing order.
    orders: Vec<ReprintedView>,
}

pub(crate) fn reprinted_orders(
    state: &AppState,
    day: &str,
    number: u8,
) -> Result<ReprintedOrdersView, String> {
    let date = date_of(day)?;
    let (_, workflows) = settings::workflows(state.program())?;
    let printed = state.with_data(|data| {
        let open = data.open_day(date)?;
        open.files
            .day()
            .reprints
            .iter()
            .find(|reprint| reprint.number == number)
            .map(|reprint| reprint.order_ids.clone())
            .ok_or_else(|| format!("{day} has no reprint {number}."))
    })?;
    let data_dir = data_dir(state)?;
    let orders = state.index().with(|index| {
        let archived = index.archived_dates(&data_dir);
        printed
            .iter()
            .map(|order_id| ReprintedView {
                order_id: order_id.to_string(),
                found: index.latest(order_id, date).map(|found| {
                    let archived = archived.contains(&found.date);
                    row(
                        index,
                        found,
                        &workflows.couriers,
                        &workflows.accounts,
                        archived,
                    )
                }),
            })
            .collect()
    })?;
    Ok(match orders {
        Some(orders) => ReprintedOrdersView {
            loading: false,
            orders,
        },
        None => ReprintedOrdersView {
            loading: true,
            orders: Vec::new(),
        },
    })
}

/// The orders of reprint `number` of `day`, for the Day screen's *Orders ▸*.
#[tauri::command]
pub fn reprint_orders_of(
    state: State<'_, AppState>,
    day: String,
    number: u8,
) -> Result<ReprintedOrdersView, String> {
    reprinted_orders(&state, &day, number)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use testkit::TempDir;

    use super::*;

    #[test]
    fn a_new_search_stops_the_one_before_and_cancel_stops_the_last() {
        let state = AppState::new(PathBuf::new());
        let first = state.start_search();
        let second = state.start_search();
        assert!(first.load(Ordering::Relaxed));
        assert!(!second.load(Ordering::Relaxed));
        state.stop_search();
        assert!(second.load(Ordering::Relaxed));
    }

    #[test]
    fn an_export_starts_with_the_byte_order_mark() {
        let dir = TempDir::new("app-export");
        let path = dir.path().join("Search.csv");
        write_export(&path, "Date\r\n2026-10-07\r\n").unwrap();
        assert_eq!(
            fs::read(&path).unwrap(),
            b"\xEF\xBB\xBFDate\r\n2026-10-07\r\n"
        );
        let missing = dir.path().join("no folder").join("Search.csv");
        let error = write_export(&missing, "").unwrap_err();
        assert!(error.starts_with("Cannot write "), "{error}");
    }
}
